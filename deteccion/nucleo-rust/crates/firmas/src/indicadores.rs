//! Indicadores validados. Es el adaptador del puerto [`CatalogoIndicadores`].

use std::collections::{BTreeMap, BTreeSet};

use aplicacion::CatalogoIndicadores;
use dominio::{
    Coincidencias, HuellaSha1, HuellaSha256, INSTALADOR_PLAY, IdSenal, Lectura, Motivo,
    ObservacionApp, Paquete, Rasgo, Valor,
};

use crate::error::ErrorIndicador;
use crate::limites;
use crate::publicos::{es_publico, es_publico_sha256};

/// Qué hace la familia.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tipo {
    /// Espionaje.
    Espionaje,
    /// Puede compartir ubicación o actividad, con un uso legítimo revisado. No confirma un espionaje.
    DobleUso,
    /// Supervisión.
    Supervision,
    /// La app con la que alguien supervisa a otros. Está en su propio teléfono, y ahí no supervisa a nadie.
    DeQuienSupervisa,
}

impl Tipo {
    /// Nombre estable.
    pub const fn nombre(self) -> &'static str {
        match self {
            Self::Espionaje => "espionaje",
            Self::DobleUso => "doble_uso",
            Self::Supervision => "supervision",
            Self::DeQuienSupervisa => "de_quien_supervisa",
        }
    }

    /// Busca por nombre exacto.
    pub fn desde_nombre(nombre: &str) -> Option<Self> {
        [
            Self::Espionaje,
            Self::DobleUso,
            Self::Supervision,
            Self::DeQuienSupervisa,
        ]
        .into_iter()
        .find(|t| t.nombre() == nombre)
    }
}

/// Paquetes y certificados de una familia. No incluye su nombre.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Familia {
    /// Tipo.
    pub tipo: Tipo,
    /// Paquetes conocidos.
    pub paquetes: BTreeSet<Paquete>,
    /// Certificados que la identifican.
    pub certificados: BTreeSet<HuellaSha1>,
}

/// Tienda de un fabricante y cómo se comprueba que es ella.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Tienda {
    /// Paquete.
    pub paquete: Paquete,
    /// Certificados oficiales.
    pub certificados: BTreeSet<HuellaSha256>,
    /// Basta con que el sistema confirme que viene preinstalada.
    pub admite_app_del_sistema: bool,
}

/// Indicadores validados, con índices para comparar cada app sin recorrer todas las familias.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Indicadores {
    version: u64,
    atribucion: String,
    familias: Vec<Familia>,
    tiendas: Vec<Tienda>,
    por_paquete: BTreeMap<Paquete, Vec<usize>>,
    certificados_de_espionaje: BTreeSet<HuellaSha1>,
    certificados_de_doble_uso: BTreeSet<HuellaSha1>,
}

impl Indicadores {
    /// Valida los indicadores. El orden de entrada no influye.
    pub fn nuevo(
        version: u64,
        atribucion: String,
        mut familias: Vec<Familia>,
        mut tiendas: Vec<Tienda>,
    ) -> Result<Self, ErrorIndicador> {
        if version == 0 {
            return Err(ErrorIndicador::Campo("version"));
        }
        if atribucion.trim() != atribucion
            || atribucion.is_empty()
            || atribucion.chars().count() > limites::ATRIBUCION
            || atribucion.chars().any(char::is_control)
        {
            return Err(ErrorIndicador::Campo("atribucion"));
        }
        familias.sort();
        validar_familias(&familias)?;
        tiendas.sort();
        validar_tiendas(&tiendas)?;

        let mut por_paquete: BTreeMap<Paquete, Vec<usize>> = BTreeMap::new();
        for (i, familia) in familias.iter().enumerate() {
            for paquete in &familia.paquetes {
                por_paquete.entry(paquete.clone()).or_default().push(i);
            }
        }
        let certificados_de = |tipo| {
            familias
                .iter()
                .filter(move |f| f.tipo == tipo)
                .flat_map(|f| f.certificados.iter().copied())
                .collect::<BTreeSet<_>>()
        };
        // El autor de una app de doble uso puede tener otras. Su certificado solo pide revisar, sin hablar de espionaje.
        let certificados_de_doble_uso = certificados_de(Tipo::DobleUso);
        let certificados_de_espionaje =
            &certificados_de(Tipo::Espionaje) - &certificados_de_doble_uso;
        Ok(Self {
            version,
            atribucion,
            familias,
            tiendas,
            por_paquete,
            certificados_de_espionaje,
            certificados_de_doble_uso,
        })
    }

    /// Texto que la licencia de la fuente obliga a mostrar.
    pub fn atribucion(&self) -> &str {
        &self.atribucion
    }

    /// Familias, en orden estable.
    pub fn familias(&self) -> &[Familia] {
        &self.familias
    }

    /// Tiendas, en orden estable.
    pub fn tiendas(&self) -> &[Tienda] {
        &self.tiendas
    }

    fn familias_de(&self, paquete: &Paquete) -> impl Iterator<Item = &Familia> {
        self.por_paquete
            .get(paquete)
            .into_iter()
            .flatten()
            .filter_map(|&i| self.familias.get(i))
    }

