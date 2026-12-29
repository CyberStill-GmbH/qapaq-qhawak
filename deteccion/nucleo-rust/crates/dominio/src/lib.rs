//! Dominio del motor de detección. No depende de ningún otro crate, formato ni plataforma.
//!
//! La invariante central es que un dato no comprobable nunca equivale a un dato seguro: se propaga como
//! [`Lectura::NoComprobable`] hasta el resultado y nunca reduce la gravedad.
#![forbid(unsafe_code)]

mod analisis;
mod cadena;
mod catalogo;
mod coincidencia;
mod comprobacion;
mod desfase;
mod detalle;
mod estado;
mod ficha;
mod grafo;
mod grupo;
mod hallazgo;
mod identidad;
mod indicio;
mod lectura;
mod linea_base;
mod observacion;
mod perfil;
mod propia;
mod respuesta;
mod senal;
mod tiempo;

pub use analisis::{
    AnalisisApk, Anomalia, Aparicion, CausaOpaca, Cobertura, DiferenciaManifiesto, Incrustado,
    InformadoPorAndroid, LecturaAnalisis, MotivoParcial, Particularidad, Pieza, Referencia,
    TipoIncrustado,
};
pub use cadena::{
    Acompanante, Cadena, CadenaReconocida, ContextoDeCadena, EstadoCadena, EstadoEtapa, Etapa,
    EtapaCadena, Grupo, Hecho, Historias, IdCadena, Miembro, Nota, Pista, Portadora,
};
pub use coincidencia::{Apariencia, Coincidencias, Origen};
pub use comprobacion::{
    AvisoComprobacion, Comprobacion, Falta, ObservacionRetirada, Resto, ResultadoRetirada,
    TipoResto,
};
pub use desfase::Desfase;
pub use detalle::{
    CapacidadServicio, CategoriaNfc, ConfiguracionServicio, DetalleAccesibilidad, DetalleAccesos,
    DetalleNfc, EventoServicio, Objetivo, ServicioAccesibilidad,
};
pub use estado::{AVISO_AL_CAMBIAR, DatoDelTelefono, PUEDE_SER_DEL_TRABAJO, estado_del_telefono};
pub use ficha::{
    AccesoRetirable, AccionSistema, ComoSeComprueba, FichaPaso, PasoConcreto, SiFalla,
};
pub use grafo::{
    ClaseInstalador, Correlacion, EstadoInstalador, FuenteRelacion, Hueco, MotivoPropuesta, Nodo,
    Propuesta, Relacion, TipoRelacion,
};
pub use grupo::{InstaladorDelGrupo, InstaladorVisto, PasoDeApp, PlanDeGrupo, SobreElInstalador};
pub use hallazgo::{
    Clasificacion, Confianza, DeteccionSinActivar, Gravedad, Guia, Hallazgo, IdRegla, PasoGuia,
    ReferenciaRegla, ReglaExcluida, ReglaSinComprobar, ResultadoReglas, SenalSinComprobar,
    Veredicto,
};
pub use identidad::{DatoInvalido, Fecha, Huella, HuellaSha1, HuellaSha256, Paquete};
pub use indicio::{
    Evidencias, FuenteIndicio, Fuerza, Hipotesis, Indicio, Peso, Raiz, Respaldo, peso,
};
pub use lectura::{Lectura, Motivo, Valor};
pub use linea_base::{
    AccesoVisto, CambiosApp, Cronologia, IniciadorVisto, Iniciadores, LineaBase, Momento,
    OrigenVisto, PermisoGuardado, Permisos, RegistroApp, SinAvisos,
};
pub use observacion::{
    INSTALADOR_PLAY, Icono, InstalacionApp, ObservacionApp, ObservacionDispositivo, Visible,
};
pub use perfil::{Alcance, CapacidadReal, EstadoReal, NivelReal, Perfil, PerfilNfc};
pub use propia::{AvisoPropio, ObservacionPropia};
pub use respuesta::{
    AccesoPorQuitar, AccesosVistos, AvisoPlan, Caducidad, Camino, Caso, Cierre, Evento,
    EventoFueraDeLugar, Evidencia, MotivoBloqueo, Observado, Paso, Plan, PreguntaPlan, Progreso,
    Quien, Ruta, UltimoRecurso,
};
pub use senal::{Ambito, Capacidad, IdSenal, Identidad, Nivel, Rasgo, SenalDispositivo, Senales};
pub use tiempo::{Instante, Intervalo, Orden};
