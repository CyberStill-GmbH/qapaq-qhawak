//! Casos de respuesta en la frontera. Ninguna pantalla los usa todavía.

use deteccion::{
    abrir_caso, avanzar_caso, borrar_caso, retomar_caso, CanalDeAyuda, ErrorCaso, EstadoCasos,
    Guardado, PlanesActivos,
};
use deteccion_dominio::{
    AccesosVistos, Caso, Evento, Fecha, Instante, Lectura, Motivo, MotivoBloqueo,
    ObservacionRetirada, Paquete, Paso, Quien, Valor,
};

use crate::almacenes::{AlmacenFfi, Archivos};
use crate::deteccion_ffi::{reglas_incluidas, Ultima};
use crate::ErrorPuente;

/// Dónde pedir ayuda, comprobado por Seguridad.
#[derive(Clone, Debug, uniffi::Record)]
pub struct CanalFfi {
    pub nombre: String,
    pub telefono: String,
    /// AAAA-MM-DD.
    pub verificado: String,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct CasoFfi {
    pub paquete: String,
    /// Nombre estable del paso pendiente.
    pub paso: String,
    pub texto: String,
    pub tambien: Vec<String>,
    /// Van antes que el paso.
    pub avisos: Vec<String>,
    pub preguntar_si_teme: bool,
    pub preguntar_si_hay_alguien: bool,
    pub puede_conservarla: bool,
    pub bloqueo: Option<String>,
    pub cierre: Option<String>,
}

#[derive(Clone, Copy, Debug, uniffi::Enum)]
pub enum QuienFfi {
    Nadie,
    AlguienConocido,
    MiTrabajo,
    Desconocido,
    NoEstaSegura,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum RespuestaFfi {
    Si,
    No,
    NoSeSabe,
}

/// Lo que dice la persona. Lo que se observa lo pone Qhawak, no llega por aquí.
#[derive(Clone, Copy, Debug, uniffi::Enum)]
pub enum EventoFfi {
    LaReconoce,
    LaPidio {
        quien: QuienFfi,
    },
    NoLaReconoce,
    AyudaRecibida,
    ConexionCortada,
    BancoAvisado,
    OtroTelefonoListo,
    SinOtroTelefono,
    Teme {
        si: bool,
    },
    HayAlguien {
        si: bool,
    },
    AceptaGuardar,
    EvidenciaEntregada,
    EvidenciaOmitida,
    /// Dice haber quitado los accesos. Solo cuenta para los que Android no deja comprobar.
    AccesosQuitados,
    DialogoCerrado,
    DiceQueNoEsta,
    NoSePuede,
    CuentasRevisadas,
    Conservar,
    NecesitaAyuda,
    SeguridadSeEncarga,
}

/// Lo que Android dice de la app retirada, aparte de la lista de apps.
#[derive(Clone, Copy, Debug, uniffi::Record)]
pub struct RetiradaFfi {
    pub archivada: RespuestaFfi,
    pub con_accesos: RespuestaFfi,
    pub con_dueno: RespuestaFfi,
    pub otro_perfil: RespuestaFfi,
    /// Cuándo se cerró el diálogo de Android.
    pub dialogo_epoch_ms: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct RestoFfi {
    pub paquete: String,
    pub que_hacer: String,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct ComprobacionFfi {
    /// Nombre estable del resultado.
    pub resultado: String,
    pub texto: String,
    pub restos: Vec<RestoFfi>,
    pub faltan: Vec<String>,
    pub avisos: Vec<String>,
}

pub(crate) const SIN_CANAL: &str = "Falta un canal de ayuda verificado. Sigue los pasos del aviso.";
const SIN_REVISION: &str = "Primero haz una revisión.";

fn fallo(mensaje: impl Into<String>) -> ErrorPuente {
    ErrorPuente::Fallo {
        mensaje: mensaje.into(),
    }
}

impl From<ErrorCaso> for ErrorPuente {
    fn from(error: ErrorCaso) -> Self {
        fallo(error.to_string())
    }
}

fn paquete(texto: &str) -> Result<Paquete, ErrorPuente> {
    Paquete::nuevo(texto).map_err(|_| fallo("El nombre del paquete no es válido."))
}

fn planes(canales: &[CanalFfi]) -> Result<PlanesActivos, ErrorPuente> {
    let validos: Option<Vec<_>> = canales
        .iter()
        .map(|c| {
            let dia = Fecha::desde_texto(&c.verificado).ok()?;
            CanalDeAyuda::nuevo(&c.nombre, &c.telefono, dia)
        })
        .collect();
    validos
        .and_then(PlanesActivos::con_canales)
        .ok_or_else(|| fallo(SIN_CANAL))
}

fn valor(r: RespuestaFfi) -> Valor {
    match r {
        RespuestaFfi::Si => Lectura::Presente(()),
        RespuestaFfi::No => Lectura::Ausente,
        RespuestaFfi::NoSeSabe => Lectura::NoComprobable(Motivo::ErrorLectura),
    }
}

fn caso_ffi(caso: &Caso) -> CasoFfi {
    let plan = caso.plan();
    CasoFfi {
        paquete: caso.paquete.texto().to_owned(),
        paso: plan.paso.nombre().to_owned(),
        texto: plan.paso.descripcion().to_owned(),
        tambien: (plan.tambien.iter())
            .map(|p| p.descripcion().to_owned())
            .collect(),
        avisos: (plan.avisos.iter())
            .map(|a| a.descripcion().to_owned())
            .collect(),
        preguntar_si_teme: plan.preguntar_si_teme,
        preguntar_si_hay_alguien: plan.preguntar_si_hay_alguien,
        puede_conservarla: plan.puede_conservarla,
        bloqueo: plan.bloqueo.map(|b| b.descripcion().to_owned()),
        cierre: (caso.progreso().cierre).map(|c| c.descripcion().to_owned()),
    }
}

impl Ultima {
    /// Según la última revisión. Fuera de una lista incompleta no significa desinstalada.
    fn presencia(&self, paquete: &Paquete) -> Valor {
        let listada = self.inventario.as_ref().map(|i| i.contains(paquete));
        match (self.accesos.contains_key(paquete), listada) {
            (true, _) | (_, Some(true)) => Lectura::Presente(()),
            (false, Some(false)) => Lectura::Ausente,
            (false, None) => Lectura::NoComprobable(Motivo::RestringidoPorSistema),
        }
    }

    fn accesos_de(&self, paquete: &Paquete) -> AccesosVistos {
        const NO_SE: Valor = Lectura::NoComprobable(Motivo::NoInformada);
        self.accesos.get(paquete).copied().unwrap_or(AccesosVistos {
            accesibilidad: NO_SE,
            administrador: NO_SE,
            notificaciones: NO_SE,
            superposicion: NO_SE,
        })
    }

    fn evento(&self, paquete: &Paquete, evento: EventoFfi) -> Evento {
        match evento {
            EventoFfi::LaReconoce => Evento::LaReconoce,
            EventoFfi::LaPidio { quien } => Evento::LaPidio(match quien {
                QuienFfi::Nadie => Quien::Nadie,
                QuienFfi::AlguienConocido => Quien::AlguienConocido,
                QuienFfi::MiTrabajo => Quien::MiTrabajo,
                QuienFfi::Desconocido => Quien::Desconocido,
                QuienFfi::NoEstaSegura => Quien::NoEstaSegura,
            }),
            EventoFfi::NoLaReconoce => Evento::NoLaReconoce,
            EventoFfi::AyudaRecibida => Evento::AyudaRecibida,
            EventoFfi::ConexionCortada => Evento::ConexionCortada,
            EventoFfi::BancoAvisado => Evento::BancoAvisado,
            EventoFfi::OtroTelefonoListo => Evento::OtroTelefonoListo,
            EventoFfi::SinOtroTelefono => Evento::SinOtroTelefono,
            EventoFfi::Teme { si } => Evento::Teme(si),
            EventoFfi::HayAlguien { si } => Evento::HayAlguien(si),
            EventoFfi::AceptaGuardar => Evento::AceptaGuardar,
            EventoFfi::EvidenciaEntregada => Evento::EvidenciaEntregada,
            EventoFfi::EvidenciaOmitida => Evento::EvidenciaOmitida,
            EventoFfi::AccesosQuitados => Evento::AccesosObservados {
                vistos: self.accesos_de(paquete),
                segun_la_persona: true,
            },
            EventoFfi::DialogoCerrado => Evento::DialogoCerrado,
            EventoFfi::DiceQueNoEsta => Evento::DiceQueNoEsta,
            EventoFfi::NoSePuede => Evento::NoSePuede(MotivoBloqueo::Intentos),
            EventoFfi::CuentasRevisadas => Evento::CuentasRevisadas,
            EventoFfi::Conservar => Evento::Conservar,
            EventoFfi::NecesitaAyuda => Evento::NecesitaAyuda,
            EventoFfi::SeguridadSeEncarga => Evento::SeguridadSeEncarga,
        }
    }
}

fn revisada(ultima: Option<&Ultima>) -> Result<&Ultima, ErrorPuente> {
    ultima.ok_or_else(|| fallo(SIN_REVISION))
}

pub(crate) fn abrir(
    almacen: &dyn AlmacenFfi,
    ultima: Option<&Ultima>,
    app: &str,
    canales: &[CanalFfi],
    acepta_guardar: bool,
) -> Result<CasoFfi, ErrorPuente> {
    let planes = planes(canales)?;
    let guardado = if acepta_guardar {
        Guardado::Aceptado
    } else {
        Guardado::SinPreguntar
    };
    let informe = revisada(ultima)?.revision.informe();
    let caso = abrir_caso(
        &mut Archivos(almacen),
        &planes,
        informe,
        &paquete(app)?,
        guardado,
    )?;
    Ok(caso_ffi(&caso))
}

pub(crate) fn avanzar(
    almacen: &dyn AlmacenFfi,
    ultima: Option<&Ultima>,
    app: &str,
    evento: EventoFfi,
) -> Result<CasoFfi, ErrorPuente> {
    let ultima = revisada(ultima)?;
    let app = paquete(app)?;
    let evento = ultima.evento(&app, evento);
    let hoy = ultima.revision.informe().fecha;
    Ok(caso_ffi(&avanzar_caso(
        &mut Archivos(almacen),
        &app,
        evento,
        hoy,
    )?))
}

pub(crate) fn retomar(
    almacen: &dyn AlmacenFfi,
    ultima: Option<&Ultima>,
    app: &str,
) -> Result<CasoFfi, ErrorPuente> {
    let ultima = revisada(ultima)?;
    let app = paquete(app)?;
    Ok(caso_ffi(&retomar_caso(
        &mut Archivos(almacen),
        &app,
        ultima.presencia(&app),
        ultima.accesos_de(&app),
        ultima.revision.informe().fecha,
    )?))
}

pub(crate) fn borrar(almacen: &dyn AlmacenFfi, app: &str) -> Result<(), ErrorPuente> {
    Ok(borrar_caso(&mut Archivos(almacen), &paquete(app)?)?)
}

/// Compara con la última revisión, que debe ser posterior a la desinstalación, y se lo dice al caso.
pub(crate) fn comprobar(
    almacen: &dyn AlmacenFfi,
    ultima: Option<&Ultima>,
    app: &str,
    retirada: RetiradaFfi,
) -> Result<ComprobacionFfi, ErrorPuente> {
    let ultima = revisada(ultima)?;
    let app = paquete(app)?;
    let mut archivos = Archivos(almacen);
    let caso = match deteccion::AlmacenCasos::leer(&archivos).map_err(ErrorCaso::from)? {
        EstadoCasos::Disponibles(mut casos) => casos.remove(&app),
        EstadoCasos::Danados => return Err(ErrorCaso::Danados.into()),
        EstadoCasos::Ninguno => None,
    }
    .ok_or(ErrorCaso::SinCaso)?;
    let hoy = ultima.revision.informe().fecha;
    let en_uso = reglas_incluidas(hoy)?;
    let dialogo = (retirada.dialogo_epoch_ms).and_then(|ms| Instante::nuevo(ms / 1000).ok());
    let hecha = ultima.revision.comprobar_retirada(
        &caso,
        &ObservacionRetirada {
            archivada: valor(retirada.archivada),
            con_accesos: valor(retirada.con_accesos),
            con_dueno: valor(retirada.con_dueno),
            otro_perfil: valor(retirada.otro_perfil),
            dialogo,
        },
        &en_uso.indicadores,
    );
    if caso.paso() == Paso::Comprobar {
        let evento = if hecha.desactivada {
            Evento::ConstaDesactivada
        } else {
            Evento::PresenciaObservada(hecha.presencia())
        };
        avanzar_caso(&mut archivos, &app, evento, hoy)?;
    }
    Ok(ComprobacionFfi {
        resultado: hecha.resultado().nombre().to_owned(),
        texto: format!("{}.", hecha.texto()),
        restos: (hecha.restos.iter())
            .map(|r| RestoFfi {
                paquete: r.paquete.texto().to_owned(),
                que_hacer: r.que_hacer().to_owned(),
            })
            .collect(),
        faltan: (hecha.faltan.iter())
            .map(|f| f.descripcion().to_owned())
            .collect(),
        avisos: (hecha.avisos.iter())
            .map(|a| a.descripcion().to_owned())
            .collect(),
    })
}
