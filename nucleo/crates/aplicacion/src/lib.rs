//! Casos de uso y puertos. El dominio no conoce Android.

mod motor;

pub use motor::{MotorDeteccion, MotorDeteccionActual};

use dominio::{
    construir_resumen, ErrorDominio, EstadoHallazgo, Gravedad, Hallazgo, ObservacionDispositivo,
    ResumenRevision,
};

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
    /// Es grave, o no se pudo comprobar. Marcarlo lo ocultaría.
    NoReconocible,
    /// El motor falló. El mensaje no lleva datos del teléfono.
    Motor(&'static str),
}

impl ErrorAplicacion {
    pub fn mensaje(&self) -> String {
        match self {
            Self::Dominio(error) => error.clone().mensaje().to_string(),
            Self::Almacenamiento => "No se pudo guardar la revisión en este teléfono.".into(),
            Self::SinRevision => "Aún no hay una revisión guardada.".into(),
            Self::NoReconocible => {
                "Este aviso no se puede marcar como reconocido. Sigue sus pasos.".into()
            }
            Self::Motor(mensaje) => (*mensaje).into(),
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

/// Etapas reales de `EjecutarRevision`. El núcleo no informa total ni avance numérico.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EtapaRevision {
    Inactiva,
    Evaluando,
    Guardando,
    Terminada,
}

impl EtapaRevision {
    pub fn codigo(self) -> u8 {
        match self {
            Self::Inactiva => 0,
            Self::Evaluando => 1,
            Self::Guardando => 2,
            Self::Terminada => 3,
        }
    }
}

pub trait ObservadorEtapa {
    fn etapa(&self, etapa: EtapaRevision);
}

pub struct SinObservador;

impl ObservadorEtapa for SinObservador {
    fn etapa(&self, _etapa: EtapaRevision) {}
}

pub fn ejecutar_revision<R: RepositorioHallazgos, C: Reloj>(
    observacion: ObservacionDispositivo,
    repo: &mut R,
    reloj: &C,
) -> Result<ResultadoRevision, ErrorAplicacion> {
    ejecutar_revision_con(
        observacion,
        repo,
        reloj,
        &mut MotorDeteccionActual,
        &SinObservador,
    )
}

/// Va delante del detalle de un hallazgo que esta vez no se pudo comprobar.
pub const SIN_VOLVER_A_COMPROBAR: &str = "No se pudo volver a comprobar en la última revisión.\n";

fn sin_marca(detalle: &str) -> &str {
    detalle
        .strip_prefix(SIN_VOLVER_A_COMPROBAR)
        .unwrap_or(detalle)
}

pub fn ejecutar_revision_con<R, C, M, O>(
    observacion: M::Observacion,
    repo: &mut R,
    reloj: &C,
    motor: &mut M,
    observador: &O,
) -> Result<ResultadoRevision, ErrorAplicacion>
where
    R: RepositorioHallazgos,
    C: Reloj,
    M: MotorDeteccion,
    O: ObservadorEtapa,
{
    let instante = M::instante_epoch_ms(&observacion);
    if instante <= 0 {
        return Err(ErrorAplicacion::Dominio(ErrorDominio::RelojInvalido));
    }
    let _ = reloj.ahora_epoch_ms();
    observador.etapa(EtapaRevision::Evaluando);
    let previos = repo.ultimos()?.map(|(_, h)| h).unwrap_or_default();
    let mut hallazgos = motor.evaluar(&observacion, &previos)?;
    for hallazgo in &mut hallazgos {
        if es_reconocible(hallazgo)
            && previos.iter().any(|previo| {
                previo.id == hallazgo.id
                    && previo.estado == EstadoHallazgo::Reconocido
                    && sin_marca(&previo.detalle) == sin_marca(&hallazgo.detalle)
            })
        {
            hallazgo.estado = EstadoHallazgo::Reconocido;
        }
    }
    observador.etapa(EtapaRevision::Guardando);
    repo.guardar(instante, &hallazgos)?;
    let resumen = construir_resumen(instante, &hallazgos, false);
    observador.etapa(EtapaRevision::Terminada);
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

pub fn restaurar_revision<R: RepositorioHallazgos>(
    repo: &mut R,
    instante_epoch_ms: i64,
    hallazgos: &[Hallazgo],
) -> Result<(), ErrorAplicacion> {
    // Lo que ya está en memoria es igual o más nuevo: puede tener algo reconocido que aún no se guardó.
    if repo
        .ultimos()?
        .is_some_and(|(actual, _)| actual >= instante_epoch_ms)
    {
        return Ok(());
    }
    repo.guardar(instante_epoch_ms, hallazgos)
}

pub fn obtener_detalle<R: RepositorioHallazgos>(
    repo: &R,
    id: &str,
) -> Result<(Hallazgo, dominio::ExplicacionHallazgo), ErrorAplicacion> {
    let hallazgo = buscar(repo, id)?;
    let explicacion = dominio::explicar(&hallazgo);
    Ok((hallazgo, explicacion))
}

pub fn obtener_guia<R: RepositorioHallazgos>(
    repo: &R,
    id: &str,
    fabricante: &str,
) -> Result<(dominio::GuiaHallazgo, Option<String>), ErrorAplicacion> {
    let hallazgo = buscar(repo, id)?;
    Ok((
        dominio::guia(&hallazgo, fabricante),
        hallazgo
            .paquete
            .clone()
            .filter(|_| hallazgo.consejo.as_ref().is_none_or(|c| c.abre_ficha)),
    ))
}

/// Tras una revisión nueva, indica si el hallazgo sigue pidiendo atención.
pub fn hallazgo_sigue_presente<R: RepositorioHallazgos>(
    repo: &R,
    id: &str,
) -> Result<bool, ErrorAplicacion> {
    let Some((_, hallazgos)) = repo.ultimos()? else {
        return Err(ErrorAplicacion::SinRevision);
    };
    let pendiente = |h: &Hallazgo| {
        matches!(
            h.estado,
            EstadoHallazgo::PorRevisar | EstadoHallazgo::NoComprobable
        )
    };
    // Una regla más grave puede ocupar el lugar de otra: la app no quedó resuelta.
    let app = id
        .split_once(':')
        .map(|(_, app)| app)
        .filter(|app| !app.is_empty());
    Ok(hallazgos.iter().any(|h| {
        let mismo = h.id == id;
        let informativo = h.consejo.is_some() && h.estado == EstadoHallazgo::Informativo;
        let de_su_app = h.consejo.is_some() && app.is_some() && h.paquete.as_deref() == app;
        (mismo && (pendiente(h) || informativo)) || (de_su_app && pendiente(h))
    }))
}

/// Solo los hallazgos con consejo propio pueden prohibirlo.
fn es_reconocible(hallazgo: &Hallazgo) -> bool {
    hallazgo.consejo.as_ref().is_none_or(|c| c.reconocible)
}

pub fn reconocer_hallazgo<R: RepositorioHallazgos>(
    repo: &mut R,
    id: &str,
) -> Result<ResumenRevision, ErrorAplicacion> {
    if !es_reconocible(&buscar(repo, id)?) {
        return Err(ErrorAplicacion::NoReconocible);
    }
    cambiar_estado(repo, id, EstadoHallazgo::Reconocido)
}

pub fn volver_a_revisar_hallazgo<R: RepositorioHallazgos>(
    repo: &mut R,
    id: &str,
) -> Result<ResumenRevision, ErrorAplicacion> {
    let hallazgo = buscar(repo, id)?;
    let era_informativo = hallazgo.consejo.is_some() && hallazgo.gravedad == Gravedad::Informativa;
    let estado = if era_informativo {
        EstadoHallazgo::Informativo
    } else {
        EstadoHallazgo::PorRevisar
    };
    cambiar_estado(repo, id, estado)
}

fn buscar<R: RepositorioHallazgos>(repo: &R, id: &str) -> Result<Hallazgo, ErrorAplicacion> {
    listar_hallazgos(repo)?
        .into_iter()
        .find(|hallazgo| hallazgo.id == id)
        .ok_or(ErrorAplicacion::SinRevision)
}

fn cambiar_estado<R: RepositorioHallazgos>(
    repo: &mut R,
    id: &str,
    estado: EstadoHallazgo,
) -> Result<ResumenRevision, ErrorAplicacion> {
    let Some((instante, mut hallazgos)) = repo.ultimos()? else {
        return Err(ErrorAplicacion::SinRevision);
    };
    let Some(hallazgo) = hallazgos.iter_mut().find(|hallazgo| hallazgo.id == id) else {
        return Err(ErrorAplicacion::SinRevision);
    };
    hallazgo.estado = estado;
    repo.guardar(instante, &hallazgos)?;
    Ok(construir_resumen(instante, &hallazgos, false))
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
    fn reconocer_saca_el_hallazgo_de_por_revisar() {
        let mut repo = RepoMemoria { datos: None };
        let mut observacion = observacion();
        observacion.depuracion_usb = dominio::LecturaAjuste::Activada;
        ejecutar_revision(observacion, &mut repo, &RelojFijo).expect("revision");
        let resumen = reconocer_hallazgo(&mut repo, "depuracion-usb").expect("reconocer");
        assert_eq!(resumen.reconocidos, 1);
        assert!(!hallazgo_sigue_presente(&repo, "depuracion-usb").expect("sigue"));
        let resumen = volver_a_revisar_hallazgo(&mut repo, "depuracion-usb").expect("volver");
        assert_eq!(resumen.reconocidos, 0);
        assert!(hallazgo_sigue_presente(&repo, "depuracion-usb").expect("sigue"));
    }

    #[test]
    fn motor_actual_conserva_las_comprobaciones_vigentes() {
        let mut observacion = observacion();
        observacion.depuracion_usb = dominio::LecturaAjuste::Activada;
        let actuales = MotorDeteccionActual
            .evaluar(&observacion, &[])
            .expect("motor");
        let dominio = dominio::evaluar(&observacion).expect("dominio");
        assert_eq!(actuales, dominio);
        assert!(actuales.iter().any(|h| h.id == "depuracion-usb"));
        assert!(actuales.iter().all(|h| !h.abre_alerta_espia));
    }

    #[test]
    fn ejecutar_revision_informa_evaluar_guardar_y_terminar() {
        struct Registro(std::cell::RefCell<Vec<EtapaRevision>>);
        impl ObservadorEtapa for Registro {
            fn etapa(&self, etapa: EtapaRevision) {
                self.0.borrow_mut().push(etapa);
            }
        }
        let mut repo = RepoMemoria { datos: None };
        let registro = Registro(std::cell::RefCell::new(Vec::new()));
        ejecutar_revision_con(
            observacion(),
            &mut repo,
            &RelojFijo,
            &mut MotorDeteccionActual,
            &registro,
        )
        .expect("revision");
        assert_eq!(
            registro.0.into_inner(),
            vec![
                EtapaRevision::Evaluando,
                EtapaRevision::Guardando,
                EtapaRevision::Terminada
            ]
        );
    }
}
