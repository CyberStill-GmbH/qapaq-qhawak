//! Revisión profunda: abre el archivo de las apps que lo merecen, empezando por la más preocupante.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use dominio::{
    Desfase, Gravedad, Instante, Lectura, LecturaAnalisis, Motivo, MotivoParcial, Paquete,
};

use crate::analisis::{
    AnalizadorApk, AppInstalada, Continuar, Control, LimitesAnalisis, analizar_app,
};
use crate::cache::{
    AlmacenCache, AnalisisGuardado, ArchivosDeApp, CacheAnalisis, EstadoCache, IdentidadApp,
    MismaApp, Versiones, misma_app, terminado,
};
use crate::casos::{InformeRevision, RevisionRapida};
use crate::puertos::{CatalogoIndicadores, Correlador, EvaluadorReglas};

/// Por qué se abre el archivo de una app. Si hay varios motivos, consta el primero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MotivoProfunda {
    /// Tiene un hallazgo de esta gravedad.
    Hallazgo(Gravedad),
    /// Tiene una regla sin comprobar de esta gravedad, media o mayor.
    SinComprobar(Gravedad),
    /// Nunca se terminó de analizar.
    Nueva,
    /// Cambió desde su último análisis, o no se sabe.
    Modificada,
    /// Es la misma, pero su análisis se hizo con otras reglas, límites o motor.
    SinAnalisis,
}

/// Qué archivos se abren y cuáles no hace falta.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PlanProfunda {
    /// Apps que lo merecen, de la más urgente a la menos.
    pub orden: Vec<(Paquete, MotivoProfunda)>,
    /// Análisis anteriores que siguen valiendo, estén o no en `orden`.
    pub guardados: BTreeMap<Paquete, AnalisisGuardado>,
}

impl PlanProfunda {
    /// Las que hay que abrir: lo que ya se sabe de una app que no cambió no se repite.
    pub fn por_abrir(&self) -> impl Iterator<Item = &Paquete> {
        let paquetes = self.orden.iter().map(|(paquete, _)| paquete);
        paquetes.filter(|p| !self.guardados.contains_key(*p))
    }
}

/// Decide qué se analiza y en qué orden. Una app sin identidad completa siempre está en la lista.
///
/// «Nueva» y «modificada» se miden contra el último análisis terminado: cancelar no saca a nadie de la lista.
pub fn planificar(
    informe: &InformeRevision,
    identidades: &BTreeMap<Paquete, IdentidadApp>,
    cache: &CacheAnalisis,
    limites: &LimitesAnalisis,
    versiones: Versiones,
) -> PlanProfunda {
    let mut plan = PlanProfunda::default();
    let mut orden = Vec::new();
    for app in &informe.apps {
        let guardado = cache.apps.get(&app.paquete);
        let identidad = identidades.get(&app.paquete);
        let cambio = match (guardado, identidad) {
            (None, _) => Some(MotivoProfunda::Nueva),
            (Some(g), Some(i)) if g.vigente(i, limites, versiones) => {
                plan.guardados.insert(app.paquete.clone(), g.clone());
                None
            }
            (Some(g), Some(i)) if g.identidad == *i => Some(MotivoProfunda::SinAnalisis),
            _ => Some(MotivoProfunda::Modificada),
        };
        let hallazgo = app.resultado.gravedad();
        let duda = (app.resultado.gravedad_sin_comprobar()).filter(|g| *g >= Gravedad::Media);
        let motivo = (hallazgo.map(MotivoProfunda::Hallazgo))
            .or(duda.map(MotivoProfunda::SinComprobar))
            .or(cambio);
        if let Some(motivo) = motivo {
            // Entre dos con el mismo riesgo va antes la que no tiene un análisis vigente, y la última la que ya gastó su
            // tiempo.
            let agotada = cache.agotadas.contains(&app.paquete);
            let clave = (
                Reverse(hallazgo),
                Reverse(duda),
                agotada,
                cambio.is_none(),
                cambio,
            );
            orden.push((clave, app.paquete.clone(), motivo));
        }
    }
    orden.sort();
    plan.orden = orden
        .into_iter()
        .map(|(_, p, motivo)| (p, motivo))
        .collect();
    plan
}

