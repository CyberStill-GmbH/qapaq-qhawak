//! Formato en reposo de los casos de respuesta. Solo se acepta la forma canónica que escribe el motor.

use std::collections::BTreeSet;

use dominio::{
    Camino, Caso, Cierre, Evidencia, Fecha, Huella, IdRegla, Origen, Paquete, Paso, Progreso,
    ReferenciaRegla, Ruta,
};
use serde::{Deserialize, Serialize};

use super::{ErrorContrato, VERSION, escribir_documento, leer_documento, limites};
use crate::respuesta::{Casos, MAXIMO_CASOS};

const TIPO: &str = "casos_respuesta";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReglaJson {
    id: String,
    version: u32,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EvidenciaJson {
    fecha: String,
    version_codigo: Option<u64>,
    certificados_sha256: Option<Vec<String>>,
    instalador: Option<String>,
    origen: String,
    reglas: Vec<ReglaJson>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CasoJson {
    paquete: String,
    abierto: String,
    actualizado: String,
    ruta: String,
    troyano: bool,
    hechos: Vec<String>,
    cierre: Option<String>,
    retirada: bool,
    accesos_sin_comprobar: bool,
    intentos: u8,
    evidencia: EvidenciaJson,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CasosJson {
    contrato: u64,
    tipo: String,
    casos: Vec<CasoJson>,
}

/// Escribe los casos en su forma canónica.
pub fn escribir_casos(casos: &Casos) -> Result<Vec<u8>, ErrorContrato> {
    if casos.len() > MAXIMO_CASOS {
        return Err(ErrorContrato::FueraDeLimite("casos"));
    }
    let bytes = escribir_documento(&CasosJson {
        contrato: VERSION,
        tipo: TIPO.to_owned(),
        casos: casos.values().map(caso_a_json).collect(),
    })?;
    if bytes.len() > limites::CASOS_BYTES {
        return Err(ErrorContrato::DemasiadoGrande(limites::CASOS_BYTES));
    }
    Ok(bytes)
}

fn caso_a_json(caso: &Caso) -> CasoJson {
    let (p, e) = (caso.progreso(), caso.evidencia());
    CasoJson {
        paquete: caso.paquete.texto().to_owned(),
        abierto: caso.abierto.to_string(),
        actualizado: caso.actualizado.to_string(),
        ruta: p.camino.ruta().nombre().to_owned(),
        troyano: p.camino.troyano(),
        hechos: p.hechos.iter().map(|h| h.nombre().to_owned()).collect(),
        cierre: p.cierre.map(|c| c.nombre().to_owned()),
        retirada: p.retirada,
        accesos_sin_comprobar: p.accesos_sin_comprobar,
        intentos: p.intentos,
        evidencia: EvidenciaJson {
            fecha: e.fecha.to_string(),
            version_codigo: e.version_codigo,
            certificados_sha256: e
                .certificados
                .as_ref()
                .map(|c| c.iter().map(ToString::to_string).collect()),
            instalador: e.instalador.as_ref().map(|p| p.texto().to_owned()),
            origen: e.origen.nombre().to_owned(),
            reglas: e
                .reglas
                .iter()
                .map(|r| ReglaJson {
                    id: r.id.texto().to_owned(),
                    version: r.version,
                })
                .collect(),
        },
    }
}

/// Lee los casos. Igual que con la línea base, [`ErrorContrato::VersionDesconocida`] es una lectura fallida y cualquier
/// otro error significa que están dañados.
pub fn leer_casos(bytes: &[u8]) -> Result<Casos, ErrorContrato> {
    let json: CasosJson = leer_documento(bytes, TIPO, limites::CASOS_BYTES)?;
    if json.casos.len() > MAXIMO_CASOS {
        return Err(ErrorContrato::FueraDeLimite("casos"));
    }
    let mut casos = Casos::new();
    for caso in json.casos {
        let caso = caso_de_json(caso)?;
        if casos.insert(caso.paquete.clone(), caso).is_some() {
            return Err(ErrorContrato::Repetido("casos"));
        }
    }
    if escribir_casos(&casos)? != bytes {
        return Err(ErrorContrato::NoCanonico);
    }
    Ok(casos)
}

fn caso_de_json(json: CasoJson) -> Result<Caso, ErrorContrato> {
    let campo = ErrorContrato::CampoInvalido;
    let e = json.evidencia;
    let certificados = e
        .certificados_sha256
        .map(|textos| {
            if textos.is_empty() || textos.len() > limites::CERTIFICADOS {
                return Err(ErrorContrato::FueraDeLimite("certificados_sha256"));
            }
            Ok(textos
                .iter()
                .map(|t| Huella::desde_hex(t))
                .collect::<Result<BTreeSet<_>, _>>()?)
        })
        .transpose()?;
    if e.reglas.is_empty() || e.reglas.len() > limites::REGLAS_POR_CASO {
        return Err(ErrorContrato::FueraDeLimite("reglas"));
    }
    let reglas = e.reglas.into_iter().map(|r| {
        Ok(ReferenciaRegla {
            id: IdRegla::nuevo(&r.id)?,
            version: r.version,
        })
    });
    let evidencia = Evidencia {
        fecha: Fecha::desde_texto(&e.fecha)?,
        version_codigo: e.version_codigo,
        certificados,
        instalador: e.instalador.map(|t| Paquete::nuevo(&t)).transpose()?,
        origen: Origen::desde_nombre(&e.origen).ok_or(campo("origen"))?,
        reglas: reglas.collect::<Result<_, ErrorContrato>>()?,
    };
    let progreso = Progreso {
        camino: Camino::nuevo(
            Ruta::desde_nombre(&json.ruta).ok_or(campo("ruta"))?,
            json.troyano,
        ),
        hechos: json
            .hechos
            .iter()
            .map(|t| Paso::desde_nombre(t).ok_or(campo("hechos")))
            .collect::<Result<_, _>>()?,
        cierre: json
            .cierre
            .map(|t| Cierre::desde_nombre(&t).ok_or(campo("cierre")))
            .transpose()?,
        retirada: json.retirada,
        accesos_sin_comprobar: json.accesos_sin_comprobar,
        intentos: json.intentos,
    };
    let fechas = (
        Fecha::desde_texto(&json.abierto)?,
        Fecha::desde_texto(&json.actualizado)?,
    );
    Caso::restaurar(Paquete::nuevo(&json.paquete)?, fechas, evidencia, progreso)
        .ok_or(campo("hechos"))
}
