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
}

impl Tipo {
    /// Nombre estable.
    pub const fn nombre(self) -> &'static str {
        match self {
            Self::Espionaje => "espionaje",
            Self::DobleUso => "doble_uso",
            Self::Supervision => "supervision",
        }
    }

    /// Busca por nombre exacto.
    pub fn desde_nombre(nombre: &str) -> Option<Self> {
        [Self::Espionaje, Self::DobleUso, Self::Supervision]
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
        // El mismo autor puede firmar una app de doble uso y su variante oculta. Ahí el certificado solo no basta.
        let certificados_de_espionaje =
            &certificados_de(Tipo::Espionaje) - &certificados_de(Tipo::DobleUso);
        Ok(Self {
            version,
            atribucion,
            familias,
            tiendas,
            por_paquete,
            certificados_de_espionaje,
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

    /// Una app de supervisión o de doble uso. Sin certificado publicado, el paquete no la confirma ni la descarta.
    fn confirmar_no_espia(&self, app: &ObservacionApp, tipo: Tipo) -> Valor {
        let sin_certificado = self
            .familias_de(&app.paquete)
            .any(|f| f.tipo == tipo && f.certificados.is_empty());
        match self.confirmar(app, tipo) {
            Lectura::Ausente if sin_certificado => {
                Lectura::NoComprobable(Motivo::CertificadoSinPublicar)
            }
            otro => otro,
        }
    }

    /// ¿El paquete y un certificado de la app son de una misma familia de este tipo?
    fn confirmar(&self, app: &ObservacionApp, tipo: Tipo) -> Valor {
        let candidatas: Vec<&Familia> = self
            .familias_de(&app.paquete)
            .filter(|f| f.tipo == tipo && !f.certificados.is_empty())
            .collect();
        if candidatas.is_empty() {
            return Lectura::Ausente;
        }
        alguno(&app.certificados_sha1, |c| {
            candidatas.iter().any(|f| f.certificados.contains(c))
        })
    }

    /// Una tienda solo se verifica si el sistema señala que fue ella quien pidió la instalación y además se
    /// comprueba su certificado o que viene preinstalada.
    fn verificar_tienda(&self, app: &ObservacionApp) -> Valor {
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

    fn comparar(&self, app: &ObservacionApp) -> Coincidencias {
        const SI: Valor = Lectura::Presente(());
        let espionaje = self.confirmar(app, Tipo::Espionaje);
        let supervision = self.confirmar_no_espia(app, Tipo::Supervision);
        let doble_uso = self.confirmar_no_espia(app, Tipo::DobleUso);
        let confirmada = [espionaje, supervision, doble_uso].contains(&SI);
        // Si el certificado no coincide o no se pudo leer, el paquete coincide igualmente y se informa.
        let solo_paquete = |de_espionaje: bool| {
            let conocido = self
                .familias_de(&app.paquete)
                .any(|f| (f.tipo == Tipo::Espionaje) == de_espionaje);
            if conocido && !confirmada {
                SI
            } else {
                Lectura::Ausente
            }
        };
        Coincidencias {
            espionaje,
            supervision,
            doble_uso,
            solo_certificado: if confirmada {
                Lectura::Ausente
            } else {
                alguno(&app.certificados_sha1, |c| {
                    self.certificados_de_espionaje.contains(c)
                })
            },
            solo_paquete: solo_paquete(true),
            solo_paquete_no_espia: solo_paquete(false),
            tienda_verificada: self.verificar_tienda(app),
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
        // Una app de doble uso puede compartir autor con su variante oculta: el paquete las distingue.
        if familia.tipo != Tipo::DobleUso {
            for &certificado in &familia.certificados {
                *usos.entry(certificado).or_default() += 1;
            }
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
            || t.certificados.iter().any(es_publico_sha256)
            || t.certificados.len() > limites::POR_FAMILIA
            || (t.certificados.is_empty() && !t.admite_app_del_sistema)
    };
    if tiendas.windows(2).any(repetida) || tiendas.iter().any(invalida) {
        return Err(ErrorIndicador::Tienda);
    }
    Ok(())
}
