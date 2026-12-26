//! Puertos de salida. Los adaptadores viven en otros crates o en la plataforma.

use std::fmt;

use dominio::{
    Ambito, Coincidencias, DeteccionSinActivar, LineaBase, ObservacionApp, ResultadoReglas, Senales,
};

/// Evalúa reglas. Debe ser determinista: las mismas señales producen el mismo resultado.
pub trait EvaluadorReglas {
    /// Evalúa las reglas de un ámbito.
    fn evaluar(&self, ambito: Ambito, senales: &Senales) -> ResultadoReglas;
    /// Detecciones que este conjunto no aplica todavía.
    fn sin_activar(&self) -> &[DeteccionSinActivar];
}

/// Compara una app con los indicadores conocidos y comprueba la tienda que la instaló.
pub trait CatalogoIndicadores {
    /// Versión de los indicadores.
    fn version(&self) -> u64;
    /// Compara una app.
    fn comparar(&self, app: &ObservacionApp) -> Coincidencias;
}

/// Lo que encontró el almacén.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EstadoLineaBase {
    /// Nunca se guardó o la persona la borró.
    NoCreada,
    /// Lista para comparar.
    Disponible(LineaBase),
    /// Existe, pero su contenido no es válido.
    Danada,
}

/// Fallo de entrada o salida. No incluye rutas ni contenido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorAlmacen {
    /// No se pudo leer.
    Lectura,
    /// No se pudo escribir o borrar.
    Escritura,
}

impl fmt::Display for ErrorAlmacen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Lectura => "no se pudo leer la línea base",
            Self::Escritura => "no se pudo escribir la línea base",
        })
    }
}

impl std::error::Error for ErrorAlmacen {}

/// Guarda la línea base.
///
/// En Android debe usar almacenamiento interno privado, excluido de copias y transferencias, y reemplazar el
/// archivo de forma atómica. Debe distinguir un archivo dañado ([`EstadoLineaBase::Danada`]) de un fallo
/// pasajero ([`ErrorAlmacen::Lectura`]): solo el primero autoriza a crear una línea base nueva.
pub trait AlmacenLineaBase {
    /// Lee la línea base.
    fn leer(&self) -> Result<EstadoLineaBase, ErrorAlmacen>;
    /// Reemplaza la línea base completa.
    fn guardar(&mut self, linea_base: &LineaBase) -> Result<(), ErrorAlmacen>;
    /// Borra todo lo guardado.
    fn borrar(&mut self) -> Result<(), ErrorAlmacen>;
}
