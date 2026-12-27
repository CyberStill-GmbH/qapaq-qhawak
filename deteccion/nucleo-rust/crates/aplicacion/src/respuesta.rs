//! Casos de uso de la respuesta: abrir, seguir, retomar y borrar casos.

use std::collections::BTreeMap;
use std::fmt;

use dominio::{
    Caducidad, Camino, Caso, Cierre, Clasificacion, Evento, Evidencia, Fecha, Observado, Paquete,
    Paso, Ruta, Valor,
};

use crate::casos::{InformeApp, InformeRevision};
use crate::puertos::ErrorAlmacen;

/// Máximo de casos guardados.
pub const MAXIMO_CASOS: usize = 50;

/// Casos por paquete. Como mucho uno por app.
pub type Casos = BTreeMap<Paquete, Caso>;

/// Lo que encontró el almacén de casos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EstadoCasos {
    /// Nunca se guardó ninguno, o se borraron.
    Ninguno,
    /// Listos para seguir.
    Disponibles(Casos),
    /// Existen, pero su contenido no es válido.
    Danados,
}

/// Guarda los casos. Las mismas exigencias que la línea base: privado, fuera de copias y reemplazo atómico.
pub trait AlmacenCasos {
    /// Lee todos.
    fn leer(&self) -> Result<EstadoCasos, ErrorAlmacen>;
    /// Los reemplaza.
    fn guardar(&mut self, casos: &Casos) -> Result<(), ErrorAlmacen>;
    /// Los borra.
    fn borrar(&mut self) -> Result<(), ErrorAlmacen>;
}

/// No se pudo seguir con un caso. Lo guardado no cambia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCaso {
    /// La app no está en el informe, o ninguna regla la señala.
    SinHallazgos,
    /// No hay un caso de esa app.
    SinCaso,
    /// El evento no corresponde al paso pendiente.
    FueraDeLugar,
    /// Hay demasiados casos abiertos.
    Lleno,
    /// Los casos guardados están dañados. Hay que decirlo: solo [`borrar_caso`] los descarta, y los descarta todos.
    Danados,
    /// Falló el almacén.
    Almacen(ErrorAlmacen),
}

impl fmt::Display for ErrorCaso {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SinHallazgos => f.write_str("ninguna regla señala esa app"),
            Self::SinCaso => f.write_str("no hay un caso de esa app"),
            Self::FueraDeLugar => f.write_str("el evento no corresponde al paso pendiente"),
            Self::Lleno => f.write_str("hay demasiados casos abiertos"),
            Self::Danados => f.write_str("los casos guardados están dañados"),
            Self::Almacen(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for ErrorCaso {}

impl From<ErrorAlmacen> for ErrorCaso {
    fn from(error: ErrorAlmacen) -> Self {
        Self::Almacen(error)
    }
}

/// Lo que pide una app en el conjunto del informe y de los casos abiertos. `None` si ningún hallazgo la señala.
///
/// Si otra app pide ayuda primero, un troyano también: quitar una puede avisar a quien instaló la otra. De las otras
/// solo cuentan los hallazgos: un dato ilegible en cualquiera de ellas no debe cambiar el primer paso de un troyano. De la
/// propia cuentan también las reglas sin comprobar, porque un dato que falta no puede ahorrar la llamada al banco.
pub fn clasificar(informe: &InformeRevision, casos: &Casos, paquete: &Paquete) -> Option<Camino> {
    let app = senalada(informe, paquete)?;
    let hallazgos = app.resultado.hallazgos.iter().map(|h| h.clasificacion);
    let pendientes = app.resultado.sin_comprobar.iter().map(|r| r.clasificacion);
    let troyano = hallazgos.chain(pendientes).any(puede_ser_troyano);
    let propio = Camino::nuevo(Ruta::de_guia(app.resultado.guia()?), troyano);
    Some(junto_a_otras(propio, informe, casos, paquete))
}

/// Lo que piden solo sus hallazgos. Un dato que hoy no se pudo leer no reabre un caso cerrado, ni tampoco otra app.
fn comprobado(app: &InformeApp) -> Camino {
    app.resultado
        .hallazgos
        .iter()
        .map(|h| Camino::nuevo(Ruta::de_guia(h.guia), puede_ser_troyano(h.clasificacion)))
        .fold(Ruta::Reconocer.into(), Camino::unir)
}

/// El control remoto cuenta: puede leer los códigos del banco.
fn puede_ser_troyano(clasificacion: Clasificacion) -> bool {
    matches!(
        clasificacion,
        Clasificacion::TroyanoBancario | Clasificacion::VigilanciaOControlRemoto
    )
}

fn senalada<'a>(informe: &'a InformeRevision, paquete: &Paquete) -> Option<&'a InformeApp> {
    informe
        .apps
        .iter()
        .find(|a| a.paquete == *paquete && !a.resultado.hallazgos.is_empty())
}

