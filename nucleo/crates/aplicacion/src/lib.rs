//! Casos de uso y puertos. El dominio no conoce Android.

mod motor;

pub use motor::{MotorDeteccion, MotorDeteccionActual};

use dominio::{construir_resumen, ErrorDominio, Hallazgo, ObservacionDispositivo, ResumenRevision};

pub trait RepositorioHallazgos {
    fn guardar(
        &mut self,
        instante_epoch_ms: i64,
        hallazgos: &[Hallazgo],
    ) -> Result<(), ErrorAplicacion>;
    fn ultimos(&self) -> Result<Option<(i64, Vec<Hallazgo>)>, ErrorAplicacion>;
}

pub trait Reloj {
    fn ahora_epoch_ms(&self) -> i64;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ErrorAplicacion {
    Dominio(ErrorDominio),
    Almacenamiento,
    SinRevision,
}

impl ErrorAplicacion {
    pub fn mensaje(&self) -> String {
        match self {
            Self::Dominio(error) => error.clone().mensaje().to_string(),
            Self::Almacenamiento => "No se pudo guardar la revisión en este teléfono.".into(),
            Self::SinRevision => "Aún no hay una revisión guardada.".into(),
        }
    }
}

impl From<ErrorDominio> for ErrorAplicacion {
    fn from(value: ErrorDominio) -> Self {
        Self::Dominio(value)
    }
}

pub struct ResultadoRevision {
    pub hallazgos: Vec<Hallazgo>,
    pub resumen: ResumenRevision,
}

pub fn ejecutar_revision<R: RepositorioHallazgos, C: Reloj>(
    observacion: ObservacionDispositivo,
    repo: &mut R,
    reloj: &C,
) -> Result<ResultadoRevision, ErrorAplicacion> {
    ejecutar_revision_con(observacion, repo, reloj, &MotorDeteccionActual)
}

pub fn ejecutar_revision_con<R: RepositorioHallazgos, C: Reloj, M: MotorDeteccion>(
    observacion: ObservacionDispositivo,
    repo: &mut R,
    reloj: &C,
    motor: &M,
) -> Result<ResultadoRevision, ErrorAplicacion> {
    if observacion.instante_epoch_ms <= 0 {
        return Err(ErrorAplicacion::Dominio(ErrorDominio::RelojInvalido));
    }
    let _ = reloj.ahora_epoch_ms();
    let hallazgos = motor.evaluar(&observacion)?;
    repo.guardar(observacion.instante_epoch_ms, &hallazgos)?;
    let resumen = construir_resumen(observacion.instante_epoch_ms, &hallazgos, false);
    Ok(ResultadoRevision { hallazgos, resumen })
}

pub fn obtener_resumen<R: RepositorioHallazgos>(
    repo: &R,
) -> Result<ResumenRevision, ErrorAplicacion> {
    let Some((instante, hallazgos)) = repo.ultimos()? else {
        return Err(ErrorAplicacion::SinRevision);
    };
    Ok(construir_resumen(instante, &hallazgos, false))
}

pub fn listar_hallazgos<R: RepositorioHallazgos>(
    repo: &R,
) -> Result<Vec<Hallazgo>, ErrorAplicacion> {
    let Some((_, hallazgos)) = repo.ultimos()? else {
        return Err(ErrorAplicacion::SinRevision);
    };
    Ok(hallazgos)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dominio::{AppObservada, LecturaAjuste};

    struct RepoMemoria {
        datos: Option<(i64, Vec<Hallazgo>)>,
    }

    impl RepositorioHallazgos for RepoMemoria {
        fn guardar(
            &mut self,
            instante_epoch_ms: i64,
            hallazgos: &[Hallazgo],
        ) -> Result<(), ErrorAplicacion> {
            self.datos = Some((instante_epoch_ms, hallazgos.to_vec()));
            Ok(())
        }
        fn ultimos(&self) -> Result<Option<(i64, Vec<Hallazgo>)>, ErrorAplicacion> {
            Ok(self.datos.clone())
        }
    }

    struct RelojFijo;
    impl Reloj for RelojFijo {
        fn ahora_epoch_ms(&self) -> i64 {
            42
        }
    }

    fn observacion() -> ObservacionDispositivo {
        ObservacionDispositivo {
            instante_epoch_ms: 10,
            paquete_propio: "pe.qapaq.qhawak.personal".into(),
            certificado_propio_sha256: "aa".repeat(32),
            apps: vec![AppObservada {
                paquete: "com.android.vending".into(),
                etiqueta: "Play".into(),
                sistema: true,
                instalador: None,
                certificado_sha256: None,
            }],
            accesibilidad: vec![],
            administradores: vec![],
            depuracion_usb: LecturaAjuste::Desactivada,
            depuracion_inalambrica: LecturaAjuste::Desactivada,
            api: 35,
        }
    }

    #[test]
    fn ejecutar_y_obtener_resumen_leen_el_mismo_repositorio() {
        let mut repo = RepoMemoria { datos: None };
        let resultado = ejecutar_revision(observacion(), &mut repo, &RelojFijo).expect("revision");
        let resumen = obtener_resumen(&repo).expect("resumen");
        assert_eq!(resultado.resumen, resumen);
        assert_eq!(resumen.reconocidos, 0);
    }

    #[test]
    fn motor_actual_conserva_las_comprobaciones_vigentes() {
        let mut observacion = observacion();
        observacion.depuracion_usb = dominio::LecturaAjuste::Activada;
        let actuales = MotorDeteccionActual.evaluar(&observacion).expect("motor");
        let dominio = dominio::evaluar(&observacion).expect("dominio");
        assert_eq!(actuales, dominio);
        assert!(actuales.iter().any(|h| h.id == "depuracion-usb"));
        assert!(actuales.iter().all(|h| !h.abre_alerta_espia));
    }
}
