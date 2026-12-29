//! Análisis del archivo de una app instalada: puertos y caso de uso.

use std::fmt;

use dominio::{AnalisisApk, InformadoPorAndroid, Lectura, LecturaAnalisis, Motivo};

/// Fallo al leer un archivo. No incluye rutas ni contenido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ErrorLectura;

impl fmt::Display for ErrorLectura {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("no se pudo leer el archivo de la app")
    }
}

impl std::error::Error for ErrorLectura {}

/// Un archivo de la app, abierto solo para leer.
pub trait FuenteApk {
    /// Bytes del archivo.
    fn tamano(&self) -> Result<u64, ErrorLectura>;
    /// Lee desde una posición. Devuelve cuánto leyó; cero al final.
    fn leer(&self, desde: u64, destino: &mut [u8]) -> Result<usize, ErrorLectura>;
}

/// Qué hacer antes de leer el siguiente bloque.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Continuar {
    /// Seguir.
    Si,
    /// La persona canceló.
    Cancelado,
    /// Se acabó el tiempo.
    SinTiempo,
}

/// Lo aporta quien llama: el motor no consulta el reloj.
pub trait Control {
    /// Se pregunta antes de cada bloque.
    fn continuar(&self) -> Continuar;
}

/// Tope de cada recurso. No hay valores por defecto: se fijan después de medir.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LimitesAnalisis {
    /// Archivos de la app, contando el base.
    pub piezas: usize,
    /// Archivos internos por pieza.
    pub entradas: usize,
    /// Bytes por lectura.
    pub bloque: usize,
    /// Bytes descomprimidos en toda la app.
    pub descomprimido: u64,
    /// Bytes descomprimidos por archivo interno.
    pub por_entrada: u64,
    /// Bytes de un manifiesto, un DEX, un índice o un APK incrustado, que se leen enteros.
    pub en_memoria: usize,
    /// Filas de cada tabla de un DEX.
    pub filas_dex: u32,
    /// Archivos incrustados que se anotan.
    pub incrustados: usize,
    /// Bytes mínimos para medir si un archivo parece cifrado.
    pub entropia_desde: u64,
    /// Milésimas de bit por byte, de 0 a 8000, a partir de las que parece cifrado.
    pub entropia_minima: u32,
}

/// Lo que hay que analizar.
pub struct SolicitudAnalisis<'a> {
    /// APK base.
    pub base: &'a dyn FuenteApk,
    /// Divisiones, en cualquier orden.
    pub divisiones: Vec<&'a dyn FuenteApk>,
    /// Lo que Android informa de la app.
    pub informado: &'a InformadoPorAndroid,
}

/// Impide empezar el análisis. Todo lo demás se anota en el resultado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorAnalisis {
    /// No se puede leer el archivo base.
    SinAcceso,
    /// El archivo base no se puede abrir como APK.
    NoEsZip,
}

impl fmt::Display for ErrorAnalisis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::SinAcceso => "no se pudo leer la app",
            Self::NoEsZip => "el archivo de la app no se puede abrir",
        })
    }
}

impl std::error::Error for ErrorAnalisis {}

/// Lee archivos hostiles sin ejecutarlos ni copiarlos.
pub trait AnalizadorApk {
    /// Cambia siempre que los mismos bytes puedan dar otro resultado. Invalida los análisis guardados.
    fn version(&self) -> u32;
    /// Analiza una app.
    fn analizar(
        &self,
        solicitud: &SolicitudAnalisis<'_>,
        limites: &LimitesAnalisis,
        control: &dyn Control,
    ) -> Result<AnalisisApk, ErrorAnalisis>;
}

/// Acceso a los archivos de una app instalada. Cada llamada consulta a Android de nuevo.
pub trait AppInstalada {
    /// Versión, fecha de actualización, rutas y tamaños. Si algo cambia, es otra app.
    type Identidad: PartialEq;
    /// Archivo abierto.
    type Fuente: FuenteApk;

    /// Identidad actual.
    fn identidad(&self) -> Result<Self::Identidad, ErrorLectura>;
    /// Abre el base y las divisiones de esa identidad. Una división que no se abre se entrega como fuente que falla.
    fn abrir(&self, identidad: &Self::Identidad) -> Result<Vec<Self::Fuente>, ErrorLectura>;
    /// Lo que Android informa ahora.
    fn informado(&self) -> InformadoPorAndroid;
}

/// Analiza una app y descarta lo leído si se actualizó mientras tanto. Repite una sola vez.
///
/// Con `esperada`, solo sirve esa: si la app ya es otra, sus señales y su archivo serían de momentos distintos.
pub fn analizar_app<A: AppInstalada>(
    app: &A,
    esperada: Option<&A::Identidad>,
    analizador: &impl AnalizadorApk,
    limites: &LimitesAnalisis,
    control: &dyn Control,
) -> LecturaAnalisis {
    const FALLO: LecturaAnalisis = Lectura::NoComprobable(Motivo::ErrorLectura);
    for _ in 0..2 {
        match control.continuar() {
            Continuar::Si => {}
            Continuar::Cancelado => return Lectura::NoComprobable(Motivo::Cancelado),
            Continuar::SinTiempo => return Lectura::NoComprobable(Motivo::TiempoAgotado),
        }
        let Ok(antes) = app.identidad() else {
            return FALLO;
        };
        if esperada.is_some_and(|e| *e != antes) {
            break;
        }
        let resultado = app.abrir(&antes).ok().and_then(|fuentes| {
            let (base, divisiones) = fuentes.split_first()?;
            let solicitud = SolicitudAnalisis {
                base,
                divisiones: divisiones.iter().map(|f| f as &dyn FuenteApk).collect(),
                informado: &app.informado(),
            };
            analizador.analizar(&solicitud, limites, control).ok()
        });
        match app.identidad() {
            Ok(despues) if despues == antes => return resultado.map_or(FALLO, Lectura::Presente),
            Ok(_) => {}
            Err(_) => return FALLO,
        }
    }
    Lectura::NoComprobable(Motivo::CambioDuranteLaLectura)
}
