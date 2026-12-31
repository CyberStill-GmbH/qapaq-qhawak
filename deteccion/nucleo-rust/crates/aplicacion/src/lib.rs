//! Casos de uso del motor, puertos que otros crates implementan y contrato JSON versionado.
#![forbid(unsafe_code)]

mod analisis;
mod cache;
mod casos;
mod comprobacion;
pub mod contrato;
mod paquetes;
mod profunda;
mod puertos;
mod respuesta;
mod soc;

pub use analisis::{
    AnalizadorApk, AppInstalada, Continuar, Control, ErrorAnalisis, ErrorLectura, FuenteApk,
    LimitesAnalisis, SolicitudAnalisis, analizar_app,
};
pub use cache::{
    AlmacenCache, AnalisisGuardado, ArchivosDeApp, CacheAnalisis, EstadoCache, IdentidadApp,
    Versiones,
};
pub use casos::{
    ErrorAceptar, ErrorRevision, InformeApp, InformeRevision, ReferenciaLineaBase, RevisionRapida,
    SolicitudRevision, aceptar_cambios, borrar_datos, revisar, revisar_senales,
};
pub use paquetes::{
    AlmacenPaquetes, ErrorInstalar, ErrorPaquete, EstadoMarca, EstadoPaquete, LectorContenido,
    Marca, PaqueteEnUso, PaqueteFirmado, PaqueteReglas, Procedencia, VerificadorPaquetes, Vigencia,
    abrir_paquete, instalar_paquete,
};
pub use profunda::{
    AppsInstaladas, Avance, FinRevision, MotivoProfunda, PlanProfunda, Recursos, Revision,
    UltimoValido, planificar, profundizar,
};
pub use puertos::{
    AlmacenLineaBase, AppCorrelada, CatalogoIndicadores, Correlador, EntradaCorrelacion,
    ErrorAlmacen, EstadoLineaBase, EvaluadorReglas,
};
pub use respuesta::{
    AjusteDeRiesgo, AlmacenCasos, CanalDeAyuda, Casos, ErrorCaso, EstadoCasos, Guardado,
    MAXIMO_CASOS, PlanesActivos, abrir_caso, actualizar_casos, ajustes_de_riesgo, avanzar_caso,
    avanzar_grupo, borrar_caso, caso_sin_guardar, clasificar, guardar_evidencia, plan_de_grupo,
    retomar_caso,
};
pub use soc::{FilaSoc, OpcionesSoc, VistaPrevia};

/// Máximo de apps por revisión y de registros en la línea base.
pub const MAXIMO_APPS: usize = 2000;
