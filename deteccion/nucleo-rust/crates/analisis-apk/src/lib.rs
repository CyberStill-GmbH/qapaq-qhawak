//! Lector propio de APK. Trata cada archivo como hostil: no ejecuta, no escribe y no copia nada.
//!
//! Lee como Android y anota lo raro en vez de corregirlo, porque la deformación es la evidencia.
#![forbid(unsafe_code)]

mod analizador;
mod archivo;
mod binario;
mod contenido;
mod dex;
mod inflado;
mod lector;
mod manifiesto;
mod zip;

pub use analizador::Analizador;
pub use archivo::ArchivoApk;
