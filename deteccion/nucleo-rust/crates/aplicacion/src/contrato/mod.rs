//! Contrato JSON, versión 1. Los esquemas están en `deteccion/contratos/v1`.
//!
//! Toda entrada se trata como hostil: el tamaño se comprueba antes de analizar y los errores no repiten el
//! contenido recibido, que puede incluir nombres de apps.

mod accesos;
mod analisis;
mod cache;
mod casos;
mod detalle;
mod entrada;
mod historias;
mod linea_base;
mod marca;
mod perfil;
mod salida;

use std::fmt;

use dominio::{DatoInvalido, Lectura, Motivo};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};

pub use analisis::escribir_analisis;
pub use cache::{escribir_cache, leer_cache};
pub use casos::{escribir_casos, leer_casos};
pub use entrada::{leer_observacion_app, leer_observacion_dispositivo};
pub use linea_base::{escribir_linea_base, leer_linea_base};
pub use marca::{escribir_marca, leer_marca};
pub use salida::escribir_informe;

/// Versión del contrato que entiende este motor.
pub const VERSION: u64 = 1;

/// Límites del contrato.
pub mod limites {
    /// Bytes de una observación.
    pub const OBSERVACION_BYTES: usize = 64 * 1024;
    /// Caracteres Unicode de la etiqueta de una app. El recolector debe recortarla antes.
    pub const ETIQUETA_CARACTERES: usize = 200;
    /// Certificados por app.
    pub const CERTIFICADOS: usize = 16;
    /// Servicios de accesibilidad por app. El recolector recorta el resto y lo dice.
    pub const SERVICIOS: usize = 32;
    /// Apps que vigila un servicio de accesibilidad. Con más, el recolector envía solo cuántas son.
    pub const OBJETIVOS: usize = 200;
    /// Señales por observación.
    pub const SENALES: usize = 128;
    /// Bytes de la línea base.
    pub const LINEA_BASE_BYTES: usize = 16 * 1024 * 1024;
    /// Bytes de los análisis guardados.
    pub const CACHE_BYTES: usize = 8 * 1024 * 1024;
    /// Bytes de los casos de respuesta.
    pub const CASOS_BYTES: usize = 1024 * 1024;
    /// Reglas en la evidencia de un caso.
    pub const REGLAS_POR_CASO: usize = 256;
    /// Bytes del informe para Seguridad.
    pub const INFORME_SOC_BYTES: usize = 64 * 1024;
    /// Bytes de la marca del último paquete.
    pub const MARCA_BYTES: usize = 512;
}

/// Un documento no cumple el contrato.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorContrato {
    /// Supera el tamaño admitido, en bytes.
    DemasiadoGrande(usize),
    /// JSON mal formado, o campo desconocido, repetido, ausente o de otro tipo.
    Estructura {
        /// Línea, desde 1.
        linea: usize,
        /// Columna.
        columna: usize,
    },
    /// La versión no es [`VERSION`].
    VersionDesconocida(u64),
    /// El documento es de otro tipo.
    TipoInesperado,
    /// Un campo no cumple su formato.
    CampoInvalido(&'static str),
    /// Un campo supera su límite.
    FueraDeLimite(&'static str),
    /// Un elemento aparece dos veces.
    Repetido(&'static str),
    /// La señal no existe en el catálogo.
    SenalDesconocida,
    /// La señal pertenece a otro ámbito o la calcula el motor.
    SenalNoAdmitida,
    /// El documento es válido, pero no tiene la forma única que escribe el motor.
    NoCanonico,
    /// No se pudo escribir el documento.
    Escritura,
}

impl fmt::Display for ErrorContrato {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DemasiadoGrande(limite) => write!(f, "el documento supera {limite} bytes"),
            Self::Estructura { linea, columna } => {
                write!(
                    f,
                    "estructura inválida en la línea {linea}, columna {columna}"
                )
            }
            Self::VersionDesconocida(v) => {
                write!(
                    f,
                    "versión {v} desconocida; este motor entiende la {VERSION}"
                )
            }
            Self::TipoInesperado => f.write_str("tipo de documento inesperado"),
            Self::CampoInvalido(campo) => write!(f, "{campo} con formato inválido"),
            Self::FueraDeLimite(campo) => write!(f, "{campo} fuera de límite"),
            Self::Repetido(campo) => write!(f, "{campo} con elementos repetidos"),
            Self::SenalDesconocida => f.write_str("señal desconocida"),
            Self::SenalNoAdmitida => f.write_str("señal no admitida en esta observación"),
            Self::NoCanonico => f.write_str("el documento no tiene la forma canónica"),
            Self::Escritura => f.write_str("no se pudo escribir el documento"),
        }
    }
}

