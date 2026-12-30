//! Una regla y su validación.

use std::collections::BTreeSet;

use dominio::{
    Ambito, Clasificacion, Confianza, Gravedad, Guia, IdRegla, IdSenal, Identidad, Lectura, Rasgo,
    Senales,
};

use crate::error::ErrorRegla;
use crate::evaluacion::{Ternario, evaluar_condicion};
use crate::limites;

/// Condición sin negación.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Condicion {
    /// La señal está presente.
    Senal(IdSenal),
    /// Se cumplen todas.
    Todas(Vec<Condicion>),
    /// Se cumple al menos una.
    Alguna(Vec<Condicion>),
    /// Se cumplen al menos `cantidad`.
    AlMenos {
        /// Mínimo.
        cantidad: usize,
        /// Opciones.
        de: Vec<Condicion>,
    },
}

impl Condicion {
    pub(crate) fn senales(&self) -> BTreeSet<IdSenal> {
        let mut ids = BTreeSet::new();
        self.recorrer(&mut ids);
        ids
    }

    fn recorrer(&self, ids: &mut BTreeSet<IdSenal>) {
        match self {
            Self::Senal(id) => {
                ids.insert(*id);
            }
            Self::Todas(partes) | Self::Alguna(partes) | Self::AlMenos { de: partes, .. } => {
                for parte in partes {
                    parte.recorrer(ids);
                }
            }
        }
    }

    /// Devuelve el número de nodos, o un error si la forma no es válida.
    fn medir(&self, profundidad: usize) -> Result<usize, ErrorRegla> {
        if profundidad > limites::PROFUNDIDAD {
            return Err(ErrorRegla::Condicion);
        }
        let partes = match self {
            Self::Senal(_) => return Ok(1),
            Self::Todas(partes) | Self::Alguna(partes) => partes,
            Self::AlMenos { cantidad, de } => {
                if *cantidad == 0 || *cantidad > de.len() {
                    return Err(ErrorRegla::Condicion);
                }
                de
            }
        };
        if partes.is_empty() {
            return Err(ErrorRegla::Condicion);
        }
        let mut nodos = 1;
        for parte in partes {
            nodos += parte.medir(profundidad + 1)?;
            if nodos > limites::NODOS {
                return Err(ErrorRegla::Condicion);
            }
        }
        Ok(nodos)
    }
}

/// Única regla que puede usar la identidad confirmada de una app de espionaje.
pub const REGLA_DE_IDENTIDAD: &str = "ESP-01";

const ESPIONAJE: IdSenal = IdSenal::Identidad(Identidad::EspionajeConfirmado);
const SUPERVISION: IdSenal = IdSenal::Identidad(Identidad::SupervisionConfirmada);
const DOBLE_USO: IdSenal = IdSenal::Identidad(Identidad::DobleUsoConfirmado);
const FUERA_DE_PLAY: IdSenal = IdSenal::Rasgo(Rasgo::InstaladorFueraDePlay);

/// Madurez de una regla.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Estado {
    /// Sin medir con apps reales. No se publica.
    Experimental,
    /// Aprobada para publicarse.
    Activa,
    /// Le falta algo que todavía no existe, como una lista aprobada. Se prueba y no entra en ningún canal.
    Inactiva,
}

impl Estado {
    /// Nombre estable.
    pub const fn nombre(self) -> &'static str {
        match self {
            Self::Experimental => "experimental",
            Self::Activa => "activa",
            Self::Inactiva => "inactiva",
        }
    }

    /// Busca por nombre exacto.
    pub fn desde_nombre(nombre: &str) -> Option<Self> {
        [Self::Experimental, Self::Activa, Self::Inactiva]
            .into_iter()
            .find(|e| e.nombre() == nombre)
    }
}

/// Cómo se presenta la regla si la app viene de una tienda verificada. La clasificación pasa a «revisar» y la
/// guía a la prudente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rebaja {
    /// Título.
    pub titulo: String,
    /// Explicación.
    pub explicacion: String,
    /// Gravedad. No supera la de la regla.
    pub gravedad: Gravedad,
}