fn junto_a_otras(
    propio: Camino,
    informe: &InformeRevision,
    casos: &Casos,
    paquete: &Paquete,
) -> Camino {
    let en_informe = informe
        .apps
        .iter()
        .filter(|a| a.paquete != *paquete)
        .flat_map(|a| &a.resultado.hallazgos)
        .any(|h| Ruta::de_guia(h.guia) == Ruta::PedirAyuda);
    let en_casos = casos
        .values()
        // Una conservada, o en manos de Seguridad, puede seguir instalada.
        .filter(|c| c.paquete != *paquete && c.progreso().cierre != Some(Cierre::Retirada))
        .any(|c| c.progreso().camino.ruta() == Ruta::PedirAyuda);
    if propio.ruta() == Ruta::Troyano && (en_informe || en_casos) {
        propio.unir(Ruta::PedirAyuda.into())
    } else {
        propio
    }
}

/// Pone al día los casos abiertos con lo que acaba de encontrar una revisión, aunque no trajera todas las apps.
fn poner_al_dia(casos: &mut Casos, informe: &InformeRevision) {
    let hoy = informe.fecha;
    // Primero lo que cada app pide por sí misma.
    for (paquete, caso) in casos.iter_mut() {
        if caso.paso() == Paso::Cerrado {
            continue;
        }
        if let Some(app) = senalada(informe, paquete) {
            if let Some(camino) = clasificar(informe, &Casos::new(), paquete) {
                caso.agravar(camino, hoy);
            }
            caso.completar_evidencia(evidencia(app, hoy), hoy);
            caso.observar(observado(app));
        } else if let Some(app) = informe.apps.iter().find(|a| a.paquete == *paquete) {
            caso.anotar_perdidos(&app.visto.permisos);
        }
    }
    // Después, lo que cambia por los otros casos.
    let todos = casos.clone();
    for (paquete, caso) in casos.iter_mut() {
        let camino = junto_a_otras(caso.progreso().camino, informe, &todos, paquete);
        caso.agravar(camino, hoy);
    }
}

fn leer_todos(almacen: &impl AlmacenCasos) -> Result<Casos, ErrorCaso> {
    match almacen.leer()? {
        EstadoCasos::Disponibles(casos) => Ok(casos),
        EstadoCasos::Ninguno => Ok(Casos::new()),
        EstadoCasos::Danados => Err(ErrorCaso::Danados),
    }
}

