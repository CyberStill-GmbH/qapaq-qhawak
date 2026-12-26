use dominio::{evaluar, Hallazgo, ObservacionDispositivo};

use crate::ErrorAplicacion;

/// Puerto para el motor de detección. La fase 2 no añade reglas nuevas:
/// la implementación vigente delega en las comprobaciones actuales.
pub trait MotorDeteccion {
    fn evaluar(
        &self,
        observacion: &ObservacionDispositivo,
    ) -> Result<Vec<Hallazgo>, ErrorAplicacion>;
}

/// Motor actual: catálogo y comprobaciones ya existentes en el dominio.
pub struct MotorDeteccionActual;

impl MotorDeteccion for MotorDeteccionActual {
    fn evaluar(
        &self,
        observacion: &ObservacionDispositivo,
    ) -> Result<Vec<Hallazgo>, ErrorAplicacion> {
        Ok(evaluar(observacion)?)
    }
}
