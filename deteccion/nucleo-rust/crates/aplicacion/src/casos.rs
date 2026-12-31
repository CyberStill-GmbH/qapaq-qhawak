//! Casos de uso.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use dominio::{
    Ambito, AnalisisApk, CambiosApp, Correlacion, DatoDelTelefono, DeteccionSinActivar, Evidencias,
    Fecha, Instante, LecturaAnalisis, LineaBase, Momento, Motivo, ObservacionApp,
    ObservacionDispositivo, Origen, OrigenVisto, Paquete, Perfil, RegistroApp, Respaldo,
    ResultadoReglas, Senales, estado_del_telefono,
};

use crate::MAXIMO_APPS;
use crate::cache::AlmacenCache;
use crate::paquetes::EstadoPaquete;
use crate::puertos::{
    AlmacenLineaBase, AppCorrelada, CatalogoIndicadores, Correlador, EntradaCorrelacion,
    ErrorAlmacen, EstadoLineaBase, EvaluadorReglas,
};
use crate::respuesta::AlmacenCasos;

/// Datos de una revisión.
#[derive(Debug, Clone)]
pub struct SolicitudRevision {
    /// Apps por revisar. En una revisión incremental, solo las nuevas o modificadas.
    pub apps: Vec<ObservacionApp>,
    /// Todos los paquetes instalados, si la lista es completa. Permite borrar los registros de las apps
    /// desinstaladas. Con `None` no se borra ninguno.
    pub inventario: Option<BTreeSet<Paquete>>,
    /// Observación del dispositivo.
    pub dispositivo: Option<ObservacionDispositivo>,
    /// Fecha de la revisión. Es una entrada para que el resultado no dependa del reloj.
    pub hoy: Fecha,
    /// Instante de la revisión, según el reloj del teléfono. Sin él no se ordena nada en el tiempo.
    pub instante: Option<Instante>,
    /// Análisis del archivo de las apps que lo tengan. Solo añade detalle: que falte no baja ni cambia nada.
    pub analisis: BTreeMap<Paquete, LecturaAnalisis>,
    /// De qué paquete salieron las reglas y los indicadores, si se abrieron con [`crate::abrir_paquete`].
    pub paquete: Option<EstadoPaquete>,
}

/// Con qué se compararon las apps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenciaLineaBase {
    /// Había una línea base válida.
    Disponible,
    /// Primera revisión.
    NoCreada,
    /// Estaba dañada y se creó otra.
    Danada,
    /// No se pudo leer. Se conserva sin cambios.
    Ilegible,
}

impl ReferenciaLineaBase {
    /// Nombre estable.
    pub const fn nombre(self) -> &'static str {
        match self {
            Self::Disponible => "disponible",
            Self::NoCreada => "no_creada",
            Self::Danada => "danada",
            Self::Ilegible => "ilegible",
        }
    }
}

/// Resultado de una app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InformeApp {
    /// App revisada.
    pub paquete: Paquete,
    /// Quién la instaló, según lo que Android dice hoy.
    pub origen: Origen,
    /// Venía con el teléfono, y se comprobó.
    pub del_sistema: bool,
    /// No se pudo leer si venía con el teléfono.
    pub del_sistema_sin_saber: Option<Motivo>,
    /// Android ya no lo dice, pero una revisión anterior vio que venía de fuera de Google Play. Las reglas lo tienen en
    /// cuenta: que desaparezca quien la instaló no reduce el riesgo.
    pub origen_anterior: Option<OrigenVisto>,
    /// Diferencias con la línea base, las use o no alguna regla.
    pub cambios: CambiosApp,
    /// Lo observado en esta revisión. Es lo único que [`aceptar_cambios`] puede aceptar.
    pub visto: RegistroApp,
    /// `false` si no se pudo leer la línea base: no hay cambios mostrados que aceptar.
    pub comparada: bool,
    /// Resultado de las reglas.
    pub resultado: ResultadoReglas,
    /// Qué puede hacer. Describe: no cambia el resultado.
    pub perfil: Perfil,
    /// Análisis de su archivo, si se hizo.
    pub analisis: Option<LecturaAnalisis>,
    /// Qué día se analizó el archivo. Puede ser anterior al de la revisión.
    pub analizado: Option<Fecha>,
    /// Qué sostiene cada explicación de sus hallazgos. Vacío si no tiene ninguno.
    pub respaldo: Vec<Respaldo>,
    /// Tenía icono y ya no. El último día en que se vio con él.
    pub icono_retirado: Option<Fecha>,
    /// Entidad protegida a la que se parece en al menos dos cosas.
    pub parecida: Option<String>,
}

