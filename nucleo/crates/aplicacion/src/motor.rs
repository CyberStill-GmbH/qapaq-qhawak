use dominio::{evaluar, Hallazgo, ObservacionDispositivo};

use crate::ErrorAplicacion;

/// Puerto para el motor de detección. Cada motor declara lo que necesita observar.
pub trait MotorDeteccion {
    type Observacion;

    fn instante_epoch_ms(observacion: &Self::Observacion) -> i64;

    /// `previos` son los de la revisión anterior: lo que ya no se puede comprobar no desaparece por eso.
    fn evaluar(
        &mut self,
        observacion: &Self::Observacion,
        previos: &[Hallazgo],
    ) -> Result<Vec<Hallazgo>, ErrorAplicacion>;
}

/// Motor actual: catálogo y comprobaciones ya existentes en el dominio.
pub struct MotorDeteccionActual;

impl MotorDeteccion for MotorDeteccionActual {
    type Observacion = ObservacionDispositivo;

    fn instante_epoch_ms(observacion: &ObservacionDispositivo) -> i64 {
        observacion.instante_epoch_ms
    }

    fn evaluar(
        &mut self,
        observacion: &ObservacionDispositivo,
        _previos: &[Hallazgo],
    ) -> Result<Vec<Hallazgo>, ErrorAplicacion> {
        Ok(evaluar(observacion)?)
    }
}