impl std::error::Error for ErrorContrato {}

impl From<DatoInvalido> for ErrorContrato {
    fn from(error: DatoInvalido) -> Self {
        Self::CampoInvalido(error.0)
    }
}

impl From<serde_json::Error> for ErrorContrato {
    // El mensaje de serde_json puede repetir contenido: solo se conserva la posición.
    fn from(error: serde_json::Error) -> Self {
        Self::Estructura {
            linea: error.line(),
            columna: error.column(),
        }
    }
}

#[derive(Deserialize)]
struct Cabecera {
    contrato: u64,
    /// Otra versión podría no tenerlo o cambiarlo: solo se comprueba si la versión es la nuestra.
    #[serde(default)]
    tipo: serde_json::Value,
}

/// Comprueba tamaño, versión y tipo antes de leer el resto con el esquema estricto.
fn leer_documento<T: DeserializeOwned>(
    bytes: &[u8],
    tipo: &str,
    limite: usize,
) -> Result<T, ErrorContrato> {
    if bytes.len() > limite {
        return Err(ErrorContrato::DemasiadoGrande(limite));
    }
    let cabecera: Cabecera = serde_json::from_slice(bytes)?;
    if cabecera.contrato != VERSION {
        return Err(ErrorContrato::VersionDesconocida(cabecera.contrato));
    }
    if cabecera.tipo != tipo {
        return Err(ErrorContrato::TipoInesperado);
    }
    Ok(serde_json::from_slice(bytes)?)
}

pub(crate) fn escribir_documento(documento: &impl Serialize) -> Result<Vec<u8>, ErrorContrato> {
    let mut bytes = serde_json::to_vec(documento).map_err(|_| ErrorContrato::Escritura)?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Con `default`, distingue un campo ausente de un `null` explícito, que se rechaza.
fn sin_null<'de, D: Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, bound = "T: Deserialize<'de>")]
struct LecturaJson<T> {
    estado: String,
    #[serde(default, deserialize_with = "sin_null")]
    valor: Option<T>,
    #[serde(default, deserialize_with = "sin_null")]
    motivo: Option<String>,
}

impl<T> LecturaJson<T> {
    fn convertir<U>(
        self,
        campo: &'static str,
        convertir: impl FnOnce(T) -> Result<U, ErrorContrato>,
    ) -> Result<Lectura<U>, ErrorContrato> {
        match (self.estado.as_str(), self.valor, self.motivo) {
            ("presente", Some(valor), None) => convertir(valor).map(Lectura::Presente),
            ("ausente", None, None) => Ok(Lectura::Ausente),
            ("no_comprobable", None, Some(motivo)) => motivo_externo(&motivo),
            _ => Err(ErrorContrato::CampoInvalido(campo)),
        }
    }
}

/// Un motivo interno enviado desde fuera confundiría el origen de la incertidumbre.
fn motivo_externo<T>(nombre: &str) -> Result<Lectura<T>, ErrorContrato> {
    Motivo::desde_nombre(nombre)
        .filter(|m| !m.es_interno())
        .map(Lectura::NoComprobable)
        .ok_or(ErrorContrato::CampoInvalido("motivo"))
}