/// Resultado de una revisión.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InformeRevision {
    /// Fecha recibida.
    pub fecha: Fecha,
    /// Instante recibido. Lo que se vio puede haber cambiado desde entonces.
    pub instante: Option<Instante>,
    /// Con qué se comparó.
    pub linea_base: ReferenciaLineaBase,
    /// La línea base quedó guardada para la próxima revisión.
    pub linea_base_guardada: bool,
    /// Versión de los indicadores usados.
    pub version_indicadores: u64,
    /// Paquete en uso. Si venció, la interfaz debe decirlo.
    pub paquete: Option<EstadoPaquete>,
    /// Detecciones que esta versión todavía no aplica. No equivalen a un resultado limpio.
    pub sin_activar: Vec<DeteccionSinActivar>,
    /// Apps ordenadas por paquete.
    pub apps: Vec<InformeApp>,
    /// Resultado del dispositivo, si se observó.
    pub dispositivo: Option<ResultadoReglas>,
    /// Cómo está el teléfono, dato por dato. Vacío si no se observó.
    pub telefono: Vec<DatoDelTelefono>,
    /// Lo que se relaciona con algún hallazgo.
    pub correlacion: Correlacion,
}

impl InformeRevision {
    /// Alguna regla sobre una app no pudo comprobarse por falta de datos. Cada resultado indica cuáles.
    ///
    /// Las del teléfono no cuentan: Android nunca deja leer algunos de sus datos, y toda revisión saldría incompleta. Lo que
    /// falta de él consta en [`InformeRevision::telefono`].
    pub fn incompleta(&self) -> bool {
        self.apps.iter().any(|a| a.resultado.incompleto())
    }
}

/// La solicitud no puede atenderse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorRevision {
    /// Supera [`MAXIMO_APPS`].
    DemasiadasApps,
    /// Dos observaciones describen el mismo paquete.
    AppDuplicada,
}

impl fmt::Display for ErrorRevision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DemasiadasApps => write!(f, "la revisión supera las {MAXIMO_APPS} apps"),
            Self::AppDuplicada => f.write_str("hay dos observaciones del mismo paquete"),
        }
    }
}

impl std::error::Error for ErrorRevision {}

/// Las señales de todas las apps ya están revisadas. Falta, si se quiere, abrir archivos con [`crate::profundizar`].
#[derive(Debug)]
pub struct RevisionRapida {
    informe: InformeRevision,
    observadas: Vec<(ObservacionApp, Senales)>,
    base: LineaBase,
    inventario: Option<BTreeSet<Paquete>>,
    /// Lo que se sabía de las apps que esta revisión ya no encontró. Se olvida al terminar.
    retiradas: BTreeMap<Paquete, RegistroApp>,
    momento: Momento,
    telefono: Option<Senales>,
}

impl RevisionRapida {
    /// Primer resultado, que ya se puede enseñar.
    pub const fn informe(&self) -> &InformeRevision {
        &self.informe
    }

    /// Lo observado en cada app.
    pub(crate) fn observadas(&self) -> impl Iterator<Item = &ObservacionApp> {
        self.observadas.iter().map(|(app, _)| app)
    }

    pub(crate) const fn inventario(&self) -> Option<&BTreeSet<Paquete>> {
        self.inventario.as_ref()
    }

    /// Lo que se recuerda de las apps que siguen.
    pub(crate) const fn base(&self) -> &LineaBase {
        &self.base
    }

