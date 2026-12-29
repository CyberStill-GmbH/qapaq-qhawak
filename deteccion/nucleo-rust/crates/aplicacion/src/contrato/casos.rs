//! Formato en reposo de los casos de respuesta. Solo se acepta la forma canónica que escribe el motor.

use std::collections::BTreeSet;

use dominio::{
    Camino, Caso, Cierre, Evidencia, Fecha, IdRegla, MotivoBloqueo, Observado, Origen, Paquete,
    Paso, Progreso, ReferenciaRegla, Ruta,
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    anteriores_sha256: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pudo_instalar: bool,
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
    // Los siguientes faltan si valen lo mismo que cuando no existían: un caso antiguo se escribe igual que entonces.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    reconocida: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    conectado: Option<bool>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    del_trabajo: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    guiada: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    sin_temor: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    sistema_sin_saber: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    desactivada: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    avisar_guardado: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    sin_otro_telefono: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bloqueo: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    retirada_sin_comprobar: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    del_sistema: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    acepta_guardar: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    evidencia: Option<EvidenciaJson>,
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
        reconocida: p.reconocida,
        conectado: p.conectado,
        del_trabajo: p.del_trabajo,
        guiada: p.guiada,
        sin_temor: p.sin_temor,
        sistema_sin_saber: p.sistema_sin_saber,
        desactivada: p.desactivada,
        avisar_guardado: p.avisar_guardado,
        sin_otro_telefono: p.sin_otro_telefono,
        bloqueo: p.bloqueo.map(|b| b.nombre().to_owned()),
        retirada_sin_comprobar: p.retirada_sin_comprobar,
        del_sistema: p.del_sistema,
        acepta_guardar: p.acepta_guardar,
        evidencia: e.map(|e| EvidenciaJson {
            fecha: e.fecha.to_string(),
            version_codigo: e.version_codigo,
            certificados_sha256: certificados_a_json(e.certificados.as_ref()),
            instalador: e.instalador.as_ref().map(|p| p.texto().to_owned()),
            origen: e.origen.nombre().to_owned(),
            declarados: AccesosJson::nuevo(&e.permisos, |p| p.declarado),
            concedidos: AccesosJson::nuevo(&e.permisos, |p| p.concedido),
            reglas: reglas_a_json(&e.reglas),
        }),
        visto: VistoJson {
            version_codigo: v.version_codigo,
            certificados_sha256: certificados_a_json(v.certificados.as_ref()),
            declarados: AccesosJson::nuevo(&v.permisos, |p| p.declarado),
            concedidos: AccesosJson::nuevo(&v.permisos, |p| p.concedido),
            reglas: reglas_a_json(&v.reglas),
            detras: v.detras.iter().map(|id| id.texto().to_owned()).collect(),
            anteriores_sha256: v.anteriores.iter().map(ToString::to_string).collect(),
            pudo_instalar: v.pudo_instalar,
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

fn evidencia_de_json(e: EvidenciaJson) -> Result<Evidencia, ErrorContrato> {
    Ok(Evidencia {
        fecha: Fecha::desde_texto(&e.fecha)?,
        version_codigo: e.version_codigo,
        certificados: certificados_de_json(e.certificados_sha256)?,
        instalador: e.instalador.map(|t| Paquete::nuevo(&t)).transpose()?,
        origen: Origen::desde_nombre(&e.origen).ok_or(ErrorContrato::CampoInvalido("origen"))?,
        permisos: AccesosJson::leer(&e.declarados, &e.concedidos)?,
        reglas: reglas_de_json(e.reglas)?,
    })
}

fn caso_de_json(json: CasoJson) -> Result<Caso, ErrorContrato> {
    let campo = ErrorContrato::CampoInvalido;
    let (e, v) = (json.evidencia, json.visto);
    if v.detras.len() > limites::REGLAS_POR_CASO {
        return Err(ErrorContrato::FueraDeLimite("detras"));
    }
    let evidencia = e.map(evidencia_de_json).transpose()?;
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
        anteriores: if v.anteriores_sha256.is_empty() {
            BTreeSet::new()
        } else {
            certificados_de_json(Some(v.anteriores_sha256))?.unwrap_or_default()
        },
        pudo_instalar: v.pudo_instalar,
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
        reconocida: json.reconocida,
        conectado: json.conectado,
        del_trabajo: json.del_trabajo,
        guiada: json.guiada,
        sin_temor: json.sin_temor,
        sistema_sin_saber: json.sistema_sin_saber,
        desactivada: json.desactivada,
        avisar_guardado: json.avisar_guardado,
        sin_otro_telefono: json.sin_otro_telefono,
        bloqueo: (json.bloqueo)
            .map(|t| MotivoBloqueo::desde_nombre(&t).ok_or(campo("bloqueo")))
            .transpose()?,
        retirada_sin_comprobar: json.retirada_sin_comprobar,
        del_sistema: json.del_sistema,
        acepta_guardar: json.acepta_guardar,
    };
    let fechas = (
        Fecha::desde_texto(&json.abierto)?,
        Fecha::desde_texto(&json.actualizado)?,
    );
    let app = Paquete::nuevo(&json.paquete)?;
    Caso::restaurar(app, fechas, (evidencia, visto), progreso).ok_or(campo("hechos"))
}