/// Cómo se presenta la regla cuando lo único que se cumple es una señal más débil que las demás. Es siempre «revisar».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variante {
    /// Señal de la condición. Solo se aplica si es la única presente.
    pub senal: IdSenal,
    /// Título.
    pub titulo: String,
    /// Explicación.
    pub explicacion: String,
    /// Gravedad. No supera la de la regla.
    pub gravedad: Gravedad,
    /// Primer paso.
    pub guia: Guia,
}

/// Regla de detección.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Regla {
    /// Identificador.
    pub id: IdRegla,
    /// Versión, desde 1.
    pub version: u32,
    /// Madurez.
    pub estado: Estado,
    /// Título para las personas.
    pub titulo: String,
    /// Qué puede ser.
    pub clasificacion: Clasificacion,
    /// Gravedad.
    pub gravedad: Gravedad,
    /// Confianza.
    pub confianza: Confianza,
    /// Primer paso.
    pub guia: Guia,
    /// Técnicas de MITRE ATT&CK Mobile, `T0000` o `T0000.000`.
    pub tecnicas: Vec<String>,
    /// Explicación en español.
    pub explicacion: String,
    /// Causas legítimas conocidas. Al menos una.
    pub falsos_positivos: Vec<String>,
    /// Cuándo se cumple.
    pub condicion: Condicion,
    /// Señales que la descartan si están comprobadas como presentes.
    pub salvo: Vec<IdSenal>,
    /// Reglas más generales que dejan de mostrarse si esta se cumple.
    pub sustituye: Vec<IdRegla>,
    /// Rebaja si la instaló una tienda verificada.
    pub tienda_verificada: Option<Rebaja>,
    /// Presentación propia de una de sus señales.
    pub variante: Option<Variante>,
}

impl Regla {
    /// Ámbito de sus señales.
    pub fn ambito(&self) -> Ambito {
        match self.condicion.senales().first() {
            Some(id) => id.ambito(),
            None => Ambito::App,
        }
    }

    /// Comprueba la regla por separado. Las relaciones entre reglas las comprueba el conjunto.
    pub fn validar(&self) -> Result<(), ErrorRegla> {
        self.condicion.medir(1)?;
        self.validar_textos()?;

        let ambito = self.ambito();
        let senales = self.condicion.senales();
        if senales
            .iter()
            .chain(&self.salvo)
            .any(|s| s.ambito() != ambito)
        {
            return Err(ErrorRegla::AmbitoMezclado);
        }
        if self.salvo.iter().any(|s| senales.contains(s)) {
            return Err(ErrorRegla::ExclusionContradictoria);
        }
        self.validar_identidad(&senales)?;
        self.validar_rebaja(&senales)?;
        self.validar_variante()?;
        if !self.clasificacion.admite(self.guia) {
            return Err(ErrorRegla::GuiaIncompatible);
        }
        let es_amenaza = !matches!(
            self.clasificacion,
            Clasificacion::AppDeSupervision
                | Clasificacion::DobleUso
                | Clasificacion::Revisar
                | Clasificacion::ConfiguracionDeRiesgo
        );
        if es_amenaza && self.tecnicas.is_empty() {
            return Err(ErrorRegla::SinTecnica);
        }
        if self.clasificacion == Clasificacion::SoftwareEspia
            && !self.es_identidad_confirmada()
            && (ambito != Ambito::App || self.basta_un_acceso(&senales))
        {
            return Err(ErrorRegla::EspionajeSinRespaldo);
        }
        Ok(())
    }