    /// Lo que se recordaba de una que esta revisión ya no encontró.
    pub(crate) fn retirada(&self, paquete: &Paquete) -> Option<&RegistroApp> {
        self.retiradas.get(paquete)
    }

    pub(crate) fn en_informe(self) -> InformeRevision {
        self.informe
    }

    /// Añade el análisis de un archivo. Cambia lo que se describe, nunca lo que dijeron las reglas.
    pub(crate) fn anotar_analisis(
        &mut self,
        paquete: &Paquete,
        leido: LecturaAnalisis,
        dia: Fecha,
    ) {
        let apps = self.informe.apps.iter_mut().zip(&self.observadas);
        for (informe, (app, senales)) in apps {
            if informe.paquete == *paquete {
                (informe.perfil, informe.respaldo) =
                    describir(app, senales, &informe.resultado, leido.dato());
                informe.analizado = leido.dato().map(|_| dia);
                informe.analisis = Some(leido);
                return;
            }
        }
    }

    /// Relaciona lo encontrado. Las reglas ya están cerradas: relacionar no puede cambiarlas.
    pub(crate) fn correlacionar(
        &mut self,
        evaluador: &impl EvaluadorReglas,
        indicadores: &impl CatalogoIndicadores,
        correlador: &impl Correlador,
    ) {
        let correladas: Vec<_> = (self.observadas.iter().zip(&self.informe.apps))
            .map(|((observacion, senales), informe)| AppCorrelada {
                observacion,
                origen: informe.origen,
                cambios: &informe.cambios,
                resultado: &informe.resultado,
                iniciadores: (self.base.apps.get(&informe.paquete))
                    .and_then(|r| r.iniciadores.as_ref()),
                analisis: informe.analisis.as_ref().and_then(|a| a.dato()),
                senales,
                perfil: &informe.perfil,
                respaldo: &informe.respaldo,
            })
            .collect();
        let correlacion = correlador.correlacionar(&EntradaCorrelacion {
            apps: &correladas,
            inventario: self.inventario.as_ref(),
            linea_base: &self.base,
            momento: self.momento,
            cadenas: evaluador.cadenas(),
            dispositivo: self.telefono.as_ref(),
            es_certificado_publico: &|h| indicadores.es_certificado_publico(h),
        });
        self.informe.correlacion = correlacion.minima();
    }
}

fn describir(
    app: &ObservacionApp,
    senales: &Senales,
    resultado: &ResultadoReglas,
    leido: Option<&AnalisisApk>,
) -> (Perfil, Vec<Respaldo>) {
    let perfil = Perfil::nuevo(app, leido);
    let respaldo = Respaldo::de_hallazgos(resultado, &Evidencias::nuevas(senales, &perfil, leido));
    (perfil, respaldo)
}

/// Revisa apps y dispositivo, y actualiza la línea base. Un fallo del almacén no impide evaluar las reglas.
pub fn revisar(
    evaluador: &impl EvaluadorReglas,
    indicadores: &impl CatalogoIndicadores,
    almacen: &mut impl AlmacenLineaBase,
    correlador: &impl Correlador,
    solicitud: SolicitudRevision,
) -> Result<InformeRevision, ErrorRevision> {
    revisar_senales(evaluador, indicadores, almacen, correlador, solicitud)
        .map(RevisionRapida::en_informe)
}

