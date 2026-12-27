//! Indicadores conocidos: familias de espionaje y de supervisión, y tiendas de fabricantes. También, qué paquetes de
//! reglas se aceptan.
//!
//! Un certificado solo identifica a una app de espionaje si no es público, de prueba ni compartido entre familias.
//! Lo comprueban el importador y, otra vez, el teléfono al cargar el paquete.
#![forbid(unsafe_code)]

#[cfg(feature = "compilador")]
pub mod compilador;
mod error;
mod firma;
mod formato;
mod indicadores;
mod paquete;
mod publicos;
mod salto;

pub use error::{ErrorIndicador, ErrorIndicadores};
pub use firma::{CLAVES_DE_PRODUCCION, Clave, ClavesDeConfianza, Verificador, mensaje, sellar};
pub use formato::{FORMATO, escribir_indicadores, leer_indicadores};
pub use indicadores::{Familia, Indicadores, Tienda, Tipo};
pub use paquete::{abrir_incluido, escribir_paquete, huella};
pub use salto::{APROBADORES_DE_SALTOS, Aprobacion, ErrorSalto, comprobar_salto, mensaje_de_salto};

/// Límites. Se aplican al importar y otra vez en el teléfono.
pub mod limites {
    /// Bytes de un paquete compilado.
    pub const PAQUETE_BYTES: usize = 1024 * 1024;
    /// Bytes de la cabecera de un paquete de reglas, con su salto de línea.
    pub const CABECERA_BYTES: usize = 512;
    /// Bytes de un paquete de reglas completo.
    pub const PAQUETE_COMPLETO_BYTES: usize = 2 * 1024 * 1024;
    /// Bytes de un paquete firmado: el anterior, la marca del formato, la huella de la clave y la firma.
    pub const PAQUETE_FIRMADO_BYTES: usize = PAQUETE_COMPLETO_BYTES + 8 + 32 + 64;
    /// Familias.
    pub const FAMILIAS: usize = 2000;
    /// Paquetes o certificados de una familia o tienda.
    pub const POR_FAMILIA: usize = 500;
    /// Tiendas.
    pub const TIENDAS: usize = 32;
    /// Caracteres de la atribución.
    pub const ATRIBUCION: usize = 1000;
}