    /// La evidencia de identidad no es una señal más: cada dato solo sirve para lo que demuestra, y nunca para
    /// descartar otra regla.
    fn validar_identidad(&self, senales: &BTreeSet<IdSenal>) -> Result<(), ErrorRegla> {
        let es_identidad = |s: &IdSenal| matches!(s, IdSenal::Identidad(_));
        if self.salvo.iter().any(es_identidad) {
            return Err(ErrorRegla::IdentidadReservada);
        }
        let es_la_regla = self.id.texto() == REGLA_DE_IDENTIDAD;
        if (es_la_regla || senales.contains(&ESPIONAJE))
            && !(es_la_regla && self.es_identidad_confirmada())
        {
            return Err(ErrorRegla::IdentidadReservada);
        }
        if senales.contains(&SUPERVISION)
            && (self.clasificacion != Clasificacion::AppDeSupervision
                || self.condicion != Condicion::Senal(SUPERVISION))
        {
            return Err(ErrorRegla::IdentidadReservada);
        }
        // La categoría y su evidencia van siempre juntas: ninguna otra regla puede llamar «doble uso» a una app.
        let de_doble_uso = self.clasificacion == Clasificacion::DobleUso;
        if (de_doble_uso || senales.contains(&DOBLE_USO))
            && !(de_doble_uso && self.condicion == Condicion::Senal(DOBLE_USO))
        {
            return Err(ErrorRegla::IdentidadReservada);
        }
        let parcial = senales
            .iter()
            .any(|s| es_identidad(s) && ![ESPIONAJE, SUPERVISION, DOBLE_USO].contains(s));
        if parcial && self.clasificacion != Clasificacion::Revisar {
            return Err(ErrorRegla::IdentidadReservada);
        }
        Ok(())
    }

    /// ESP-01, exactamente: la identidad confirmada como única condición y sin exclusiones.
    fn es_identidad_confirmada(&self) -> bool {
        self.id.texto() == REGLA_DE_IDENTIDAD
            && self.clasificacion == Clasificacion::SoftwareEspia
            && self.condicion == Condicion::Senal(ESPIONAJE)
            && self.salvo.is_empty()
    }

    fn validar_rebaja(&self, senales: &BTreeSet<IdSenal>) -> Result<(), ErrorRegla> {
        let Some(rebaja) = &self.tienda_verificada else {
            return Ok(());
        };
        let corresponde = matches!(
            self.clasificacion,
            Clasificacion::VigilanciaOControlRemoto | Clasificacion::TroyanoBancario
        ) && senales.contains(&FUERA_DE_PLAY)
            && rebaja.gravedad <= self.gravedad
            && texto_valido(&rebaja.titulo, limites::TITULO)
            && texto_valido(&rebaja.explicacion, limites::TEXTO);
        if corresponde {
            Ok(())
        } else {
            Err(ErrorRegla::Rebaja)
        }
    }

    /// Solo en reglas «por revisar» y con una señal que baste por sí sola: así nunca suaviza una combinación.
    fn validar_variante(&self) -> Result<(), ErrorRegla> {
        let Some(variante) = &self.variante else {
            return Ok(());
        };
        let suelta = |c: &Condicion| *c == Condicion::Senal(variante.senal);
        let corresponde = self.clasificacion == Clasificacion::Revisar
            && self.tienda_verificada.is_none()
            && matches!(&self.condicion, Condicion::Alguna(partes) if partes.iter().any(suelta))
            && variante.gravedad <= self.gravedad
            && Clasificacion::Revisar.admite(variante.guia)
            && texto_valido(&variante.titulo, limites::TITULO)
            && texto_valido(&variante.explicacion, limites::TEXTO);
        if corresponde {
            Ok(())
        } else {
            Err(ErrorRegla::Variante)
        }
    }

    fn validar_textos(&self) -> Result<(), ErrorRegla> {
        if self.version == 0 {
            return Err(ErrorRegla::Campo("version"));
        }
        if !texto_valido(&self.titulo, limites::TITULO) {
            return Err(ErrorRegla::Campo("titulo"));
        }
        if !texto_valido(&self.explicacion, limites::TEXTO) {
            return Err(ErrorRegla::Campo("explicacion"));
        }
        if self.falsos_positivos.is_empty()
            || self.falsos_positivos.len() > limites::LISTA
            || !self
                .falsos_positivos
                .iter()
                .all(|t| texto_valido(t, limites::TEXTO))
        {
            return Err(ErrorRegla::Campo("falsos_positivos"));
        }
        if !sin_repetir(&self.tecnicas) || !self.tecnicas.iter().all(|t| tecnica_valida(t)) {
            return Err(ErrorRegla::Campo("tecnicas"));
        }
        if !sin_repetir(&self.salvo) {
            return Err(ErrorRegla::Campo("salvo"));
        }
        if !sin_repetir(&self.sustituye) || self.sustituye.contains(&self.id) {
            return Err(ErrorRegla::Campo("sustituye"));
        }
        Ok(())
    }

