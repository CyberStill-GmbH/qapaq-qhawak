//! Reconoce una app que imita el nombre y el icono de otra protegida.
//!
//! Sin una lista aprobada no hace nada. Un parecido suelto no significa nada: lo decide la regla que junta varios.
#![forbid(unsafe_code)]

mod icono;
mod nombre;
mod protegidas;

pub use icono::HuellaDeIcono;
pub use nombre::Nombre;
pub use protegidas::{ConApariencia, ErrorProtegida, MAXIMO_PROTEGIDAS, Protegida, Protegidas};
