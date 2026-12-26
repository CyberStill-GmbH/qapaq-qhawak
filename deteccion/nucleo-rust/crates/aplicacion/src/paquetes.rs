//! Paquete de reglas e indicadores, y de dónde se acepta.

use std::fmt;

use dominio::Fecha;

/// Reglas e indicadores que viajan juntos, con una sola versión.
///
/// Que exista uno no dice de dónde viene: quien lo abre debe haber comprobado antes que es de fiar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paquete {
    /// Crece con cada paquete. Es también la versión de las reglas y de los indicadores.
    pub version: u64,
    /// Día en que se preparó.
    pub emitido: Fecha,
    /// Último día en que se considera al día.
    pub vence: Fecha,
    /// Reglas compiladas.
    pub reglas: Vec<u8>,
    /// Indicadores compilados.
    pub indicadores: Vec<u8>,
}

/// Un paquete no se acepta. No incluye su contenido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorPaquete {
    /// Supera el tamaño admitido.
    DemasiadoGrande,
    /// No tiene la forma esperada.
    Estructura,
    /// Es de un formato que esta versión no entiende.
    FormatoDesconocido(u64),
    /// No es, byte a byte, el que venía con la app.
    NoEsElIncluido,
}

impl fmt::Display for ErrorPaquete {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DemasiadoGrande => f.write_str("el paquete es demasiado grande"),
            Self::Estructura => f.write_str("estructura del paquete no válida"),
            Self::FormatoDesconocido(v) => write!(f, "formato de paquete {v} desconocido"),
            Self::NoEsElIncluido => f.write_str("no es el paquete incluido en la app"),
        }
    }
}

impl std::error::Error for ErrorPaquete {}
