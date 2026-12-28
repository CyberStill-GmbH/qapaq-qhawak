//! Detalle opcional de accesibilidad y NFC que envía el recolector.

use std::collections::BTreeSet;

use dominio::{
    CapacidadServicio, CategoriaNfc, ConfiguracionServicio, DetalleAccesibilidad, DetalleAccesos,
    DetalleNfc, EventoServicio, Lectura, Objetivo, Paquete, ServicioAccesibilidad, Valor,
};
use serde::Deserialize;

use super::{ErrorContrato, LecturaJson, limites, motivo_externo, sin_null};

const SERVICIOS: &str = "accesibilidad_servicios";
const NFC: &str = "nfc_detalle";

/// Estado sin dato.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ValorJson {
    estado: String,
    #[serde(default, deserialize_with = "sin_null")]
    motivo: Option<String>,
}

impl ValorJson {
    fn leer(self, campo: &'static str) -> Result<Valor, ErrorContrato> {
        valor(&self.estado, self.motivo.as_deref(), campo)
    }
}

pub(super) fn valor(
    estado: &str,
    motivo: Option<&str>,
    campo: &'static str,
) -> Result<Valor, ErrorContrato> {
    match (estado, motivo) {
        ("presente", None) => Ok(Lectura::Presente(())),
        ("ausente", None) => Ok(Lectura::Ausente),
        ("no_comprobable", Some(motivo)) => motivo_externo(motivo),
        _ => Err(ErrorContrato::CampoInvalido(campo)),
    }
}

#[derive(Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case", deny_unknown_fields)]
enum ObjetivoJson {
    // Con llaves: así serde rechaza los campos de más.
    Todas {},
    Concretas {
        total: u32,
        instaladas: LecturaJson<u32>,
        paquetes: LecturaJson<Vec<String>>,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfiguracionJson {
    capacidades: Vec<String>,
    eventos: Vec<String>,
    objetivo: LecturaJson<ObjetivoJson>,
    herramienta: ValorJson,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ServicioJson {
    autorizado: ValorJson,
    manifiesto: LecturaJson<ConfiguracionJson>,
    enlazada: LecturaJson<ConfiguracionJson>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ServiciosJson {
    servicios: Vec<ServicioJson>,
    omitidos: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct NfcJson {
    permiso: ValorJson,
    categorias: LecturaJson<Vec<String>>,
    elegida_para_pagar: ValorJson,
}

/// Lee el detalle. Lo que no llega no se comprobó.
pub(super) fn leer(
    servicios: Option<LecturaJson<ServiciosJson>>,
    nfc: Option<NfcJson>,
) -> Result<DetalleAccesos, ErrorContrato> {
    let mut detalle = DetalleAccesos::default();
    if let Some(json) = servicios {
        detalle.accesibilidad = json.convertir(SERVICIOS, |s| {
            if s.servicios.len() > limites::SERVICIOS {
                return Err(ErrorContrato::FueraDeLimite(SERVICIOS));
            }
            let mut servicios: Vec<_> = (s.servicios.into_iter())
                .map(servicio)
                .collect::<Result<_, _>>()?;
            // El orden de llegada no importa: así el informe no depende de él.
            servicios.sort();
            Ok(DetalleAccesibilidad {
                servicios,
                omitidos: s.omitidos,
            })
        })?;
    }
    if let Some(json) = nfc {
        detalle.nfc = DetalleNfc {
            permiso: json.permiso.leer(NFC)?,
            categorias: json
                .categorias
                .convertir(NFC, |c| conjunto(&c, CategoriaNfc::desde_nombre, NFC))?,
            elegida_para_pagar: json.elegida_para_pagar.leer(NFC)?,
        };
    }
    Ok(detalle)
}

fn servicio(json: ServicioJson) -> Result<ServicioAccesibilidad, ErrorContrato> {
    Ok(ServicioAccesibilidad {
        autorizado: json.autorizado.leer(SERVICIOS)?,
        manifiesto: siempre(json.manifiesto.convertir(SERVICIOS, configuracion)?)?,
        enlazada: json.enlazada.convertir(SERVICIOS, configuracion)?,
    })
}

/// Un dato que siempre existe: si no se leyó, es una duda y no una ausencia.
fn siempre<T>(lectura: Lectura<T>) -> Result<Lectura<T>, ErrorContrato> {
    match lectura {
        Lectura::Ausente => Err(ErrorContrato::CampoInvalido(SERVICIOS)),
        otra => Ok(otra),
    }
}

fn configuracion(json: ConfiguracionJson) -> Result<ConfiguracionServicio, ErrorContrato> {
    Ok(ConfiguracionServicio {
        capacidades: conjunto(
            &json.capacidades,
            CapacidadServicio::desde_nombre,
            SERVICIOS,
        )?,
        eventos: conjunto(&json.eventos, EventoServicio::desde_nombre, SERVICIOS)?,
        objetivo: siempre(json.objetivo.convertir(SERVICIOS, objetivo)?)?,
        herramienta: json.herramienta.leer(SERVICIOS)?,
    })
}

fn objetivo(json: ObjetivoJson) -> Result<Objetivo, ErrorContrato> {
    let ObjetivoJson::Concretas {
        total,
        instaladas,
        paquetes,
    } = json
    else {
        return Ok(Objetivo::Todas);
    };
    let instaladas = siempre(instaladas.convertir(SERVICIOS, Ok)?)?;
    let paquetes = siempre(paquetes.convertir(SERVICIOS, |p| {
        if p.len() > limites::OBJETIVOS {
            return Err(ErrorContrato::FueraDeLimite(SERVICIOS));
        }
        let leidos = (p.iter().map(|t| Paquete::nuevo(t))).collect::<Result<BTreeSet<_>, _>>()?;
        if leidos.len() != p.len() {
            return Err(ErrorContrato::Repetido(SERVICIOS));
        }
        Ok(leidos)
    })?)?;
    let cuadra = instaladas.dato().is_none_or(|n| *n <= total)
        && (paquetes.dato()).is_none_or(|p| u32::try_from(p.len()) == Ok(total));
    if !cuadra {
        return Err(ErrorContrato::CampoInvalido(SERVICIOS));
    }
    Ok(Objetivo::Concretas {
        total,
        instaladas,
        paquetes,
    })
}

fn conjunto<T: Ord>(
    nombres: &[String],
    leer: fn(&str) -> Option<T>,
    campo: &'static str,
) -> Result<BTreeSet<T>, ErrorContrato> {
    let leidos: Option<BTreeSet<T>> = nombres.iter().map(|n| leer(n)).collect();
    match leidos {
        None => Err(ErrorContrato::CampoInvalido(campo)),
        Some(c) if c.len() != nombres.len() => Err(ErrorContrato::Repetido(campo)),
        Some(c) => Ok(c),
    }
}