    /// ¿El paquete y un certificado de la app son de una misma familia de este tipo? Si la familia no tiene
    /// certificado publicado, el paquete no la confirma ni la descarta.
    fn confirmar(&self, app: &ObservacionApp, tipo: Tipo) -> Valor {
        let (sin_certificado, candidatas): (Vec<&Familia>, Vec<&Familia>) = self
            .familias_de(&app.paquete)
            .filter(|f| f.tipo == tipo)
            .partition(|f| f.certificados.is_empty());
        let confirmada = if candidatas.is_empty() {
            Lectura::Ausente
        } else {
            alguno(&app.certificados_sha1, |c| {
                candidatas.iter().any(|f| f.certificados.contains(c))
            })
        };
        match confirmada {
            Lectura::Ausente if !sin_certificado.is_empty() => {
                Lectura::NoComprobable(Motivo::CertificadoSinPublicar)
            }
            otra => otra,
        }
    }

    /// Cómo avisar de un paquete de supervisión o de doble uso sin confirmar: solo por el nombre, o porque además su
    /// firma se leyó y no es ninguna de las conocidas.
    fn coincide_no_espia(&self, app: &ObservacionApp) -> (Valor, Valor) {
        const SI: Valor = Lectura::Presente(());
        let familias: Vec<&Familia> = self
            .familias_de(&app.paquete)
            .filter(|f| f.tipo != Tipo::Espionaje)
            .collect();
        if familias.is_empty() {
            return (Lectura::Ausente, Lectura::Ausente);
        }
        let firma_leida = app.certificados_sha1.dato().is_some();
        if firma_leida && familias.iter().all(|f| !f.certificados.is_empty()) {
            (Lectura::Ausente, SI)
        } else {
            (SI, Lectura::Ausente)
        }
    }

    /// Una tienda solo se verifica si el sistema señala que fue ella quien pidió la instalación y además se
    /// comprueba su certificado o que viene preinstalada.
    fn verificar_tienda(&self, app: &ObservacionApp) -> Valor {
        if let Lectura::NoComprobable(motivo) = &app.instalador
            && !self.tiendas.is_empty()
        {
            return Lectura::NoComprobable(*motivo);
        }
        let conocida = app
            .instalador
            .dato()
            .and_then(|i| self.tiendas.iter().find(|t| t.paquete == *i));
        let Some(tienda) = conocida else {
            return Lectura::Ausente;
        };
        match &app.iniciador {
            Lectura::Presente(iniciador) if *iniciador == tienda.paquete => {}
            Lectura::Presente(_) | Lectura::Ausente => return Lectura::Ausente,
            Lectura::NoComprobable(motivo) => return Lectura::NoComprobable(*motivo),
        }
        let por_certificado = if tienda.certificados.is_empty() {
            Lectura::Ausente
        } else {
            alguno(&app.iniciador_certificados_sha256, |c| {
                tienda.certificados.contains(c)
            })
        };
        let por_sistema = if tienda.admite_app_del_sistema {
            app.senales
                .valor(IdSenal::Rasgo(Rasgo::IniciadorDelSistema))
        } else {
            Lectura::Ausente
        };
        match (por_certificado, por_sistema) {
            (Lectura::Presente(()), _) | (_, Lectura::Presente(())) => Lectura::Presente(()),
            (duda @ Lectura::NoComprobable(_), _) | (_, duda) => duda,
        }
    }
}

/// Toda app está firmada: si no hay certificados es que no se leyeron, no que falten.
fn alguno<H>(certificados: &Lectura<BTreeSet<H>>, conocido: impl Fn(&H) -> bool) -> Valor {
    match certificados {
        Lectura::Presente(leidos) if leidos.iter().any(conocido) => Lectura::Presente(()),
        Lectura::Presente(_) => Lectura::Ausente,
        Lectura::Ausente => Lectura::NoComprobable(Motivo::NoInformada),
        Lectura::NoComprobable(motivo) => Lectura::NoComprobable(*motivo),
    }
}

impl CatalogoIndicadores for Indicadores {
    fn version(&self) -> u64 {
        self.version
    }

    fn es_certificado_publico(&self, huella: &HuellaSha256) -> bool {
        crate::publicos::es_publico_sha256(huella)
    }

