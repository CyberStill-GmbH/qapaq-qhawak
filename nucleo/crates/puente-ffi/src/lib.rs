//! Exposición UniFFI. Sin reglas de negocio.

mod almacenes;
mod conversion;
mod deteccion_ffi;
#[cfg(test)]
mod pruebas;
mod respuesta_ffi;
mod traduccion;

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use aplicacion::{
    ejecutar_revision_con, hallazgo_sigue_presente, obtener_detalle, obtener_guia, obtener_resumen,
    reconocer_hallazgo, restaurar_revision, volver_a_revisar_hallazgo, ErrorAplicacion,
    EtapaRevision, MotorDeteccionActual, ObservadorEtapa, Reloj, RepositorioHallazgos,
};
use dominio::Hallazgo;

pub use almacenes::{AlmacenFfi, ArchivoFfi, ErrorArchivoFfi};
pub use conversion::{
    ConsejoFfi, DetalleFfi, GuiaFfi, HallazgoFfi, ObservacionFfi, ResumenFfi, RevisionFfi,
};
pub use deteccion_ffi::RecoleccionFfi;
pub use respuesta_ffi::{
    CanalFfi, CasoFfi, ComprobacionFfi, EventoFfi, QuienFfi, RespuestaFfi, RestoFfi, RetiradaFfi,
};

use deteccion_ffi::{MotorQhawak, Ultima};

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

/// Todo lo que vive en memoria, bajo un solo cerrojo. Cubre la revisión entera, también los almacenes.
#[derive(Default)]
struct Sesion {
    repo: RepoMemoria,
    ultima: Option<Ultima>,
    /// De la recolección más nueva que se revisó.
    orden: u64,
}

static SESION: Mutex<Sesion> = Mutex::new(Sesion {
    repo: RepoMemoria { datos: None },
    ultima: None,
    orden: 0,
});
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

/// Un fallo anterior no inutiliza la app: lo que hay en memoria se reemplaza entero o no se toca.
fn bloquear() -> MutexGuard<'static, Sesion> {
    SESION.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Contiene un pánico antes de que llegue a Kotlin.
fn contener<T>(accion: impl FnOnce() -> Result<T, ErrorPuente>) -> Result<T, ErrorPuente> {
    catch_unwind(AssertUnwindSafe(accion)).unwrap_or_else(|_| {
        ETAPA.store(EtapaRevision::Inactiva.codigo(), Ordering::SeqCst);
        Err(ErrorPuente::Fallo {
            mensaje: "Qhawak falló al revisar. El resultado anterior no cambió.".into(),
        })
    })
}

#[uniffi::export]
pub fn ejecutar_revision_ffi(observacion: ObservacionFfi) -> Result<ResumenFfi, ErrorPuente> {
    let observacion = observacion
        .hacia_dominio()
        .map_err(|mensaje| ErrorPuente::Fallo { mensaje })?;
    let mut sesion = bloquear();
    ETAPA.store(EtapaRevision::Evaluando.codigo(), Ordering::SeqCst);
    let resultado = ejecutar_revision_con(
        observacion,
        &mut sesion.repo,
        &RelojSistema,
        &mut MotorDeteccionActual,
        &ObservadorAtomico,
    );
    if resultado.is_err() {
        ETAPA.store(EtapaRevision::Inactiva.codigo(), Ordering::SeqCst);
    }
    Ok(ResumenFfi::desde(&resultado?.resumen))
}

