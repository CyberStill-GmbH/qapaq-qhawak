//! Lo que el recolector vio de una app o del dispositivo.

use std::collections::BTreeSet;

use crate::{
    Fecha, HuellaSha1, HuellaSha256, IdSenal, Lectura, Motivo, Paquete, Rasgo, Senales, Valor,
};

/// Paquete de Google Play Store como instalador.
pub const INSTALADOR_PLAY: &str = "com.android.vending";

/// Observación de una app instalada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservacionApp {
    /// Identificador.
    pub paquete: Paquete,
    /// `longVersionCode`.
    pub version_codigo: Lectura<u64>,
    /// Nombre visible. Lo elige la app observada: es texto hostil.
    pub etiqueta: Lectura<String>,
    /// Instalador registrado. `Ausente` significa que Android respondió que no hay ninguno.
    pub instalador: Lectura<Paquete>,
    /// Certificados de firma vigentes.
    pub certificados_sha256: Lectura<BTreeSet<HuellaSha256>>,
    /// Los mismos certificados en SHA-1, solo para comparar con indicadores externos.
    pub certificados_sha1: Lectura<BTreeSet<HuellaSha1>>,
    /// Señales recolectadas.
    pub senales: Senales,
}

impl ObservacionApp {
    /// Interpreta el instalador. Un instalador sin registrar no demuestra ningún origen.
    pub fn instalador_fuera_de_play(&self) -> Valor {
        match &self.instalador {
            Lectura::Presente(p) if p.texto() == INSTALADOR_PLAY => Lectura::Ausente,
            Lectura::Presente(_) => Lectura::Presente(()),
            Lectura::Ausente => Lectura::NoComprobable(Motivo::InstaladorNoRegistrado),
            Lectura::NoComprobable(motivo) => Lectura::NoComprobable(*motivo),
        }
    }

    /// Señales recolectadas más las que se deducen de la propia observación.
    pub fn senales_completas(&self) -> Senales {
        let mut senales = self.senales.clone();
        senales.fijar(
            IdSenal::Rasgo(Rasgo::InstaladorFueraDePlay),
            self.instalador_fuera_de_play(),
        );
        senales
    }
}

/// Observación del dispositivo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservacionDispositivo {
    /// Nivel de API de Android.
    pub nivel_api: u16,
    /// Fecha del parche de seguridad.
    pub parche_seguridad: Lectura<Fecha>,
    /// Señales recolectadas.
    pub senales: Senales,
}
