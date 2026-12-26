//! Exposición UniFFI. Sin reglas de negocio.

mod conversion;

use std::sync::Mutex;

use std::sync::atomic::{AtomicU8, Ordering};

use aplicacion::{
    ejecutar_revision_con, obtener_resumen, ErrorAplicacion, EtapaRevision, MotorDeteccionActual,
    ObservadorEtapa, Reloj, RepositorioHallazgos,
};
use dominio::Hallazgo;

pub use conversion::{HallazgoFfi, ObservacionFfi, ResumenFfi};

uniffi::setup_scaffolding!();

#[derive(Default)]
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

struct RelojSistema;

impl Reloj for RelojSistema {
    fn ahora_epoch_ms(&self) -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0)
    }
}

static REPO: Mutex<RepoMemoria> = Mutex::new(RepoMemoria { datos: None });
static ETAPA: AtomicU8 = AtomicU8::new(0);

struct ObservadorAtomico;

impl ObservadorEtapa for ObservadorAtomico {
    fn etapa(&self, etapa: EtapaRevision) {
        ETAPA.store(etapa.codigo(), Ordering::SeqCst);
    }
}

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum ErrorPuente {
    #[error("{mensaje}")]
    Fallo { mensaje: String },
}

impl From<ErrorAplicacion> for ErrorPuente {
    fn from(value: ErrorAplicacion) -> Self {
        Self::Fallo {
            mensaje: value.mensaje(),
        }
    }
}

fn bloquear_repo() -> Result<std::sync::MutexGuard<'static, RepoMemoria>, ErrorPuente> {
    REPO.lock().map_err(|_| ErrorPuente::Fallo {
        mensaje: "El núcleo no pudo bloquear el estado de la revisión.".into(),
    })
}

#[uniffi::export]
pub fn ejecutar_revision_ffi(observacion: ObservacionFfi) -> Result<ResumenFfi, ErrorPuente> {
    let observacion = observacion
        .hacia_dominio()
        .map_err(|mensaje| ErrorPuente::Fallo { mensaje })?;
    let mut repo = bloquear_repo()?;
    ETAPA.store(EtapaRevision::Evaluando.codigo(), Ordering::SeqCst);
    let resultado = ejecutar_revision_con(
        observacion,
        &mut *repo,
        &RelojSistema,
        &MotorDeteccionActual,
        &ObservadorAtomico,
    );
    if resultado.is_err() {
        ETAPA.store(EtapaRevision::Inactiva.codigo(), Ordering::SeqCst);
    }
    Ok(ResumenFfi::desde(&resultado?.resumen))
}

#[uniffi::export]
pub fn etapa_revision_ffi() -> u8 {
    ETAPA.load(Ordering::SeqCst)
}

#[uniffi::export]
pub fn obtener_resumen_ffi() -> Result<ResumenFfi, ErrorPuente> {
    let repo = bloquear_repo()?;
    let resumen = obtener_resumen(&*repo)?;
    Ok(ResumenFfi::desde(&resumen))
}

#[uniffi::export]
pub fn listar_hallazgos_ffi() -> Result<Vec<HallazgoFfi>, ErrorPuente> {
    let repo = bloquear_repo()?;
    let hallazgos = aplicacion::listar_hallazgos(&*repo)?;
    Ok(hallazgos.iter().map(HallazgoFfi::desde).collect())
}

#[uniffi::export]
pub fn clasificar_paquete(paquete: String) -> u8 {
    dominio::clasificar(paquete.as_bytes())
}
