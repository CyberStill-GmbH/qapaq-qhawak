//! Archivo del teléfono, abierto solo para leer.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use aplicacion::{ErrorLectura, FuenteApk};

/// Archivo de una app instalada.
#[derive(Debug)]
pub struct ArchivoApk(File);

impl ArchivoApk {
    /// Abre un archivo normal. El error no repite la ruta.
    pub fn abrir(ruta: &Path) -> Result<Self, ErrorLectura> {
        let archivo = File::open(ruta).map_err(|_| ErrorLectura)?;
        match archivo.metadata() {
            Ok(datos) if datos.is_file() => Ok(Self(archivo)),
            _ => Err(ErrorLectura),
        }
    }
}

impl FuenteApk for ArchivoApk {
    fn tamano(&self) -> Result<u64, ErrorLectura> {
        self.0.metadata().map(|d| d.len()).map_err(|_| ErrorLectura)
    }

    fn leer(&self, desde: u64, destino: &mut [u8]) -> Result<usize, ErrorLectura> {
        let mut archivo = &self.0;
        archivo
            .seek(SeekFrom::Start(desde))
            .and_then(|_| archivo.read(destino))
            .map_err(|_| ErrorLectura)
    }
}