/// Revisa con el motor nuevo. Una recolección más vieja que la última no cambia nada.
#[uniffi::export]
pub fn ejecutar_deteccion_ffi(
    recoleccion: RecoleccionFfi,
    almacen: Arc<dyn AlmacenFfi>,
) -> Result<ResumenFfi, ErrorPuente> {
    let mut sesion = bloquear();
    if recoleccion.orden < sesion.orden {
        return Ok(ResumenFfi::desde(&obtener_resumen(&sesion.repo)?));
    }
    contener(|| {
        let orden = recoleccion.orden;
        let mut motor = MotorQhawak {
            almacen: &*almacen,
            ultima: None,
        };
        let resultado = ejecutar_revision_con(
            recoleccion,
            &mut sesion.repo,
            &RelojSistema,
            &mut motor,
            &ObservadorAtomico,
        );
        if resultado.is_err() {
            ETAPA.store(EtapaRevision::Inactiva.codigo(), Ordering::SeqCst);
        }
        let resumen = ResumenFfi::desde(&resultado?.resumen);
        sesion.ultima = motor.ultima;
        sesion.orden = orden;
        Ok(resumen)
    })
}

/// Resumen y hallazgos del mismo momento, para guardarlos juntos.
#[uniffi::export]
pub fn revision_actual_ffi() -> Result<RevisionFfi, ErrorPuente> {
    let sesion = bloquear();
    let hallazgos = aplicacion::listar_hallazgos(&sesion.repo)?;
    Ok(RevisionFfi {
        resumen: ResumenFfi::desde(&obtener_resumen(&sesion.repo)?),
        hallazgos: hallazgos.iter().map(HallazgoFfi::desde).collect(),
    })
}

/// Borra la línea base, los casos y lo que hay en memoria. La revisión guardada la borra Kotlin.
///
/// `orden` es de la misma cuenta que las recolecciones: una que empezó antes de borrar ya no se guarda.
#[uniffi::export]
pub fn borrar_datos_ffi(almacen: Arc<dyn AlmacenFfi>, orden: u64) -> Result<(), ErrorPuente> {
    let mut sesion = bloquear();
    sesion.orden = sesion.orden.max(orden);
    sesion.repo = RepoMemoria::default();
    sesion.ultima = None;
    contener(|| {
        let archivos = || almacenes::Archivos(&*almacen);
        deteccion::borrar_datos(
            &mut archivos(),
            &mut archivos(),
            &mut almacenes::SinAnalisis,
        )
        .map_err(|_| ErrorPuente::Fallo {
            mensaje: "No se pudieron borrar todos los datos. Inténtalo otra vez.".into(),
        })
    })
}

/// Abre el caso de una app, o sigue el que hubiera. Sin un canal de ayuda verificado no hay planes.
#[uniffi::export]
pub fn abrir_caso_ffi(
    almacen: Arc<dyn AlmacenFfi>,
    paquete: String,
    canales: Vec<CanalFfi>,
    acepta_guardar: bool,
) -> Result<CasoFfi, ErrorPuente> {
    let sesion = bloquear();
    let ultima = sesion.ultima.as_ref();
    contener(|| respuesta_ffi::abrir(&*almacen, ultima, &paquete, &canales, acepta_guardar))
}

#[uniffi::export]
pub fn avanzar_caso_ffi(
    almacen: Arc<dyn AlmacenFfi>,
    paquete: String,
    evento: EventoFfi,
) -> Result<CasoFfi, ErrorPuente> {
    let sesion = bloquear();
    let ultima = sesion.ultima.as_ref();
    contener(|| respuesta_ffi::avanzar(&*almacen, ultima, &paquete, evento))
}

/// Hay que llamarla después de una revisión: mira cómo está la app ahora.
#[uniffi::export]
pub fn retomar_caso_ffi(
    almacen: Arc<dyn AlmacenFfi>,
    paquete: String,
) -> Result<CasoFfi, ErrorPuente> {
    let sesion = bloquear();
    let ultima = sesion.ultima.as_ref();
    contener(|| respuesta_ffi::retomar(&*almacen, ultima, &paquete))
}

#[uniffi::export]
pub fn borrar_caso_ffi(almacen: Arc<dyn AlmacenFfi>, paquete: String) -> Result<(), ErrorPuente> {
    let _sesion = bloquear();
    contener(|| respuesta_ffi::borrar(&*almacen, &paquete))
}

