//! Motor de reglas declarativas.
//!
//! Las condiciones no admiten negación. Solo las exclusiones (`salvo`) pueden descartar una regla, y para ello
//! deben estar comprobadas. De ahí se sigue que una señal no comprobable nunca reduce la gravedad.
#![forbid(unsafe_code)]

mod cadena;
#[cfg(feature = "compilador")]
pub mod compilador;
mod conjunto;
mod error;
mod evaluacion;
#[cfg(feature = "compilador")]
pub mod familias;
mod formato;
mod regla;

pub use conjunto::{Canal, ConjuntoReglas};
pub use error::{ErrorPaquete, ErrorRegla};
pub use formato::{FORMATO, escribir_paquete, leer_paquete};
pub use regla::{Condicion, Estado, REGLA_DE_IDENTIDAD, Rebaja, Regla, Variante};

/// Límites de reglas y paquetes. Se aplican al compilar y otra vez en el teléfono.
pub mod limites {
    /// Bytes de un paquete compilado.
    pub const PAQUETE_BYTES: usize = 512 * 1024;
    /// Reglas por conjunto.
    pub const REGLAS: usize = 500;
    /// Cadenas por conjunto.
    pub const CADENAS: usize = 32;
    /// Profundidad de una condición.
    pub const PROFUNDIDAD: usize = 6;
    /// Señales y operadores por condición.
    pub const NODOS: usize = 64;
    /// Caracteres de un título.
    pub const TITULO: usize = 120;
    /// Caracteres de una explicación o un falso positivo.
    pub const TEXTO: usize = 1000;
    /// Elementos de cualquier otra lista de una regla.
    pub const LISTA: usize = 32;
}
