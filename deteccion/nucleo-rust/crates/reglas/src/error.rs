//! Errores tipados.

use std::fmt;

/// Una regla no es válida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorRegla {
    /// Un campo no cumple su formato o su límite.
    Campo(&'static str),
    /// Una señal no existe en el catálogo.
    SenalDesconocida,
    /// La condición mezcla señales de apps y del dispositivo.
    AmbitoMezclado,
    /// La condición está vacía, es ambigua, muy profunda o muy grande.
    Condicion,
    /// La misma señal figura en la condición y en las exclusiones.
    ExclusionContradictoria,
    /// La guía no corresponde a la clasificación.
    GuiaIncompatible,
    /// Falta una técnica de MITRE ATT&CK para una amenaza.
    SinTecnica,
    /// Bastaría un solo acceso, aunque se sumen origen, rasgos y cambios, para hablar de espionaje.
    EspionajeSinRespaldo,
    /// Una regla usa la evidencia de identidad reservada a otra, o ESP-01 no es exactamente la esperada.
    IdentidadReservada,
    /// La rebaja por tienda verificada no corresponde a la regla.
    Rebaja,
    /// La variante no corresponde a la regla.
    Variante,
    /// Una regla experimental en un conjunto de publicación.
    ExperimentalEnPublicacion,
    /// Una detección sin activar mal declarada.
    SinActivar,
    /// Dos reglas comparten identificador.
    IdRepetido,
    /// `sustituye` apunta a una regla que no existe o de otro ámbito.
    SustituyeDesconocida,
    /// Oculta una regla más grave, más prudente o de espionaje.
    SustitucionInsegura,
    /// Las sustituciones forman un ciclo y todas las reglas quedarían ocultas.
    SustitucionCiclica,
    /// Una cadena no exige ninguna regla.
    CadenaSinRegla,
    /// Una cadena nombra una regla que no existe.
    CadenaDesconocida,
    /// El conjunto supera el número de reglas o no tiene versión.
    Conjunto,
}

impl fmt::Display for ErrorRegla {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let texto = match self {
            Self::Campo(campo) => return write!(f, "{campo} no válido o fuera de límite"),
            Self::SenalDesconocida => "señal desconocida",
            Self::AmbitoMezclado => "mezcla señales de apps y del dispositivo",
            Self::Condicion => "condición vacía, ambigua o fuera de límite",
            Self::ExclusionContradictoria => "una señal está en la condición y en las exclusiones",
            Self::GuiaIncompatible => "la guía no corresponde a la clasificación",
            Self::SinTecnica => "falta una técnica de MITRE ATT&CK",
            Self::EspionajeSinRespaldo => {
                "clasificar como software espía exige al menos dos accesos distintos"
            }
            Self::IdentidadReservada => "usa una evidencia de identidad reservada a otra regla",
            Self::Rebaja => "la rebaja por tienda verificada no corresponde a la regla",
            Self::Variante => "la variante no corresponde a la regla",
            Self::ExperimentalEnPublicacion => "una regla experimental no puede publicarse",
            Self::SinActivar => "detección sin activar mal declarada",
            Self::IdRepetido => "identificador de regla repetido",
            Self::SustituyeDesconocida => "sustituye a una regla inexistente o de otro ámbito",
            Self::SustitucionInsegura => "oculta una regla más grave, más prudente o de espionaje",
            Self::SustitucionCiclica => "las sustituciones forman un ciclo",
            Self::CadenaSinRegla => "la cadena no exige ninguna regla",
            Self::CadenaDesconocida => "la cadena nombra una regla que no existe",
            Self::Conjunto => "conjunto sin versión o con demasiadas reglas",
        };
        f.write_str(texto)
    }
}

impl std::error::Error for ErrorRegla {}

/// Un paquete compilado no es válido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorPaquete {
    /// Supera [`crate::limites::PAQUETE_BYTES`].
    DemasiadoGrande,
    /// No cumple la estructura.
    Estructura,
    /// Es de un formato que este motor no entiende.
    FormatoDesconocido(u64),
    /// Es de otro canal.
    CanalDistinto,
    /// Una regla no es válida.
    Regla(ErrorRegla),
    /// Incluye pruebas, que solo existen en los YAML.
    ConPruebas,
    /// Es válido, pero no tiene la forma única que produce el compilador.
    NoCanonico,
    /// No se pudo escribir.
    Escritura,
}

impl fmt::Display for ErrorPaquete {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DemasiadoGrande => f.write_str("el paquete de reglas es demasiado grande"),
            Self::Estructura => f.write_str("estructura del paquete no válida"),
            Self::FormatoDesconocido(v) => write!(f, "formato de paquete {v} desconocido"),
            Self::CanalDistinto => f.write_str("el paquete es de otro canal"),
            Self::Regla(error) => write!(f, "regla no válida: {error}"),
            Self::ConPruebas => f.write_str("el paquete incluye pruebas"),
            Self::NoCanonico => f.write_str("el paquete no tiene la forma canónica"),
            Self::Escritura => f.write_str("no se pudo escribir el paquete"),
        }
    }
}

impl std::error::Error for ErrorPaquete {}

impl From<ErrorRegla> for ErrorPaquete {
    fn from(error: ErrorRegla) -> Self {
        Self::Regla(error)
    }
}