#[uniffi::export]
pub fn comprobar_retirada_ffi(
    almacen: Arc<dyn AlmacenFfi>,
    paquete: String,
    retirada: RetiradaFfi,
) -> Result<ComprobacionFfi, ErrorPuente> {
    let sesion = bloquear();
    let ultima = sesion.ultima.as_ref();
    contener(|| respuesta_ffi::comprobar(&*almacen, ultima, &paquete, retirada))
}

#[uniffi::export]
pub fn etapa_revision_ffi() -> u8 {
    ETAPA.load(Ordering::SeqCst)
}

#[uniffi::export]
pub fn obtener_resumen_ffi() -> Result<ResumenFfi, ErrorPuente> {
    let sesion = bloquear();
    let resumen = obtener_resumen(&sesion.repo)?;
    Ok(ResumenFfi::desde(&resumen))
}

#[uniffi::export]
pub fn listar_hallazgos_ffi() -> Result<Vec<HallazgoFfi>, ErrorPuente> {
    let sesion = bloquear();
    let hallazgos = aplicacion::listar_hallazgos(&sesion.repo)?;
    Ok(hallazgos.iter().map(HallazgoFfi::desde).collect())
}

#[uniffi::export]
pub fn clasificar_paquete(paquete: String) -> u8 {
    dominio::clasificar(paquete.as_bytes())
}

#[uniffi::export]
pub fn restaurar_revision_ffi(
    instante_epoch_ms: i64,
    hallazgos: Vec<HallazgoFfi>,
) -> Result<(), ErrorPuente> {
    let mut dominio = Vec::new();
    for hallazgo in hallazgos {
        dominio.push(
            hallazgo
                .hacia_dominio()
                .map_err(|mensaje| ErrorPuente::Fallo { mensaje })?,
        );
    }
    let mut sesion = bloquear();
    restaurar_revision(&mut sesion.repo, instante_epoch_ms, &dominio)?;
    Ok(())
}

#[uniffi::export]
pub fn obtener_detalle_ffi(id: String) -> Result<DetalleFfi, ErrorPuente> {
    let sesion = bloquear();
    let (hallazgo, explicacion) = obtener_detalle(&sesion.repo, &id)?;
    Ok(DetalleFfi {
        hallazgo: HallazgoFfi::desde(&hallazgo),
        que_hacer: explicacion.que_hacer,
        por_que_importa: explicacion.por_que_importa,
        evidencia: explicacion.evidencia,
    })
}

#[uniffi::export]
pub fn obtener_guia_ffi(id: String, fabricante: String) -> Result<GuiaFfi, ErrorPuente> {
    let sesion = bloquear();
    let (guia, paquete) = obtener_guia(&sesion.repo, &id, &fabricante)?;
    Ok(GuiaFfi {
        titulo: guia.titulo,
        pasos: guia.pasos,
        fabricante_sin_verificar: guia.fabricante_sin_verificar,
        paquete,
    })
}

#[uniffi::export]
pub fn hallazgo_sigue_presente_ffi(id: String) -> Result<bool, ErrorPuente> {
    let sesion = bloquear();
    Ok(hallazgo_sigue_presente(&sesion.repo, &id)?)
}

#[uniffi::export]
pub fn reconocer_hallazgo_ffi(id: String) -> Result<ResumenFfi, ErrorPuente> {
    let mut sesion = bloquear();
    let resumen = reconocer_hallazgo(&mut sesion.repo, &id)?;
    Ok(ResumenFfi::desde(&resumen))
}

#[uniffi::export]
pub fn volver_a_revisar_ffi(id: String) -> Result<ResumenFfi, ErrorPuente> {
    let mut sesion = bloquear();
    let resumen = volver_a_revisar_hallazgo(&mut sesion.repo, &id)?;
    Ok(ResumenFfi::desde(&resumen))
}