/// Cuánto se lleva. Solo cuenta apps terminadas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Avance {
    /// Archivos de app ya analizados.
    pub terminadas: usize,
    /// Los que hay que analizar.
    pub total: usize,
}

/// Acceso a los archivos de las apps instaladas.
pub trait AppsInstaladas {
    /// Una app.
    type App: AppInstalada<Identidad = ArchivosDeApp>;
    /// La app con ese nombre. Que ya no esté se sabe al leer su identidad.
    fn app(&self, paquete: &Paquete) -> Self::App;
}

/// Lo que necesita la revisión profunda.
pub struct Recursos<'a, E, I, C, A, P> {
    /// Las mismas reglas que en la revisión rápida. No se vuelven a evaluar.
    pub evaluador: &'a E,
    /// Los mismos indicadores.
    pub indicadores: &'a I,
    /// Rehace el grafo al final, una vez.
    pub correlador: &'a C,
    /// Lee los archivos.
    pub analizador: &'a A,
    /// De dónde salen.
    pub apps: &'a P,
    /// Topes por app.
    pub limites: &'a LimitesAnalisis,
    /// Cancelación y límite de toda la revisión.
    pub control: &'a dyn Control,
    /// Empieza a contar el límite de una app. Sin él, una sola podría gastar el tiempo de todas.
    pub por_app: &'a dyn Fn() -> Box<dyn Control>,
}

/// Cómo terminó.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinRevision {
    /// Se leyeron todas las apps y se intentó con todos los archivos. Los que no se pudieron terminar están en
    /// `sin_archivo`.
    Completa,
    /// La persona la canceló.
    Cancelada,
    /// Se acabó el tiempo.
    SinTiempo,
    /// Se analizaron los archivos, pero faltaron las señales de alguna app.
    FaltanSenales,
    /// No se sabe si se vieron todas las apps instaladas.
    ListaIncompleta,
}

/// Resultado de las dos fases.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revision {
    /// Todo lo encontrado, aunque no se terminara.
    pub informe: InformeRevision,
    /// Cómo terminó.
    pub fin: FinRevision,
    /// Apps de las que no se leyó nada. Nunca cuentan como revisadas.
    pub sin_senales: BTreeSet<Paquete>,
    /// Apps con las señales revisadas y el archivo sin analizar del todo.
    pub sin_archivo: BTreeSet<Paquete>,
    /// Con qué se hizo.
    pub versiones: Versiones,
    /// Qué instalación de cada app se vio.
    apps: AppsVistas,
}

type AppsVistas = BTreeMap<Paquete, (Lectura<u64>, Lectura<Instante>)>;

/// Para o sigue lo que diga cualquiera de los dos.
struct Ambos<'a>(&'a dyn Control, &'a dyn Control);

impl Control for Ambos<'_> {
    fn continuar(&self) -> Continuar {
        match self.0.continuar() {
            Continuar::Si => self.1.continuar(),
            otro => otro,
        }
    }
}

