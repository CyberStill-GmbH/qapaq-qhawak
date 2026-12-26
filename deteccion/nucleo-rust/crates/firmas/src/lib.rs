//! Indicadores conocidos: familias de espionaje y de supervisión, y tiendas de fabricantes.
//!
//! Un certificado solo identifica a una app de espionaje si no es público, de prueba ni compartido entre familias.
//! Lo comprueban el importador y, otra vez, el teléfono al cargar el paquete.
#![forbid(unsafe_code)]

#[cfg(feature = "compilador")]
pub mod compilador;
mod error;
mod formato;
mod indicadores;
mod publicos;

pub use error::{ErrorIndicador, ErrorIndicadores};
pub use formato::{FORMATO, escribir_indicadores, leer_indicadores};
pub use indicadores::{Familia, Indicadores, Tienda, Tipo};

/// Límites. Se aplican al importar y otra vez en el teléfono.
pub mod limites {
    /// Bytes de un paquete compilado.
    pub const PAQUETE_BYTES: usize = 1024 * 1024;
    /// Familias.
    pub const FAMILIAS: usize = 2000;
    /// Paquetes o certificados de una familia o tienda.
    pub const POR_FAMILIA: usize = 500;
    /// Tiendas.
    pub const TIENDAS: usize = 32;
    /// Caracteres de la atribución.
    pub const ATRIBUCION: usize = 1000;
}
