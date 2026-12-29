//! Análisis de archivos ya hechos. Solo valen para la misma app, con las mismas reglas y el mismo motor.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use dominio::{
    AnalisisApk, Fecha, HuellaSha256, Instante, Lectura, LecturaAnalisis, MotivoParcial,
    ObservacionApp, Paquete,
};
use sha2::{Digest, Sha256};

use crate::analisis::LimitesAnalisis;
use crate::puertos::ErrorAlmacen;

/// Lo que Android dice de los archivos de una app. Cambia cada vez que se instala o actualiza.
#[derive(Clone, PartialEq, Eq)]
pub struct ArchivosDeApp {
    /// `longVersionCode`.
    pub version: u64,
    /// Última instalación o actualización.
    pub actualizada: Instante,
    /// Ruta y bytes de cada archivo. Sin bytes si Android no los deja ver.
    pub archivos: Vec<(String, Option<u64>)>,
}

impl fmt::Debug for ArchivosDeApp {
    /// Las rutas llevan el nombre de la app.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ArchivosDeApp({} archivos)", self.archivos.len())
    }
}

/// Las señales y el archivo son de la misma instalación.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MismaApp {
    Si,
    No,
    NoSeSabe,
}

pub(crate) fn misma_app(app: &ObservacionApp, archivos: &ArchivosDeApp) -> MismaApp {
    let version = app.version_codigo.dato().map(|v| *v == archivos.version);
    let actualizada = (app.instalacion.actualizada.dato()).map(|a| *a == archivos.actualizada);
    match (version, actualizada) {
        (Some(false), _) | (_, Some(false)) => MismaApp::No,
        // Basta la fecha, que cambia con cada instalación. Una versión ilegible no puede librar a nadie del análisis.
        (_, Some(true)) => MismaApp::Si,
        _ => MismaApp::NoSeSabe,
    }
}

/// Qué instalación de una app se analizó.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentidadApp {
    /// `longVersionCode`.
    pub version: u64,
    /// Última instalación o actualización.
    pub actualizada: Instante,
    /// Certificados que la firman.
    pub certificados: BTreeSet<HuellaSha256>,
    /// Huella de las rutas y los tamaños de sus archivos. No es la de su contenido.
    pub archivos: HuellaSha256,
}

impl IdentidadApp {
    /// `None` si falta cualquier dato: una identidad a medias podría coincidir con la de otra instalación.
    pub fn nueva(app: &ObservacionApp, archivos: &ArchivosDeApp) -> Option<Self> {
        let certificados = app.certificados_sha256.dato()?.clone();
        if misma_app(app, archivos) != MismaApp::Si
            || app.version_codigo.dato().is_none()
            || certificados.is_empty()
            || archivos.archivos.is_empty()
        {
            return None;
        }
        let mut ordenados: Vec<_> = archivos.archivos.iter().collect();
        ordenados.sort();
        let mut huella = Sha256::new();
        for (ruta, bytes) in ordenados {
            huella.update((ruta.len() as u64).to_be_bytes());
            huella.update(ruta);
            huella.update((*bytes)?.to_be_bytes());
        }
        Some(Self {
            version: archivos.version,
            actualizada: archivos.actualizada,
            certificados,
            archivos: HuellaSha256::desde_bytes(huella.finalize().into()),
        })
    }
}

/// Con qué se hizo un resultado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Versiones {
    /// Reglas.
    pub reglas: u64,
    /// Indicadores.
    pub indicadores: u64,
    /// Analizador de archivos.
    pub motor: u32,
}

/// Un análisis guardado, con todo lo que decide si todavía sirve.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalisisGuardado {
    /// Qué instalación se analizó.
    pub identidad: IdentidadApp,
    /// Con qué límites.
    pub limites: LimitesAnalisis,
    /// Con qué versiones.
    pub versiones: Versiones,
    /// Qué día. Se enseña siempre que se reutiliza.
    pub dia: Fecha,
    /// Lo que se encontró en el archivo.
    pub analisis: AnalisisApk,
}

impl AnalisisGuardado {
    /// Todo coincide.
    pub fn vigente(
        &self,
        identidad: &IdentidadApp,
        limites: &LimitesAnalisis,
        versiones: Versiones,
    ) -> bool {
        self.identidad == *identidad && self.limites == *limites && self.versiones == versiones
    }
}

/// El último análisis terminado de cada app. No contiene hallazgos, reglas, nombres visibles ni accesos.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CacheAnalisis {
    /// Por paquete.
    pub apps: BTreeMap<Paquete, AnalisisGuardado>,
    /// Las que gastaron su tiempo sin terminar la última vez. A igual riesgo van detrás, para que unas pocas no
    /// dejen siempre sin turno a las demás.
    pub agotadas: BTreeSet<Paquete>,
}

/// Lo que se cortó por falta de tiempo se vuelve a intentar. Lo que no cabe, no cabrá mañana.
pub(crate) fn terminado(lectura: &LecturaAnalisis) -> Option<&AnalisisApk> {
    const PASAJEROS: [MotivoParcial; 3] = [
        MotivoParcial::Tiempo,
        MotivoParcial::Cancelado,
        MotivoParcial::Ilegible,
    ];
    let Lectura::Presente(analisis) = lectura else {
        return None;
    };
    let pasajero = |m: &MotivoParcial| analisis.cobertura.motivos.contains(m);
    (!PASAJEROS.iter().any(pasajero)).then_some(analisis)
}

/// Lo que encontró el almacén.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EstadoCache {
    /// No hay nada guardado.
    NoCreada,
    /// Lista para usarse.
    Disponible(CacheAnalisis),
    /// Dañada, de otro formato o demasiado grande. Se descarta entera.
    Danada,
}

/// Guarda los análisis. En Android, en la carpeta excluida de las copias, con reemplazo atómico.
pub trait AlmacenCache {
    /// Lee lo guardado.
    fn leer(&self) -> Result<EstadoCache, ErrorAlmacen>;
    /// Reemplaza todo.
    fn guardar(&mut self, cache: &CacheAnalisis) -> Result<(), ErrorAlmacen>;
    /// Borra todo.
    fn borrar(&mut self) -> Result<(), ErrorAlmacen>;
}