/// Igual que [`revisar`], y conserva lo necesario para seguir con los archivos.
pub fn revisar_senales(
    evaluador: &impl EvaluadorReglas,
    indicadores: &impl CatalogoIndicadores,
    almacen: &mut impl AlmacenLineaBase,
    correlador: &impl Correlador,
    solicitud: SolicitudRevision,
) -> Result<RevisionRapida, ErrorRevision> {
    let SolicitudRevision {
        apps,
        inventario,
        dispositivo,
        hoy,
        instante,
        mut analisis,
        paquete: estado_paquete,
    } = solicitud;
    if apps.len() > MAXIMO_APPS || inventario.as_ref().is_some_and(|i| i.len() > MAXIMO_APPS) {
        return Err(ErrorRevision::DemasiadasApps);
    }
    let cantidad = apps.len();
    let apps: BTreeMap<_, _> = apps.into_iter().map(|a| (a.paquete.clone(), a)).collect();
    if apps.len() != cantidad {
        return Err(ErrorRevision::AppDuplicada);
    }

    let (referencia, mut base) = match almacen.leer() {
        Ok(EstadoLineaBase::Disponible(base)) => (ReferenciaLineaBase::Disponible, base),
        Ok(EstadoLineaBase::NoCreada) => (ReferenciaLineaBase::NoCreada, LineaBase::default()),
        Ok(EstadoLineaBase::Danada) => (ReferenciaLineaBase::Danada, LineaBase::default()),
        Err(_) => (ReferenciaLineaBase::Ilegible, LineaBase::default()),
    };
    let motivo_sin_registro = match referencia {
        ReferenciaLineaBase::Disponible => Motivo::RegistroAusente,
        ReferenciaLineaBase::NoCreada => Motivo::PrimeraRevision,
        ReferenciaLineaBase::Danada | ReferenciaLineaBase::Ilegible => Motivo::RegistroDanado,
    };

    let mut retiradas = BTreeMap::new();
    if let Some(instaladas) = &inventario {
        let sigue = |paquete: &Paquete| instaladas.contains(paquete) || apps.contains_key(paquete);
        let (siguen, faltan) = base.apps.into_iter().partition(|(p, _)| sigue(p));
        (base.apps, retiradas) = (siguen, faltan);
    }

    let momento = Momento {
        hoy,
        ahora: instante,
        anterior: base.revision,
        inventario: base.inventario,
    };
    let mut informes = Vec::with_capacity(apps.len());
    let mut observadas = Vec::with_capacity(apps.len());
    for (paquete, app) in apps {
        let anterior = base.apps.get(&paquete);
        let cambios = anterior.map_or_else(
            || CambiosApp::sin_referencia(motivo_sin_registro),
            |registro| registro.comparar(&app),
        );
        let visto = RegistroApp::nuevo(&app, hoy);
        let coincidencias = indicadores.comparar(&app);
        let tienda = coincidencias.tienda_verificada;
        let origen = app.origen(tienda);
        let origen_anterior = anterior
            .filter(|_| app.origen_perdido(tienda))
            .and_then(|registro| registro.origen_adverso(&app))
            .cloned();
        let mut siguiente = match anterior {
            Some(registro) => registro.actualizar(&app, hoy),
            None if referencia == ReferenciaLineaBase::Danada => {
                RegistroApp::sin_confirmar(&app, hoy)
            }
            None => visto.clone(),
        };
        siguiente.anotar_origen(&app, origen, anterior.and_then(|r| r.origen.as_ref()));
        siguiente.anotar_iniciador(&app, origen, anterior.and_then(|r| r.iniciadores.as_ref()));
        let mut senales = app.senales_completas(&coincidencias, origen_anterior.is_some());
        cambios.anotar(&mut senales);
        let resultado = evaluador.evaluar(Ambito::App, &senales);
        let icono_retirado = anterior.and_then(|r| r.icono_retirado(&app));
        siguiente.anotar_cronologia(&app, momento, anterior, &resultado);
        base.apps.insert(paquete.clone(), siguiente);
        let sistema = senales.valor(dominio::IdSenal::Rasgo(dominio::Rasgo::AppDelSistema));
        let del_sistema = sistema == dominio::Lectura::Presente(());
        let del_sistema_sin_saber = match sistema {
            dominio::Lectura::NoComprobable(motivo) => Some(motivo),
            _ => None,
        };
        let analisis = analisis.remove(&paquete);
        let leido = analisis.as_ref().and_then(|a| a.dato());
        let (perfil, respaldo) = describir(&app, &senales, &resultado, leido);
        let analizado = leido.map(|_| hoy);
        let parecida = indicadores.parecida(&app);
        observadas.push((app, senales));
        informes.push(InformeApp {
            paquete,
            origen,
            del_sistema,
            del_sistema_sin_saber,
            origen_anterior,
            cambios,
            visto,
            comparada: referencia != ReferenciaLineaBase::Ilegible,
            resultado,
            perfil,
            analisis,
            analizado,
            respaldo,
            icono_retirado,
            parecida,
        });
    }

    base.revision = instante.or(base.revision);
    // Solo sirve si de todas quedó un registro: si no, una app «nueva» podría llevar tiempo ahí.
    let completo = |i: &BTreeSet<Paquete>| i.iter().all(|p| base.apps.contains_key(p));
    if inventario.as_ref().is_some_and(completo) {
        base.inventario = instante.or(base.inventario);
    }

    // Un fallo de lectura puede ser pasajero: guardar ahora borraría una línea base válida.
    let linea_base_guardada = referencia != ReferenciaLineaBase::Ilegible
        && base.apps.len() <= MAXIMO_APPS
        && almacen.guardar(&base).is_ok();

    let telefono = dispositivo.map(|d| d.senales_completas(hoy));
    let informe = InformeRevision {
        fecha: hoy,
        instante,
        linea_base: referencia,
        linea_base_guardada,
        version_indicadores: indicadores.version(),
        paquete: estado_paquete,
        sin_activar: evaluador.sin_activar().to_vec(),
        apps: informes,
        correlacion: Correlacion::default(),
        dispositivo: (telefono.as_ref()).map(|s| evaluador.evaluar(Ambito::Dispositivo, s)),
        telefono: (telefono.as_ref()).map_or_else(Vec::new, estado_del_telefono),
    };
    let mut rapida = RevisionRapida {
        informe,
        observadas,
        base,
        inventario,
        retiradas,
        momento,
        telefono,
    };
    rapida.correlacionar(evaluador, indicadores, correlador);
    Ok(rapida)
}

