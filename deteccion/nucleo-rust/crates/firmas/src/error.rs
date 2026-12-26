//! Errores tipados. No repiten el contenido recibido.

use std::fmt;

/// Un indicador no es válido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorIndicador {
    /// Un campo no cumple su formato o su límite.
    Campo(&'static str),
    /// Una familia sin paquetes ni certificados, o dos iguales.
    Familia,
    /// No hay ninguna familia de espionaje: todo parecería limpio.
    SinFamilias,
    /// Un certificado de prueba o público.
    CertificadoPublico,
    /// Un certificado de espionaje que también es de otra familia.
    CertificadoCompartido,
    /// Un paquete figura en familias de distinto tipo: no se sabría qué decir.
    PaqueteEnVariosTipos,
    /// Una app de doble uso que no es parte de una familia de espionaje con su mismo certificado.
    DobleUsoSuelto,
    /// Una tienda repetida, sin forma de verificarla o que es Google Play.
    Tienda,
}

impl fmt::Display for ErrorIndicador {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Campo(campo) => return write!(f, "{campo} no válido o fuera de límite"),
            Self::Familia => "familia vacía o repetida",
            Self::SinFamilias => "no hay familias de espionaje",
            Self::CertificadoPublico => "un certificado de prueba no identifica a nadie",
            Self::CertificadoCompartido => "un certificado de espionaje es de varias familias",
            Self::PaqueteEnVariosTipos => "un paquete figura en familias de distinto tipo",
            Self::DobleUsoSuelto => "una app de doble uso no corresponde a ninguna familia",
            Self::Tienda => "tienda repetida, sin verificación posible o que no es una tienda",
        })
    }
}

impl std::error::Error for ErrorIndicador {}

/// El paquete compilado no es válido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorIndicadores {
    /// Supera [`crate::limites::PAQUETE_BYTES`].
    DemasiadoGrande,
    /// No cumple la estructura.
    Estructura,
    /// Es de un formato que este motor no entiende.
    FormatoDesconocido(u64),
    /// Un indicador no es válido.
    Indicador(ErrorIndicador),
    /// Es válido, pero no tiene la forma única que produce el compilador.
    NoCanonico,
    /// No se pudo escribir.
    Escritura,
}

impl fmt::Display for ErrorIndicadores {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DemasiadoGrande => f.write_str("el paquete de indicadores es demasiado grande"),
            Self::Estructura => f.write_str("estructura del paquete no válida"),
            Self::FormatoDesconocido(v) => write!(f, "formato de indicadores {v} desconocido"),
            Self::Indicador(error) => write!(f, "indicador no válido: {error}"),
            Self::NoCanonico => f.write_str("el paquete no tiene la forma canónica"),
            Self::Escritura => f.write_str("no se pudo escribir el paquete"),
        }
    }
}

impl std::error::Error for ErrorIndicadores {}

impl From<ErrorIndicador> for ErrorIndicadores {
    fn from(error: ErrorIndicador) -> Self {
        Self::Indicador(error)
    }
}
