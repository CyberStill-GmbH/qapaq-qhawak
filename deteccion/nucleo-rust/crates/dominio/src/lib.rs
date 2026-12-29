//! Dominio del motor de detección. No depende de ningún otro crate, formato ni plataforma.
//!
//! La invariante central es que un dato no comprobable nunca equivale a un dato seguro: se propaga como
//! [`Lectura::NoComprobable`] hasta el resultado y nunca reduce la gravedad.
#![forbid(unsafe_code)]

mod analisis;
mod cadena;
mod catalogo;
mod coincidencia;
mod desfase;
mod detalle;
mod grafo;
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
    Acompanante, Cadena, CadenaReconocida, EstadoCadena, EstadoEtapa, Etapa, EtapaCadena, Grupo,
    Hecho, Historias, IdCadena, Miembro, Nota, Pista, Portadora,
};
pub use coincidencia::{Coincidencias, Origen};
pub use desfase::Desfase;
pub use detalle::{
    CapacidadServicio, CategoriaNfc, ConfiguracionServicio, DetalleAccesibilidad, DetalleAccesos,
    DetalleNfc, EventoServicio, Objetivo, ServicioAccesibilidad,
};
pub use grafo::{
    ClaseInstalador, Correlacion, EstadoInstalador, FuenteRelacion, Hueco, MotivoPropuesta, Nodo,
    Propuesta, Relacion, TipoRelacion,
};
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
pub use observacion::{INSTALADOR_PLAY, InstalacionApp, ObservacionApp, ObservacionDispositivo};
pub use perfil::{Alcance, CapacidadReal, EstadoReal, NivelReal, Perfil, PerfilNfc};
pub use propia::{AvisoPropio, ObservacionPropia};
pub use respuesta::{
    Caducidad, Camino, Caso, Cierre, Evento, EventoFueraDeLugar, Evidencia, Observado, Paso,
    Progreso, Ruta,
};
pub use senal::{Ambito, Capacidad, IdSenal, Identidad, Nivel, Rasgo, SenalDispositivo, Senales};
pub use tiempo::{Instante, Intervalo, Orden};
