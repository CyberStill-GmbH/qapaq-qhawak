//! Dominio del motor de detección. No depende de ningún otro crate, formato ni plataforma.
//!
//! La invariante central es que un dato no comprobable nunca equivale a un dato seguro: se propaga como
//! [`Lectura::NoComprobable`] hasta el resultado y nunca reduce la gravedad.
#![forbid(unsafe_code)]

mod catalogo;
mod coincidencia;
mod hallazgo;
mod identidad;
mod lectura;
mod linea_base;
mod observacion;
mod respuesta;
mod senal;

pub use coincidencia::{Coincidencias, Origen};
pub use hallazgo::{
    Clasificacion, Confianza, DeteccionSinActivar, Gravedad, Guia, Hallazgo, IdRegla,
    ReferenciaRegla, ReglaExcluida, ReglaSinComprobar, ResultadoReglas, SenalSinComprobar,
    Veredicto,
};
pub use identidad::{DatoInvalido, Fecha, Huella, HuellaSha1, HuellaSha256, Paquete};
pub use lectura::{Lectura, Motivo, Valor};
pub use linea_base::{CambiosApp, LineaBase, OrigenVisto, PermisoGuardado, Permisos, RegistroApp};
pub use observacion::{INSTALADOR_PLAY, ObservacionApp, ObservacionDispositivo};
pub use respuesta::{
    Caducidad, Camino, Caso, Cierre, Evento, EventoFueraDeLugar, Evidencia, Observado, Paso,
    Progreso, Ruta,
};
pub use senal::{Ambito, Capacidad, IdSenal, Identidad, Nivel, Rasgo, SenalDispositivo, Senales};
