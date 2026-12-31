//! Los archivos que Kotlin guarda y el motor entiende. Aquí solo pasan bytes de un lado a otro.

use deteccion::contrato::{escribir_casos, escribir_linea_base, leer_casos, leer_linea_base};
use deteccion::{
    AlmacenCache, AlmacenCasos, AlmacenLineaBase, AlmacenPaquetes, CacheAnalisis, Casos,
    ErrorAlmacen, EstadoCache, EstadoCasos, EstadoLineaBase, EstadoMarca, Marca,
};
use deteccion_dominio::LineaBase;

/// Archivo privado del motor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum ArchivoFfi {
    LineaBase,
    Casos,
}

/// No dice qué archivo ni por qué: podría acabar en un registro.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum ErrorArchivoFfi {
    #[error("no se pudo usar el archivo")]
    Fallo,
}

impl From<uniffi::UnexpectedUniFFICallbackError> for ErrorArchivoFfi {
    fn from(_: uniffi::UnexpectedUniFFICallbackError) -> Self {
        Self::Fallo
    }
}

/// Lo implementa Android, con reemplazo atómico y fuera de las copias de seguridad.
#[uniffi::export(with_foreign)]
pub trait AlmacenFfi: Send + Sync {
    /// `None` solo si nunca se guardó.
    fn leer(&self, archivo: ArchivoFfi) -> Result<Option<Vec<u8>>, ErrorArchivoFfi>;
    fn guardar(&self, archivo: ArchivoFfi, contenido: Vec<u8>) -> Result<(), ErrorArchivoFfi>;
    fn borrar(&self, archivo: ArchivoFfi) -> Result<(), ErrorArchivoFfi>;
}

pub(crate) struct Archivos<'a>(pub(crate) &'a dyn AlmacenFfi);

impl Archivos<'_> {
    fn bytes(&self, archivo: ArchivoFfi) -> Result<Option<Vec<u8>>, ErrorAlmacen> {
        self.0.leer(archivo).map_err(|_| ErrorAlmacen::Lectura)
    }

    fn reemplazar(&self, archivo: ArchivoFfi, bytes: Vec<u8>) -> Result<(), ErrorAlmacen> {
        self.0
            .guardar(archivo, bytes)
            .map_err(|_| ErrorAlmacen::Escritura)
    }

    fn quitar(&self, archivo: ArchivoFfi) -> Result<(), ErrorAlmacen> {
        self.0.borrar(archivo).map_err(|_| ErrorAlmacen::Escritura)
    }
}

impl AlmacenLineaBase for Archivos<'_> {
    fn leer(&self) -> Result<EstadoLineaBase, ErrorAlmacen> {
        Ok(match self.bytes(ArchivoFfi::LineaBase)? {
            None => EstadoLineaBase::NoCreada,
            Some(b) => {
                leer_linea_base(&b).map_or(EstadoLineaBase::Danada, EstadoLineaBase::Disponible)
            }
        })
    }

    fn guardar(&mut self, linea_base: &LineaBase) -> Result<(), ErrorAlmacen> {
        let bytes = escribir_linea_base(linea_base).map_err(|_| ErrorAlmacen::Escritura)?;
        self.reemplazar(ArchivoFfi::LineaBase, bytes)
    }

    fn borrar(&mut self) -> Result<(), ErrorAlmacen> {
        self.quitar(ArchivoFfi::LineaBase)
    }
}

impl AlmacenCasos for Archivos<'_> {
    fn leer(&self) -> Result<EstadoCasos, ErrorAlmacen> {
        Ok(match self.bytes(ArchivoFfi::Casos)? {
            None => EstadoCasos::Ninguno,
            Some(b) => leer_casos(&b).map_or(EstadoCasos::Danados, EstadoCasos::Disponibles),
        })
    }

    fn guardar(&mut self, casos: &Casos) -> Result<(), ErrorAlmacen> {
        let bytes = escribir_casos(casos).map_err(|_| ErrorAlmacen::Escritura)?;
        self.reemplazar(ArchivoFfi::Casos, bytes)
    }

    fn borrar(&mut self) -> Result<(), ErrorAlmacen> {
        self.quitar(ArchivoFfi::Casos)
    }
}

/// No hay clave de producción: ningún paquete puede venir de fuera, y no hay nada que guardar.
pub(crate) struct SinPaquetes;

impl AlmacenPaquetes for SinPaquetes {
    fn leer_paquete(&self) -> Result<Option<Vec<u8>>, ErrorAlmacen> {
        Ok(None)
    }

    fn guardar_paquete(&mut self, _: &[u8]) -> Result<(), ErrorAlmacen> {
        Err(ErrorAlmacen::Escritura)
    }

    fn leer_marca(&self) -> Result<EstadoMarca, ErrorAlmacen> {
        Ok(EstadoMarca::Ninguna)
    }

    fn guardar_marca(&mut self, _: Marca) -> Result<(), ErrorAlmacen> {
        Err(ErrorAlmacen::Escritura)
    }
}

/// La app todavía no abre archivos de otras apps.
pub(crate) struct SinAnalisis;

impl AlmacenCache for SinAnalisis {
    fn leer(&self) -> Result<EstadoCache, ErrorAlmacen> {
        Err(ErrorAlmacen::Lectura)
    }

    fn guardar(&mut self, _: &CacheAnalisis) -> Result<(), ErrorAlmacen> {
        Err(ErrorAlmacen::Escritura)
    }

    fn borrar(&mut self) -> Result<(), ErrorAlmacen> {
        Ok(())
    }
}