/// Reabre los cerrados cuya app cambió desde entonces, y olvida los que pasaron su plazo. Primero lo primero: un cambio no
/// puede perderse porque el plazo venza ese mismo día.
fn revisar_cerrados(casos: &mut Casos, informe: &InformeRevision, caducidad: Caducidad) {
    let hoy = informe.fecha;
    for app in &informe.apps {
        let Some(caso) = casos.get_mut(&app.paquete) else {
            continue;
        };
        if caso.paso() != Paso::Cerrado {
            continue;
        }
        if app.resultado.hallazgos.is_empty() {
            caso.anotar_perdidos(&app.visto.permisos);
            continue;
        }
        let ahora = observado(app);
        if !caso.debe_reabrirse(&ahora, comprobado(app)) {
            caso.observar(ahora);
            continue;
        }
        let caso = caso.clone();
        if let Some(camino) = clasificar(informe, casos, &app.paquete) {
            let nuevo = reabrir(&caso, camino, app, hoy);
            casos.insert(app.paquete.clone(), nuevo);
        }
    }
    casos.retain(|_, caso| {
        // Se cerró con el reloj adelantado: su plazo cuenta desde hoy. Si hoy es anterior a su apertura, el reloj que está
        // mal es el de ahora, y no se toca.
        if caso.paso() == Paso::Cerrado && hoy >= caso.abierto {
            caso.actualizado = caso.actualizado.min(hoy);
        }
        !caso.caducado(caducidad, hoy)
    });
}

/// Un caso nuevo que pide al menos lo mismo que el cerrado y conserva las reglas que lo señalaron.
fn reabrir(cerrado: &Caso, camino: Camino, app: &InformeApp, hoy: Fecha) -> Caso {
    let mut evidencia = evidencia(app, hoy);
    evidencia.sumar_reglas(cerrado.evidencia().reglas.clone());
    let camino = camino.unir(cerrado.progreso().camino);
    Caso::abrir(cerrado.paquete.clone(), camino, evidencia, hoy)
}

/// Pone al día los casos. Hay que llamarla una vez después de cada revisión y antes de seguir con cualquier caso: un
/// hallazgo en otra app puede obligar a pedir ayuda antes de tocar esta. Con un informe viejo reabriría casos ya resueltos.
pub fn actualizar_casos(
    almacen: &mut impl AlmacenCasos,
    informe: &InformeRevision,
    caducidad: Caducidad,
) -> Result<(), ErrorCaso> {
    let antes = leer_todos(almacen)?;
    let mut casos = antes.clone();
    revisar_cerrados(&mut casos, informe, caducidad);
    poner_al_dia(&mut casos, informe);
    if casos != antes {
        almacen.guardar(&casos)?;
    }
    Ok(())
}

/// Abre el caso de una app señalada y pone al día los demás. Si ya hay uno sin cerrar, lo retoma y solo puede hacerse
/// más prudente. Si estaba cerrado, el nuevo pide al menos lo mismo que aquel.
pub fn abrir_caso(
    almacen: &mut impl AlmacenCasos,
    informe: &InformeRevision,
    paquete: &Paquete,
) -> Result<Caso, ErrorCaso> {
    let mut casos = leer_todos(almacen)?;
    let app = senalada(informe, paquete).ok_or(ErrorCaso::SinHallazgos)?;
    let camino = clasificar(informe, &casos, paquete).ok_or(ErrorCaso::SinHallazgos)?;
    let hoy = informe.fecha;
    let nuevo = match casos.get(paquete) {
        None => Some(Caso::abrir(
            paquete.clone(),
            camino,
            evidencia(app, hoy),
            hoy,
        )),
        Some(c) if c.paso() == Paso::Cerrado => Some(reabrir(c, camino, app, hoy)),
        Some(_) => None,
    };
    if let Some(nuevo) = nuevo {
        casos.remove(paquete);
        if casos.len() >= MAXIMO_CASOS {
            // Solo se olvida un caso cerrado, y el más antiguo.
            let antiguo = casos
                .values()
                .filter(|c| c.paso() == Paso::Cerrado)
                .min_by_key(|c| c.actualizado)
                .map(|c| c.paquete.clone())
                .ok_or(ErrorCaso::Lleno)?;
            casos.remove(&antiguo);
        }
        casos.insert(paquete.clone(), nuevo);
    }
    poner_al_dia(&mut casos, informe);
    let caso = casos.get(paquete).ok_or(ErrorCaso::SinCaso)?.clone();
    almacen.guardar(&casos)?;
    Ok(caso)
}