/// Analiza los archivos que lo merecen y completa el informe. Nunca quita ni rebaja un hallazgo.
///
/// `sin_senales` son las apps que la revisión rápida no llegó a leer. Se suman las del inventario que falten. Cada `avance` llega al terminar una app.
pub fn profundizar<E, I, C, A, P>(
    mut rapida: RevisionRapida,
    mut sin_senales: BTreeSet<Paquete>,
    recursos: &Recursos<'_, E, I, C, A, P>,
    almacen: &mut impl AlmacenCache,
    avance: &mut dyn FnMut(Avance),
) -> Revision
where
    E: EvaluadorReglas,
    I: CatalogoIndicadores,
    C: Correlador,
    A: AnalizadorApk,
    P: AppsInstaladas,
{
    let hoy = rapida.informe().fecha;
    let versiones = Versiones {
        reglas: (rapida.informe().apps.first()).map_or(0, |a| a.resultado.version_reglas),
        indicadores: rapida.informe().version_indicadores,
        motor: recursos.analizador.version(),
    };
    // Dañada o ilegible, se empieza de cero: solo cuesta tiempo.
    let mut cache = match almacen.leer() {
        Ok(EstadoCache::Disponible(cache)) => cache,
        _ => CacheAnalisis::default(),
    };
    let lista_completa = rapida.inventario().is_some();
    if let Some(instaladas) = rapida.inventario() {
        cache.apps.retain(|paquete, _| instaladas.contains(paquete));
        cache
            .agotadas
            .retain(|paquete| instaladas.contains(paquete));
        let leidas: BTreeSet<_> = rapida.observadas().map(|a| &a.paquete).collect();
        sin_senales.extend(instaladas.iter().filter(|p| !leidas.contains(p)).cloned());
    }

    let mut esperadas = BTreeMap::new();
    let mut identidades = BTreeMap::new();
    let mut vistas = AppsVistas::new();
    for app in rapida.observadas() {
        let visto = (app.version_codigo, app.instalacion.actualizada);
        vistas.insert(app.paquete.clone(), visto);
        if recursos.control.continuar() != Continuar::Si {
            continue;
        }
        let Ok(archivos) = recursos.apps.app(&app.paquete).identidad() else {
            continue;
        };
        if let Some(identidad) = IdentidadApp::nueva(app, &archivos) {
            identidades.insert(app.paquete.clone(), identidad);
        }
        esperadas.insert(app.paquete.clone(), (misma_app(app, &archivos), archivos));
    }

    let plan = planificar(
        rapida.informe(),
        &identidades,
        &cache,
        recursos.limites,
        versiones,
    );
    for (paquete, guardado) in &plan.guardados {
        let analisis = Lectura::Presente(guardado.analisis.clone());
        rapida.anotar_analisis(paquete, analisis, guardado.dia);
    }

    let mut sin_archivo: BTreeSet<_> = plan.por_abrir().cloned().collect();
    let total = sin_archivo.len();
    let mut fin = FinRevision::Completa;
    for (hechas, paquete) in plan.por_abrir().enumerate() {
        if let Some(motivo) = parada(recursos.control) {
            fin = motivo;
            break;
        }
        let lectura = match esperadas.get(paquete) {
            None | Some((MismaApp::NoSeSabe, _)) => Lectura::NoComprobable(Motivo::ErrorLectura),
            Some((MismaApp::No, _)) => Lectura::NoComprobable(Motivo::CambioDuranteLaLectura),
            Some((MismaApp::Si, archivos)) => {
                let de_la_app = (recursos.por_app)();
                analizar_app(
                    &recursos.apps.app(paquete),
                    Some(archivos),
                    recursos.analizador,
                    recursos.limites,
                    &Ambos(recursos.control, &*de_la_app),
                )
            }
        };
        let a_medias = cortada(&lectura);
        let leida = matches!(lectura, Lectura::Presente(_));
        let motivo = a_medias.then(|| parada(recursos.control)).flatten();
        if let (Some(analisis), Some(identidad)) = (terminado(&lectura), identidades.get(paquete)) {
            let guardado = AnalisisGuardado {
                identidad: identidad.clone(),
                limites: *recursos.limites,
                versiones,
                dia: hoy,
                analisis: analisis.clone(),
            };
            cache.apps.insert(paquete.clone(), guardado);
        }
        // Lo que alcanzó a leer se enseña, aunque la app siga pendiente.
        rapida.anotar_analisis(paquete, lectura, hoy);
        if let Some(motivo) = motivo {
            fin = motivo;
            break;
        }
        if a_medias {
            cache.agotadas.insert(paquete.clone());
        } else {
            cache.agotadas.remove(paquete);
            if leida {
                sin_archivo.remove(paquete);
            }
        }
        avance(Avance {
            terminadas: hechas + 1,
            total,
        });
    }
    // Si falla, la próxima vez se tarda más. No cambia este resultado.
    let _ = almacen.guardar(&cache);
    if total > 0 || !plan.guardados.is_empty() {
        rapida.correlacionar(
            recursos.evaluador,
            recursos.indicadores,
            recursos.correlador,
        );
    }
    if fin == FinRevision::Completa {
        if !sin_senales.is_empty() {
            fin = FinRevision::FaltanSenales;
        } else if !lista_completa {
            fin = FinRevision::ListaIncompleta;
        }
    }
    Revision {
        informe: rapida.en_informe(),
        fin,
        sin_senales,
        sin_archivo,
        versiones,
        apps: vistas,
    }
}

