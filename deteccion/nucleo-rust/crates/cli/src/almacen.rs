//! Almacén de laboratorio en un archivo. El de Android se implementa en la fase C.

use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use aplicacion::contrato::{ErrorContrato, escribir_linea_base, leer_linea_base, limites};
use aplicacion::{AlmacenLineaBase, ErrorAlmacen, EstadoLineaBase};
use dominio::LineaBase;

/// Sin ruta no conserva nada: cada ejecución es una primera revisión.
pub(crate) struct AlmacenEnArchivo {
    ruta: Option<PathBuf>,
}

impl AlmacenEnArchivo {
    pub(crate) fn nuevo(ruta: Option<PathBuf>) -> Self {
        Self { ruta }
    }
}

impl AlmacenLineaBase for AlmacenEnArchivo {
    fn leer(&self) -> Result<EstadoLineaBase, ErrorAlmacen> {
        let Some(ruta) = &self.ruta else {
            return Ok(EstadoLineaBase::NoCreada);
        };
        match crate::leer(ruta, limites::LINEA_BASE_BYTES) {
            Ok(bytes) => match leer_linea_base(&bytes) {
                Ok(base) => Ok(EstadoLineaBase::Disponible(base)),
                // La escribió otra versión: reemplazarla borraría datos válidos.
                Err(ErrorContrato::VersionDesconocida(_)) => Err(ErrorAlmacen::Lectura),
                Err(_) => Ok(EstadoLineaBase::Danada),
            },
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(EstadoLineaBase::NoCreada),
            Err(_) => Err(ErrorAlmacen::Lectura),
        }
    }

    fn guardar(&mut self, linea_base: &LineaBase) -> Result<(), ErrorAlmacen> {
        let ruta = self.ruta.as_ref().ok_or(ErrorAlmacen::Escritura)?;
        let bytes = escribir_linea_base(linea_base).map_err(|_| ErrorAlmacen::Escritura)?;
        // Escribir aparte y renombrar evita dejar un archivo a medias.
        let mut temporal = ruta.clone().into_os_string();
        temporal.push(".tmp");
        fs::write(&temporal, bytes)
            .and_then(|()| fs::rename(&temporal, ruta))
            .map_err(|_| ErrorAlmacen::Escritura)
    }

    fn borrar(&mut self) -> Result<(), ErrorAlmacen> {
        match self.ruta.as_ref().map(fs::remove_file) {
            None | Some(Ok(())) => Ok(()),
            Some(Err(error)) if error.kind() == ErrorKind::NotFound => Ok(()),
            Some(Err(_)) => Err(ErrorAlmacen::Escritura),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::AlmacenEnArchivo;
    use aplicacion::{AlmacenLineaBase, ErrorAlmacen, EstadoLineaBase};
    use dominio::LineaBase;

    #[test]
    fn distingue_no_creada_disponible_danada_y_de_otra_version() {
        let ruta = std::env::temp_dir().join(format!("qhawak-lab-{}.json", std::process::id()));
        let mut almacen = AlmacenEnArchivo::nuevo(Some(ruta.clone()));
        almacen.borrar().unwrap();
        assert_eq!(almacen.leer().unwrap(), EstadoLineaBase::NoCreada);
        almacen.guardar(&LineaBase::default()).unwrap();
        assert_eq!(
            almacen.leer().unwrap(),
            EstadoLineaBase::Disponible(LineaBase::default())
        );
        std::fs::write(&ruta, b"{").unwrap();
        assert_eq!(almacen.leer().unwrap(), EstadoLineaBase::Danada);
        std::fs::write(&ruta, br#"{"contrato":2,"tipo":"linea_base","apps":[]}"#).unwrap();
        assert_eq!(almacen.leer(), Err(ErrorAlmacen::Lectura));
        std::fs::write(&ruta, br#"{"contrato":2,"kind":"otra"}"#).unwrap();
        assert_eq!(almacen.leer(), Err(ErrorAlmacen::Lectura));
        almacen.borrar().unwrap();
        assert_eq!(almacen.leer().unwrap(), EstadoLineaBase::NoCreada);
    }
}