fn observado(app: &InformeApp) -> Observado {
    let hallazgos = &app.resultado.hallazgos;
    Observado {
        version_codigo: app.visto.version_codigo,
        certificados: app.visto.certificados.clone(),
        permisos: app.visto.permisos.clone(),
        reglas: hallazgos.iter().map(|h| h.regla.clone()).collect(),
        detras: hallazgos.iter().flat_map(|h| h.sustituye.clone()).collect(),
    }
}

fn evidencia(app: &InformeApp, fecha: Fecha) -> Evidencia {
    let visto = &app.visto;
    Evidencia {
        fecha,
        version_codigo: visto.version_codigo,
        certificados: visto.certificados.clone(),
        instalador: visto.instalador.clone(),
        origen: app
            .origen_anterior
            .as_ref()
            .map_or(app.origen, |visto| visto.origen),
        permisos: visto.permisos.clone(),
        reglas: app
            .resultado
            .hallazgos
            .iter()
            .map(|h| h.regla.clone())
            .collect(),
    }
}

/// Aplica un evento y guarda el resultado antes de devolverlo. Así, abandonar en cualquier momento no pierde nada.
pub fn avanzar_caso(
    almacen: &mut impl AlmacenCasos,
    paquete: &Paquete,
    evento: Evento,
    hoy: Fecha,
) -> Result<Caso, ErrorCaso> {
    cambiar(almacen, paquete, |caso| {
        caso.aplicar(evento, hoy)
            .map_err(|_| ErrorCaso::FueraDeLugar)
    })
}

/// Retoma un caso abandonado. El teléfono pudo cambiar entretanto, así que primero se mira cómo está.
pub fn retomar_caso(
    almacen: &mut impl AlmacenCasos,
    paquete: &Paquete,
    presencia: Valor,
    (accesibilidad, administrador): (Valor, Valor),
    hoy: Fecha,
) -> Result<Caso, ErrorCaso> {
    cambiar(almacen, paquete, |caso| {
        // Mirar no cuenta como un intento fallido de desinstalarla.
        if caso.paso() != Paso::Comprobar || presencia == Valor::Ausente {
            // Un caso cerrado se devuelve tal cual.
            let _ = caso.aplicar(Evento::PresenciaObservada(presencia), hoy);
        }
        let accesos = Evento::AccesosObservados {
            accesibilidad,
            administrador,
            segun_la_persona: false,
        };
        // Si el paso no trata de los accesos, no hay nada que anotar.
        let _ = caso.aplicar(accesos, hoy);
        Ok(())
    })
}

fn cambiar(
    almacen: &mut impl AlmacenCasos,
    paquete: &Paquete,
    cambio: impl FnOnce(&mut Caso) -> Result<(), ErrorCaso>,
) -> Result<Caso, ErrorCaso> {
    let mut casos = match almacen.leer()? {
        EstadoCasos::Disponibles(casos) => casos,
        EstadoCasos::Ninguno => return Err(ErrorCaso::SinCaso),
        EstadoCasos::Danados => return Err(ErrorCaso::Danados),
    };
    let caso = casos.get_mut(paquete).ok_or(ErrorCaso::SinCaso)?;
    let antes = caso.clone();
    cambio(caso)?;
    let caso = caso.clone();
    if caso != antes {
        almacen.guardar(&casos)?;
    }
    Ok(caso)
}

/// Borra el caso de una app. Sirve también para que no quede rastro si otra persona usa el teléfono.
pub fn borrar_caso(almacen: &mut impl AlmacenCasos, paquete: &Paquete) -> Result<(), ErrorCaso> {
    match almacen.leer()? {
        EstadoCasos::Ninguno => Ok(()),
        EstadoCasos::Danados => Ok(almacen.borrar()?),
        EstadoCasos::Disponibles(mut casos) => {
            casos.remove(paquete);
            if casos.is_empty() {
                Ok(almacen.borrar()?)
            } else {
                Ok(almacen.guardar(&casos)?)
            }
        }
    }
}