    /// ¿Se cumple con un solo acceso, en cualquiera de sus niveles, o con ninguno? El origen, los rasgos y los
    /// cambios se dan por presentes: acompañan, pero no son un segundo indicio. Basta probar cada acceso porque
    /// la condición no admite negación: añadir señales nunca la deja de cumplir.
    fn basta_un_acceso(&self, senales: &BTreeSet<IdSenal>) -> bool {
        let accesos = senales.iter().filter_map(|id| id.capacidad());
        accesos.map(Some).chain([None]).any(|unico| {
            let mut prueba = Senales::default();
            for &id in senales {
                let presente = id.capacidad().is_none() || id.capacidad() == unico;
                let valor = if presente {
                    Lectura::Presente(())
                } else {
                    Lectura::Ausente
                };
                prueba.fijar(id, valor);
            }
            evaluar_condicion(&self.condicion, &prueba) == Ternario::Verdadero
        })
    }

    /// ¿Puede ocultar a la otra sin rebajar lo que ve la persona? La relación es transitiva, así que comprobar
    /// cada par basta para cualquier cadena. Nadie oculta una identidad confirmada. Solo una app de
    /// supervisión, con el mismo respaldo que se exige a un espionaje, puede reemplazar a un posible espionaje o a otra de supervisión.
    pub(crate) fn puede_sustituir(&self, otra: &Self) -> bool {
        let delicada = matches!(
            otra.clasificacion,
            Clasificacion::SoftwareEspia
                | Clasificacion::AppDeSupervision
                | Clasificacion::DobleUso
        );
        let respaldada = self.clasificacion == Clasificacion::AppDeSupervision
            && !self.basta_un_acceso(&self.condicion.senales());
        // Con la misma señal que una variante, lo que oculta es la variante. Al evaluar se comprueba otra vez.
        let (gravedad, guia) = otra
            .variante
            .as_ref()
            .filter(|v| self.condicion == Condicion::Senal(v.senal))
            .map_or((otra.gravedad, otra.guia), |v| (v.gravedad, v.guia));
        !otra.es_identidad_confirmada()
            && self.gravedad >= gravedad
            && self.guia.combinar(guia) == self.guia
            && (!delicada || respaldada)
    }
}

pub(crate) fn titulo_valido(texto: &str) -> bool {
    texto_valido(texto, limites::TITULO)
}

fn sin_repetir<T: Ord>(lista: &[T]) -> bool {
    lista.len() <= limites::LISTA && lista.iter().collect::<BTreeSet<_>>().len() == lista.len()
}

/// Rechaza controles y marcas invisibles o de dirección, que podrían alterar cómo se lee un texto.
fn texto_valido(texto: &str, maximo: usize) -> bool {
    let invisible = |c: char| {
        c.is_control()
            || matches!(c, '\u{AD}' | '\u{34F}' | '\u{61C}' | '\u{115F}' | '\u{1160}' | '\u{17B4}' | '\u{17B5}'
                | '\u{180B}'..='\u{180F}' | '\u{200B}'..='\u{200F}' | '\u{2028}'..='\u{202E}'
                | '\u{2060}'..='\u{206F}' | '\u{3164}' | '\u{FE00}'..='\u{FE0F}' | '\u{FEFF}' | '\u{FFA0}'
                | '\u{FFF0}'..='\u{FFFB}' | '\u{E0000}'..='\u{E0FFF}')
    };
    !texto.is_empty()
        && texto.trim() == texto
        && texto.chars().count() <= maximo
        && !texto.chars().any(invisible)
}

fn tecnica_valida(texto: &str) -> bool {
    let digitos = |t: &str, n: usize| t.len() == n && t.bytes().all(|b| b.is_ascii_digit());
    let Some(numero) = texto.strip_prefix('T') else {
        return false;
    };
    match numero.split_once('.') {
        Some((tecnica, sub)) => digitos(tecnica, 4) && digitos(sub, 3),
        None => digitos(numero, 4),
    }
}
