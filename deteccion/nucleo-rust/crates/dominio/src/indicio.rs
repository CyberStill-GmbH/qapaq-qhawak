//! Cuánto pesa cada evidencia.

use crate::catalogo::enumeracion;
use crate::{Capacidad, IdSenal};

enumeracion! {
    /// Peso de una evidencia. No es una probabilidad.
    Fuerza {
        Contexto => "contexto", "Ayuda a entender, pero no demuestra nada";
        Apoyo => "apoyo", "Encaja, y también aparece en apps legítimas";
        Fuerte => "fuerte", "Es difícil de explicar en una app corriente";
        Determinante => "determinante", "Identifica a la app";
    }
}

/// Origen común de varias evidencias. Las que comparten raíz cuentan una sola vez.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Raiz {
    /// Coincidencia con un indicador conocido.
    Identidad,
    /// Un acceso, en cualquiera de sus niveles.
    Acceso(Capacidad),
    /// Cómo se muestra la app.
    Apariencia,
    /// Emular o leer tarjetas.
    Nfc,
    /// Certificado que la firma.
    Certificado,
    /// Lo que también deja un protector comercial.
    ContenidoOculto,
    /// Quién la instaló.
    Origen,
    /// Una señal suelta, que solo ayuda a entender.
    Senal(IdSenal),
}

impl Raiz {
    /// Nombre estable.
    pub fn nombre(self) -> String {
        match self {
            Self::Identidad => "identidad".to_owned(),
            Self::Acceso(c) => c.nombre().to_owned(),
            Self::Apariencia => "apariencia".to_owned(),
            Self::Nfc => "nfc".to_owned(),
            Self::Certificado => "certificado".to_owned(),
            Self::ContenidoOculto => "contenido_oculto".to_owned(),
            Self::Origen => "origen".to_owned(),
            Self::Senal(s) => s.nombre(),
        }
    }
}
