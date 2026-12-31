//! Adaptador del motor de detección al puerto de la app. Las reglas están en el motor; aquí se abren y se ejecutan.

use std::collections::{BTreeMap, BTreeSet};

use aplicacion::{ErrorAplicacion, MotorDeteccion};
use deteccion::contrato::{leer_observacion_app, leer_observacion_dispositivo};
use deteccion::{
    actualizar_casos, revisar_senales, ErrorRevision, RevisionRapida, SolicitudRevision,
};
use deteccion_dominio::{
    AccesosVistos, Caducidad, Fecha, HuellaSha256, IdSenal, Instante, Lectura, ObservacionApp,
    Paquete, Valor,
};
use dominio::{ErrorDominio, Hallazgo};
use motor::EnUso;

use crate::almacenes::{AlmacenFfi, Archivos, SinPaquetes};
use crate::traduccion::{traducir, Contexto};

/// Reglas e indicadores de publicación. Lo genera `qhawak-lab empaquetar` y el CI comprueba que es idéntico.
const INCLUIDO: &[u8] = include_bytes!("../reglas/incluido.qhawak");
const HUELLA: &str = include_str!("../reglas/incluido.sha256");

/// Una recolección. Los documentos JSON son los del contrato v1 del motor.
#[derive(Clone, Debug, uniffi::Record)]
pub struct RecoleccionFfi {
    pub instante_epoch_ms: i64,
    /// Día en el teléfono, AAAA-MM-DD.
    pub hoy: String,
    /// Crece con cada recolección del proceso. Una anterior no sustituye a otra más nueva.
    pub orden: u64,
    pub dispositivo: Option<String>,
    pub apps: Vec<String>,
    /// `None` si Android no dio la lista completa.
    pub inventario: Option<Vec<String>>,
    pub pendientes: Vec<String>,
    /// Apps con un nombre de paquete que no se puede enviar.
    pub sin_describir: u32,
}

/// Lo que queda en memoria de la última revisión. Los casos lo necesitan.
pub(crate) struct Ultima {
    pub(crate) revision: RevisionRapida,
    pub(crate) accesos: BTreeMap<Paquete, AccesosVistos>,
    pub(crate) inventario: Option<BTreeSet<Paquete>>,
}

pub(crate) struct MotorQhawak<'a> {
    pub(crate) almacen: &'a dyn AlmacenFfi,
    pub(crate) ultima: Option<Ultima>,
}

pub(crate) fn abrir_reglas(incluido: &[u8], hoy: Fecha) -> Result<EnUso, ErrorAplicacion> {
    let huella =
        HuellaSha256::desde_hex(HUELLA.trim()).map_err(|_| ErrorAplicacion::Motor(SIN_REGLAS))?;
    motor::abrir(incluido, huella, &mut SinPaquetes, hoy)
        .map_err(|_| ErrorAplicacion::Motor(SIN_REGLAS))
}

pub(crate) fn reglas_incluidas(hoy: Fecha) -> Result<EnUso, ErrorAplicacion> {
    abrir_reglas(INCLUIDO, hoy)
}

const SIN_REGLAS: &str = "No se pudieron abrir las reglas de esta versión. No se revisó nada.";
const DEMASIADAS: &str =
    "Este teléfono tiene más apps de las que se pueden revisar. No se revisó nada.";
const REPETIDA: &str = "Android dio dos veces la misma app. Vuelve a revisar.";

/// Un acceso en marcha o autorizado. Solo es ausente si constan las dos cosas.
fn tiene(app: &ObservacionApp, acceso: &str) -> Valor {
    let [concedido, activo] = ["concedido", "activo"].map(|nivel| {
        IdSenal::desde_nombre(&format!("{acceso}.{nivel}")).map_or(
            Lectura::NoComprobable(deteccion_dominio::Motivo::NoInformada),
            |id| app.senales.valor(id),
        )
    });
    match (concedido, activo) {
        (Lectura::Presente(()), _) | (_, Lectura::Presente(())) => Lectura::Presente(()),
        (Lectura::Ausente, otro) | (otro, Lectura::Ausente) => otro,
        (no_se, _) => no_se,
    }
}

fn accesos(app: &ObservacionApp) -> AccesosVistos {
    AccesosVistos {
        accesibilidad: tiene(app, "accesibilidad"),
        administrador: tiene(app, "administrador"),
        notificaciones: tiene(app, "notificaciones"),
        superposicion: tiene(app, "superposicion"),
    }
}

impl MotorDeteccion for MotorQhawak<'_> {
    type Observacion = RecoleccionFfi;

    fn instante_epoch_ms(observacion: &RecoleccionFfi) -> i64 {
        observacion.instante_epoch_ms
    }

    fn evaluar(
        &mut self,
        r: &RecoleccionFfi,
        previos: &[Hallazgo],
    ) -> Result<Vec<Hallazgo>, ErrorAplicacion> {
        let hoy = Fecha::desde_texto(&r.hoy)
            .map_err(|_| ErrorAplicacion::Dominio(ErrorDominio::RelojInvalido))?;
        let en_uso = reglas_incluidas(hoy)?;

        let leidas: Vec<_> = (r.apps.iter())
            .map(|a| leer_observacion_app(a.as_bytes()))
            .collect();
        let ilegibles = leidas.iter().filter(|a| a.is_err()).count();
        let apps: Vec<_> = leidas.into_iter().filter_map(Result::ok).collect();
        let dispositivo =
            (r.dispositivo.as_ref()).and_then(|d| leer_observacion_dispositivo(d.as_bytes()).ok());
        // Un solo nombre que no se entiende hace dudosa la lista entera: con ella se decide qué ya no está.
        let inventario: Option<BTreeSet<_>> = (r.inventario.as_ref())
            .and_then(|i| i.iter().map(|p| Paquete::nuevo(p).ok()).collect());

        let nombres = (apps.iter())
            .filter_map(|a| Some((a.paquete.clone(), a.etiqueta.dato()?.clone())))
            .collect();
        let accesos: BTreeMap<_, _> = (apps.iter())
            .map(|a| (a.paquete.clone(), accesos(a)))
            .collect();

        let mut archivos = Archivos(self.almacen);
        let revision = revisar_senales(
            &en_uso.reglas,
            &en_uso.indicadores,
            &mut archivos,
            &motor::GRAFO,
            SolicitudRevision {
                apps,
                inventario: inventario.clone(),
                dispositivo,
                hoy,
                instante: Instante::nuevo(r.instante_epoch_ms / 1000).ok(),
                analisis: BTreeMap::new(),
                paquete: Some(en_uso.estado),
            },
        )
        .map_err(|e| {
            ErrorAplicacion::Motor(match e {
                ErrorRevision::DemasiadasApps => DEMASIADAS,
                ErrorRevision::AppDuplicada => REPETIDA,
            })
        })?;
        // Si los casos no se pueden guardar, la revisión sigue valiendo. Quien abra uno verá el fallo.
        let _ = actualizar_casos(&mut archivos, revision.informe(), Caducidad::PROPUESTA);

        let hallazgos = traducir(&Contexto {
            informe: revision.informe(),
            nombres: &nombres,
            accesos: &accesos,
            inventario: inventario.as_ref(),
            pendientes: &r.pendientes,
            ilegibles,
            sin_describir: r.sin_describir,
            atribucion: en_uso.indicadores.atribucion(),
            previos,
        });
        self.ultima = Some(Ultima {
            revision,
            accesos,
            inventario,
        });
        Ok(hallazgos)
    }
}
