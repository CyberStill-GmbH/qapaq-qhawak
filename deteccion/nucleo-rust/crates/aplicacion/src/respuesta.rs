//! Casos de uso de la respuesta: abrir, seguir, retomar y borrar casos.

use std::collections::BTreeMap;
use std::fmt;

use dominio::{Caso, Evento, Evidencia, Fecha, Paquete, Paso, Ruta, Valor};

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
    /// Los casos guardados están dañados. Hay que decirlo y abrir otro.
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

/// Camino que corresponde a una app en el conjunto del informe. `None` si ningún hallazgo la señala.
///
/// Si otra app pide ayuda primero, un troyano también: quitar una puede avisar a quien instaló la otra.
pub fn clasificar(informe: &InformeRevision, paquete: &Paquete) -> Option<Ruta> {
    let app = informe.apps.iter().find(|a| a.paquete == *paquete)?;
    if app.resultado.hallazgos.is_empty() {
        return None;
    }
    let propia = Ruta::de_guia(app.resultado.guia()?);
    let hay_otra = informe
        .apps
        .iter()
        .filter(|a| a.paquete != *paquete)
        .flat_map(|a| &a.resultado.hallazgos)
        .any(|h| Ruta::de_guia(h.guia) == Ruta::PedirAyuda);
    if propia == Ruta::Troyano && hay_otra {
        return Some(Ruta::PedirAyuda);
    }
    Some(propia)
}

/// Abre el caso de una app señalada. Si ya hay uno sin cerrar, lo retoma y solo puede hacerse más prudente.
pub fn abrir_caso(
    almacen: &mut impl AlmacenCasos,
    informe: &InformeRevision,
    paquete: &Paquete,
) -> Result<Caso, ErrorCaso> {
    let ruta = clasificar(informe, paquete).ok_or(ErrorCaso::SinHallazgos)?;
    let app = informe
        .apps
        .iter()
        .find(|a| a.paquete == *paquete)
        .ok_or(ErrorCaso::SinHallazgos)?;
    let hoy = informe.fecha;
    let mut casos = match almacen.leer()? {
        EstadoCasos::Disponibles(casos) => casos,
        EstadoCasos::Ninguno | EstadoCasos::Danados => Casos::new(),
    };
    let caso = match casos.remove(paquete) {
        Some(mut abierto) if abierto.progreso().paso != Paso::Cerrado => {
            abierto.agravar(ruta, hoy);
            abierto
        }
        _ => Caso::abrir(paquete.clone(), ruta, evidencia(app, hoy), hoy),
    };
    if casos.len() >= MAXIMO_CASOS {
        // Solo se olvida un caso cerrado, y el más antiguo.
        let antiguo = casos
            .values()
            .filter(|c| c.progreso().paso == Paso::Cerrado)
            .min_by_key(|c| c.actualizado)
            .map(|c| c.paquete.clone())
            .ok_or(ErrorCaso::Lleno)?;
        casos.remove(&antiguo);
    }
    casos.insert(paquete.clone(), caso.clone());
    almacen.guardar(&casos)?;
    Ok(caso)
}

fn evidencia(app: &InformeApp, fecha: Fecha) -> Evidencia {
    let visto = app.visto.as_ref();
    let resultado = &app.resultado;
    Evidencia {
        fecha,
        version_codigo: visto.and_then(|v| v.version_codigo),
        certificados: visto.and_then(|v| v.certificados.clone()),
        instalador: visto.and_then(|v| v.instalador.clone()),
        origen: app.origen,
        reglas: resultado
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
        if caso.progreso().paso != Paso::Comprobar || presencia == Valor::Ausente {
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