fn parada(control: &dyn Control) -> Option<FinRevision> {
    match control.continuar() {
        Continuar::Si => None,
        Continuar::Cancelado => Some(FinRevision::Cancelada),
        Continuar::SinTiempo => Some(FinRevision::SinTiempo),
    }
}

/// Quedó a medias porque alguien pidió parar.
fn cortada(lectura: &LecturaAnalisis) -> bool {
    match lectura {
        Lectura::Presente(a) => [MotivoParcial::Tiempo, MotivoParcial::Cancelado]
            .iter()
            .any(|m| a.cobertura.motivos.contains(m)),
        Lectura::Ausente => false,
        Lectura::NoComprobable(m) => matches!(m, Motivo::Cancelado | Motivo::TiempoAgotado),
    }
}

/// El último resultado completo. Vive en memoria: escrito en el teléfono diría qué se encontró a quien lo controle.
#[derive(Debug, Default)]
pub struct UltimoValido(Option<Revision>);

impl UltimoValido {
    /// Lo reemplaza solo si esta terminó. Devuelve si lo hizo.
    pub fn registrar(&mut self, revision: &Revision) -> bool {
        let completa = revision.fin == FinRevision::Completa;
        if completa {
            self.0 = Some(revision.clone());
        }
        completa
    }

    /// El informe, con la fecha y el instante en que se hizo.
    pub fn informe(&self) -> Option<&InformeRevision> {
        self.0.as_ref().map(|r| &r.informe)
    }

    /// Qué pudo cambiar desde entonces. Nunca está vacío: los accesos cambian sin que nadie avise.
    ///
    /// `instaladas` son todas las apps de ahora. Si falta la identidad de alguna, cuenta como distinta.
    pub fn desfase(
        &self,
        versiones: Versiones,
        instaladas: &BTreeMap<Paquete, Option<ArchivosDeApp>>,
    ) -> BTreeSet<Desfase> {
        let mut desfase = BTreeSet::from([Desfase::Accesos]);
        let Some(revision) = &self.0 else {
            return desfase;
        };
        let antes = revision.versiones;
        let iguales = revision.apps.len() == instaladas.len()
            && instaladas.iter().all(|(paquete, archivos)| {
                let hoy = archivos.as_ref().map(|a| (a.version, a.actualizada));
                let visto = revision.apps.get(paquete);
                hoy.is_some() && hoy == visto.and_then(|(v, a)| Some((*v.dato()?, *a.dato()?)))
            });
        for (cambio, cual) in [
            (antes.reglas != versiones.reglas, Desfase::Reglas),
            (
                antes.indicadores != versiones.indicadores,
                Desfase::Indicadores,
            ),
            (antes.motor != versiones.motor, Desfase::Motor),
            (!iguales, Desfase::Apps),
        ] {
            if cambio {
                desfase.insert(cual);
            }
        }
        desfase
    }

    /// Lo olvida, por ejemplo al borrar los datos.
    pub fn olvidar(&mut self) {
        self.0 = None;
    }
}
