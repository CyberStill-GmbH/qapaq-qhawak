//! Formato en reposo de los casos de respuesta. Solo se acepta la forma canónica que escribe el motor.

use std::collections::BTreeSet;

use dominio::{
    Camino, Caso, Cierre, Evidencia, Fecha, IdRegla, Observado, Origen, Paquete, Paso, Progreso,
    ReferenciaRegla, Ruta,
};
use serde::{Deserialize, Serialize};

use super::accesos::{AccesosJson, certificados_a_json, certificados_de_json};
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
    declarados: AccesosJson,
    concedidos: AccesosJson,
    reglas: Vec<ReglaJson>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct VistoJson {
    version_codigo: Option<u64>,
    certificados_sha256: Option<Vec<String>>,
    declarados: AccesosJson,
    concedidos: AccesosJson,
    reglas: Vec<ReglaJson>,
    detras: Vec<String>,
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
    visto: VistoJson,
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

fn reglas_a_json(reglas: &BTreeSet<ReferenciaRegla>) -> Vec<ReglaJson> {
    let a_json = |r: &ReferenciaRegla| ReglaJson {
        id: r.id.texto().to_owned(),
        version: r.version,
    };
    reglas.iter().map(a_json).collect()
}

fn reglas_de_json(reglas: Vec<ReglaJson>) -> Result<BTreeSet<ReferenciaRegla>, ErrorContrato> {
    if reglas.is_empty() || reglas.len() > limites::REGLAS_POR_CASO {
        return Err(ErrorContrato::FueraDeLimite("reglas"));
    }
    let de_json = |r: ReglaJson| {
        Ok(ReferenciaRegla {
            id: IdRegla::nuevo(&r.id)?,
            version: r.version,
        })
    };
    reglas.into_iter().map(de_json).collect()
}

fn caso_a_json(caso: &Caso) -> CasoJson {
    let (p, e, v) = (caso.progreso(), caso.evidencia(), caso.visto());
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
            certificados_sha256: certificados_a_json(e.certificados.as_ref()),
            instalador: e.instalador.as_ref().map(|p| p.texto().to_owned()),
            origen: e.origen.nombre().to_owned(),
            declarados: AccesosJson::nuevo(&e.permisos, |p| p.declarado),
            concedidos: AccesosJson::nuevo(&e.permisos, |p| p.concedido),
            reglas: reglas_a_json(&e.reglas),
        },
        visto: VistoJson {
            version_codigo: v.version_codigo,
            certificados_sha256: certificados_a_json(v.certificados.as_ref()),
            declarados: AccesosJson::nuevo(&v.permisos, |p| p.declarado),
            concedidos: AccesosJson::nuevo(&v.permisos, |p| p.concedido),
            reglas: reglas_a_json(&v.reglas),
            detras: v.detras.iter().map(|id| id.texto().to_owned()).collect(),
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
    let (e, v) = (json.evidencia, json.visto);
    if v.detras.len() > limites::REGLAS_POR_CASO {
        return Err(ErrorContrato::FueraDeLimite("detras"));
    }
    let evidencia = Evidencia {
        fecha: Fecha::desde_texto(&e.fecha)?,
        version_codigo: e.version_codigo,
        certificados: certificados_de_json(e.certificados_sha256)?,
        instalador: e.instalador.map(|t| Paquete::nuevo(&t)).transpose()?,
        origen: Origen::desde_nombre(&e.origen).ok_or(campo("origen"))?,
        permisos: AccesosJson::leer(&e.declarados, &e.concedidos)?,
        reglas: reglas_de_json(e.reglas)?,
    };
    let visto = Observado {
        version_codigo: v.version_codigo,
        certificados: certificados_de_json(v.certificados_sha256)?,
        permisos: AccesosJson::leer(&v.declarados, &v.concedidos)?,
        reglas: reglas_de_json(v.reglas)?,
        detras: v
            .detras
            .iter()
            .map(|id| IdRegla::nuevo(id))
            .collect::<Result<_, _>>()?,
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
    let app = Paquete::nuevo(&json.paquete)?;
    Caso::restaurar(app, fechas, (evidencia, visto), progreso).ok_or(campo("hechos"))
}
