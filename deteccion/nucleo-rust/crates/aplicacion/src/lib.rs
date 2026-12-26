//! Casos de uso del motor, puertos que otros crates implementan y contrato JSON versionado.
#![forbid(unsafe_code)]

mod casos;
pub mod contrato;
mod paquetes;
mod puertos;

pub use casos::{
    ErrorAceptar, ErrorRevision, InformeApp, InformeRevision, ReferenciaLineaBase,
    SolicitudRevision, aceptar_cambios, borrar_datos, revisar,
};
pub use paquetes::{ErrorPaquete, Paquete};
pub use puertos::{
    AlmacenLineaBase, CatalogoIndicadores, ErrorAlmacen, EstadoLineaBase, EvaluadorReglas,
};

/// Máximo de apps por revisión y de registros en la línea base.
pub const MAXIMO_APPS: usize = 2000;
