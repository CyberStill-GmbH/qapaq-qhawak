//! Lectura de tres estados.

use crate::catalogo::enumeracion;

enumeracion! {
    /// Por qué un dato no pudo comprobarse.
    Motivo {
        VersionAndroid => "version_android", "Esta versión de Android no ofrece el dato";
        RestringidoPorSistema => "restringido_por_sistema", "Android limita la lectura a las apps del sistema";
        PermisoFaltante => "permiso_faltante", "Falta un permiso para leer el dato";
        ErrorLectura => "error_lectura", "La lectura falló";
        TiempoAgotado => "tiempo_agotado", "La lectura superó el tiempo disponible";
        Cancelado => "cancelado", "La revisión se canceló antes de leer el dato";
        NoInformada => "no_informada", "La observación no incluye el dato";
        InstaladorNoRegistrado => "instalador_no_registrado", "Android no registra qué app hizo la instalación";
        CertificadoSinPublicar => "certificado_sin_publicar", "El paquete es de una app conocida, pero la fuente no publica su certificado";
        PrimeraRevision => "primera_revision", "Es la primera revisión y aún no hay con qué comparar";
        RegistroAusente => "registro_ausente", "No hay un registro anterior de esta app";
        CambioDuranteLaLectura => "cambio_durante_la_lectura", "La app se actualizó mientras se leía";
        RegistroDanado => "registro_danado", "El registro anterior está dañado o no se pudo leer";
    }
}

impl Motivo {
    /// Motivos que solo asigna el motor. El recolector no puede declararlos.
    pub const fn es_interno(self) -> bool {
        matches!(
            self,
            Self::NoInformada
                | Self::InstaladorNoRegistrado
                | Self::CertificadoSinPublicar
                | Self::PrimeraRevision
                | Self::RegistroAusente
                | Self::RegistroDanado
                | Self::CambioDuranteLaLectura
        )
    }
}

/// Un dato presente, ausente o no comprobable. `Ausente` afirma que se comprobó y no está.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Lectura<T> {
    /// Se comprobó y está.
    Presente(T),
    /// Se comprobó y no está.
    Ausente,
    /// No se pudo comprobar. Nunca equivale a `Ausente`.
    NoComprobable(Motivo),
}

/// Estado de una señal.
pub type Valor = Lectura<()>;

impl<T> Lectura<T> {
    /// El dato, si se comprobó y está.
    pub const fn dato(&self) -> Option<&T> {
        match self {
            Self::Presente(dato) => Some(dato),
            Self::Ausente | Self::NoComprobable(_) => None,
        }
    }

    /// `Some(true)` presente, `Some(false)` ausente, `None` no comprobable.
    pub const fn comprobado(&self) -> Option<bool> {
        match self {
            Self::Presente(_) => Some(true),
            Self::Ausente => Some(false),
            Self::NoComprobable(_) => None,
        }
    }
}