    fn comparar(&self, app: &ObservacionApp) -> Coincidencias {
        const SI: Valor = Lectura::Presente(());
        // La de quien supervisa sigue en su familia, igual que la de doble uso en la suya.
        let de_quien_supervisa = self.confirmar(app, Tipo::DeQuienSupervisa);
        let supervision = match de_quien_supervisa {
            Lectura::Presente(()) => Lectura::Ausente,
            _ => self.confirmar(app, Tipo::Supervision),
        };
        let doble_uso = self.confirmar(app, Tipo::DobleUso);
        // La app revisada sigue en su familia de espionaje: solo su paquete exacto con su certificado la anula.
        let espionaje = match doble_uso {
            Lectura::Presente(()) => Lectura::Ausente,
            _ => self.confirmar(app, Tipo::Espionaje),
        };
        let confirmada = [espionaje, supervision, doble_uso, de_quien_supervisa].contains(&SI);
        // Si el certificado no coincide o no se pudo leer, el paquete coincide igualmente y se informa.
        let (solo_paquete_no_espia, firma_distinta_no_espia) = if confirmada {
            (Lectura::Ausente, Lectura::Ausente)
        } else {
            self.coincide_no_espia(app)
        };
        let ya_avisada =
            confirmada || [solo_paquete_no_espia, firma_distinta_no_espia].contains(&SI);
        let solo_paquete = if !ya_avisada && self.familias_de(&app.paquete).next().is_some() {
            SI
        } else {
            Lectura::Ausente
        };
        let solo_certificado = |conocidos: &BTreeSet<HuellaSha1>| {
            if confirmada {
                Lectura::Ausente
            } else {
                alguno(&app.certificados_sha1, |c| conocidos.contains(c))
            }
        };
        Coincidencias {
            espionaje,
            supervision,
            doble_uso,
            solo_certificado: solo_certificado(&self.certificados_de_espionaje),
            solo_paquete,
            solo_paquete_no_espia,
            firma_distinta_no_espia,
            solo_certificado_doble_uso: solo_certificado(&self.certificados_de_doble_uso),
            tienda_verificada: self.verificar_tienda(app),
            apariencia: dominio::Apariencia::SIN_LISTA,
        }
    }
}

fn validar_familias(familias: &[Familia]) -> Result<(), ErrorIndicador> {
    if familias.len() > limites::FAMILIAS {
        return Err(ErrorIndicador::Campo("familias"));
    }
    if !familias.iter().any(|f| f.tipo == Tipo::Espionaje) {
        return Err(ErrorIndicador::SinFamilias);
    }
    let mut usos: BTreeMap<HuellaSha1, usize> = BTreeMap::new();
    let mut tipos: BTreeMap<&Paquete, Tipo> = BTreeMap::new();
    for familia in familias {
        if familia.paquetes.is_empty() && familia.certificados.is_empty() {
            return Err(ErrorIndicador::Familia);
        }
        if familia.paquetes.len().max(familia.certificados.len()) > limites::POR_FAMILIA {
            return Err(ErrorIndicador::Campo("familias"));
        }
        if familia.certificados.iter().any(es_publico) {
            return Err(ErrorIndicador::CertificadoPublico);
        }
        // Lo revisado es una parte de una familia de espionaje o de supervisión. Así no puede anular a otra.
        let entera = match familia.tipo {
            Tipo::DobleUso => Some(Tipo::Espionaje),
            Tipo::DeQuienSupervisa => Some(Tipo::Supervision),
            Tipo::Espionaje | Tipo::Supervision => None,
        };
        if let Some(entera) = entera {
            let es_parte = |f: &Familia| {
                f.tipo == entera
                    && familia.paquetes.is_subset(&f.paquetes)
                    && familia.certificados.is_subset(&f.certificados)
            };
            if familia.paquetes.is_empty()
                || familia.certificados.is_empty()
                || !familias.iter().any(es_parte)
            {
                return Err(ErrorIndicador::RevisadaSuelta);
            }
            continue;
        }
        for &certificado in &familia.certificados {
            *usos.entry(certificado).or_default() += 1;
        }
        for paquete in &familia.paquetes {
            if *tipos.entry(paquete).or_insert(familia.tipo) != familia.tipo {
                return Err(ErrorIndicador::PaqueteEnVariosTipos);
            }
        }
    }
    for familia in familias.iter().filter(|f| f.tipo == Tipo::Espionaje) {
        let compartido = |c| usos.get(c).is_some_and(|n| *n > 1);
        if familia.certificados.iter().any(compartido) {
            return Err(ErrorIndicador::CertificadoCompartido);
        }
    }
    let repetida = |par: &[Familia]| matches!(par, [a, b] if a == b);
    if familias.windows(2).any(repetida) {
        return Err(ErrorIndicador::Familia);
    }
    Ok(())
}

/// Paquete que Android anota como iniciador de una instalación por ADB. Nunca es una tienda.
const ADB: &str = "com.android.shell";

fn validar_tiendas(tiendas: &[Tienda]) -> Result<(), ErrorIndicador> {
    if tiendas.len() > limites::TIENDAS {
        return Err(ErrorIndicador::Campo("tiendas"));
    }
    let repetida = |par: &[Tienda]| matches!(par, [a, b] if a.paquete == b.paquete);
    let invalida = |t: &Tienda| {
        [INSTALADOR_PLAY, ADB].contains(&t.paquete.texto())
            || t.paquete.es_instalador_de_archivos()
            || t.certificados.iter().any(es_publico_sha256)
            || t.certificados.len() > limites::POR_FAMILIA
            || (t.certificados.is_empty() && !t.admite_app_del_sistema)
    };
    if tiendas.windows(2).any(repetida) || tiendas.iter().any(invalida) {
        return Err(ErrorIndicador::Tienda);
    }
    Ok(())
}
