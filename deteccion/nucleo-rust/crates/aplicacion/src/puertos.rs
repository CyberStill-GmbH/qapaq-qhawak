//! Puertos de salida. Los adaptadores viven en otros crates o en la plataforma.

use std::collections::BTreeSet;
use std::fmt;

use dominio::{
    Ambito, AnalisisApk, Cadena, CambiosApp, Coincidencias, Correlacion, DeteccionSinActivar,
    HuellaSha256, Iniciadores, LineaBase, Momento, ObservacionApp, Origen, Paquete, Perfil,
    Respaldo, ResultadoReglas, Senales,
};

/// Evalúa reglas. Debe ser determinista: las mismas señales producen el mismo resultado.
pub trait EvaluadorReglas {
    /// Evalúa las reglas de un ámbito.
    fn evaluar(&self, ambito: Ambito, senales: &Senales) -> ResultadoReglas;
    /// Detecciones que este conjunto no aplica todavía.
    fn sin_activar(&self) -> &[DeteccionSinActivar];
    /// Cadenas que cuentan varias reglas como una historia. Ninguna mientras no se activen.
    fn cadenas(&self) -> &[Cadena] {
        &[]
    }
}

/// Compara una app con los indicadores conocidos y comprueba la tienda que la instaló.
pub trait CatalogoIndicadores {
    /// Versión de los indicadores.
    fn version(&self) -> u64;
    /// Compara una app.
    fn comparar(&self, app: &ObservacionApp) -> Coincidencias;
    /// Cualquiera puede firmar con ese certificado: compartirlo no relaciona a dos apps.
    fn es_certificado_publico(&self, huella: &HuellaSha256) -> bool;
    /// Entidad protegida a la que se parece, si hay una lista con la que comparar.
    fn parecida(&self, _: &ObservacionApp) -> Option<String> {
        None
    }
}

/// App revisada, con sus reglas ya evaluadas.
#[derive(Debug, Clone, Copy)]
pub struct AppCorrelada<'a> {
    /// Lo observado.
    pub observacion: &'a ObservacionApp,
    /// Origen de hoy.
    pub origen: Origen,
    /// Diferencias con la línea base.
    pub cambios: &'a CambiosApp,
    /// Resultado de las reglas. No puede cambiar.
    pub resultado: &'a ResultadoReglas,
    /// Quién la instaló, lo de hoy incluido.
    pub iniciadores: Option<&'a Iniciadores>,
    /// Análisis de su archivo, si se hizo.
    pub analisis: Option<&'a AnalisisApk>,
    /// Las señales con que se evaluaron las reglas.
    pub senales: &'a Senales,
    /// Qué puede hacer.
    pub perfil: &'a Perfil,
    /// Qué sostiene cada explicación.
    pub respaldo: &'a [Respaldo],
}

/// Lo que se relaciona.
#[derive(Clone, Copy)]
pub struct EntradaCorrelacion<'a> {
    /// Apps revisadas. El orden no importa.
    pub apps: &'a [AppCorrelada<'a>],
    /// Apps instaladas, si la lista es completa.
    pub inventario: Option<&'a BTreeSet<Paquete>>,
    /// Lo que se sabía de las apps que no se revisan hoy.
    pub linea_base: &'a LineaBase,
    /// Cuándo se hace la revisión.
    pub momento: Momento,
    /// Cadenas por reconocer.
    pub cadenas: &'a [Cadena],
    /// Cómo está el teléfono, si se observó.
    pub dispositivo: Option<&'a Senales>,
    /// Certificados con los que puede firmar cualquiera.
    pub es_certificado_publico: &'a dyn Fn(&HuellaSha256) -> bool,
}

/// Relaciona lo encontrado. No falla: lo que no cabe queda recortado, y así lo dice.
pub trait Correlador {
    /// Construye el grafo de una revisión. Las mismas entradas, en cualquier orden, dan el mismo.
    fn correlacionar(&self, entrada: &EntradaCorrelacion<'_>) -> Correlacion;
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
            Self::Lectura => "no se pudo leer lo guardado",
            Self::Escritura => "no se pudo guardar",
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