/// No se pudieron aceptar los cambios.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorAceptar {
    /// No hay un registro válido de la app.
    SinRegistro,
    /// El informe se hizo sin poder leer la línea base.
    SinComparar,
    /// Falló el almacén.
    Almacen(ErrorAlmacen),
}

impl fmt::Display for ErrorAceptar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SinRegistro => f.write_str("no hay un registro válido de la app"),
            Self::SinComparar => f.write_str("el informe no comparó la app con su registro"),
            Self::Almacen(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for ErrorAceptar {}

/// La persona reconoce los cambios de una app en el informe que vio. Si la app cambió después, ese otro cambio
/// se seguirá informando.
pub fn aceptar_cambios(
    almacen: &mut impl AlmacenLineaBase,
    informe: &InformeApp,
) -> Result<(), ErrorAceptar> {
    if !informe.comparada {
        return Err(ErrorAceptar::SinComparar);
    }
    let EstadoLineaBase::Disponible(mut base) = almacen.leer().map_err(ErrorAceptar::Almacen)?
    else {
        return Err(ErrorAceptar::SinRegistro);
    };
    let registro = base
        .apps
        .get_mut(&informe.paquete)
        .ok_or(ErrorAceptar::SinRegistro)?;
    *registro = registro.aceptar(&informe.visto);
    if informe.icono_retirado.is_some() {
        registro.cronologia.con_icono = None;
    }
    almacen.guardar(&base).map_err(ErrorAceptar::Almacen)
}

/// Borra todo lo que el motor guardó sobre la persona y sus apps: la línea base, los casos y los análisis de archivos. Si
/// uno falla, borra los demás igualmente. El paquete de reglas se queda, porque no dice nada de la persona.
pub fn borrar_datos(
    linea_base: &mut impl AlmacenLineaBase,
    casos: &mut impl AlmacenCasos,
    cache: &mut impl AlmacenCache,
) -> Result<(), ErrorAlmacen> {
    let resultados = [linea_base.borrar(), casos.borrar(), cache.borrar()];
    resultados.into_iter().collect()
}
