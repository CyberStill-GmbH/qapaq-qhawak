//! Una regla y su validación.

use std::collections::BTreeSet;

use dominio::{
    Ambito, Clasificacion, Confianza, Gravedad, Guia, IdRegla, IdSenal, Lectura, Senales,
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

/// Regla de detección.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Regla {
    /// Identificador.
    pub id: IdRegla,
    /// Versión, desde 1.
    pub version: u32,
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
        if !self.clasificacion.admite(self.guia) {
            return Err(ErrorRegla::GuiaIncompatible);
        }
        let es_amenaza = !matches!(
            self.clasificacion,
            Clasificacion::AppDeSupervision
                | Clasificacion::Revisar
                | Clasificacion::ConfiguracionDeRiesgo
        );
        if es_amenaza && self.tecnicas.is_empty() {
            return Err(ErrorRegla::SinTecnica);
        }
        if self.clasificacion == Clasificacion::SoftwareEspia
            && (ambito != Ambito::App || self.basta_un_acceso(&senales))
        {
            return Err(ErrorRegla::EspionajeSinRespaldo);
        }
        Ok(())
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
    /// cada par basta para cualquier cadena. Solo una app de supervisión, con el mismo respaldo que se exige a
    /// un espionaje, puede reemplazar a un posible espionaje o a otra de supervisión.
    pub(crate) fn puede_sustituir(&self, otra: &Self) -> bool {
        let delicada = matches!(
            otra.clasificacion,
            Clasificacion::SoftwareEspia | Clasificacion::AppDeSupervision
        );
        let respaldada = self.clasificacion == Clasificacion::AppDeSupervision
            && !self.basta_un_acceso(&self.condicion.senales());
        self.gravedad >= otra.gravedad
            && self.guia.combinar(otra.guia) == self.guia
            && (!delicada || respaldada)
    }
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
