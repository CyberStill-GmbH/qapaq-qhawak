//! Formato en reposo de la línea base. Solo se acepta la forma canónica que escribe el motor.

use std::collections::BTreeMap;

use dominio::{
    AccesoVisto, Capacidad, Cronologia, Fecha, IniciadorVisto, Iniciadores, Instante, Intervalo,
    LineaBase, Origen, OrigenVisto, Paquete, RegistroApp, SinAvisos,
};
use serde::{Deserialize, Serialize};

use super::accesos::{AccesosJson, certificados_a_json, certificados_de_json};
use super::{ErrorContrato, VERSION, escribir_documento, leer_documento, limites};
use crate::MAXIMO_APPS;

const TIPO: &str = "linea_base";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct OrigenJson {
    origen: String,
    certificados_sha256: Option<Vec<String>>,
    fecha: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct IniciadorJson {
    paquete: String,
    certificados_sha256: Option<Vec<String>>,
    del_sistema: Option<bool>,
    visto: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct IniciadoresJson {
    /// De la app, no de quien la instaló.
    certificados_sha256: Option<Vec<String>>,
    primero: IniciadorJson,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ultimo: Option<IniciadorJson>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RegistroJson {
    paquete: String,
    version_codigo: Option<u64>,
    certificados_sha256: Option<Vec<String>>,
    instalador: Option<String>,
    /// Ausente si nunca se confirmó, y en las líneas base anteriores a este campo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    origen: Option<OrigenJson>,
    /// Ausente si nunca se vio, y en las líneas base anteriores a este campo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    iniciadores: Option<IniciadoresJson>,
    declarados: AccesosJson,
    concedidos: AccesosJson,
    ultima_revision: String,
    /// Ausente si no se anotó ninguna hora, y en las líneas base anteriores a este campo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cronologia: Option<CronologiaJson>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AccesoVistoJson {
    acceso: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sin: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    con: Option<i64>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct IntervaloJson {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    no_antes: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    no_despues: Option<i64>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SinAvisosJson {
    revision: i64,
    version_reglas: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cambiaron_las_reglas: Option<bool>,
    accesos: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CronologiaJson {
    accesos: Vec<AccesoVistoJson>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    version: Option<IntervaloJson>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sin_avisos: Option<SinAvisosJson>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    instalacion_falsa: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    con_icono: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    vista: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    instalada: Option<i64>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    dudosa: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    certificados_sha256: Option<Vec<String>>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LineaBaseJson {
    contrato: u64,
    tipo: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    revision: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    inventario: Option<i64>,
    apps: Vec<RegistroJson>,
}

/// Escribe la línea base en su forma canónica.
pub fn escribir_linea_base(base: &LineaBase) -> Result<Vec<u8>, ErrorContrato> {
    if base.apps.len() > MAXIMO_APPS {
        return Err(ErrorContrato::FueraDeLimite("apps"));
    }
    let apps = base.apps.iter().map(|(paquete, r)| RegistroJson {
        paquete: paquete.texto().to_owned(),
        version_codigo: r.version_codigo,
        certificados_sha256: certificados_a_json(r.certificados.as_ref()),
        instalador: r.instalador.as_ref().map(|p| p.texto().to_owned()),
        origen: r.origen.as_ref().map(|o| OrigenJson {
            origen: o.origen.nombre().to_owned(),
            certificados_sha256: certificados_a_json(o.certificados.as_ref()),
            fecha: o.fecha.to_string(),
        }),
        iniciadores: r.iniciadores.as_ref().map(|i| IniciadoresJson {
            certificados_sha256: certificados_a_json(i.certificados.as_ref()),
            primero: iniciador_a_json(&i.primero),
            ultimo: i.ultimo.as_ref().map(iniciador_a_json),
        }),
        declarados: AccesosJson::nuevo(&r.permisos, |p| p.declarado),
        concedidos: AccesosJson::nuevo(&r.permisos, |p| p.concedido),
        ultima_revision: r.ultima_revision.to_string(),
        cronologia: cronologia_a_json(&r.cronologia),
    });
    let bytes = escribir_documento(&LineaBaseJson {
        contrato: VERSION,
        tipo: TIPO.to_owned(),
        revision: base.revision.map(Instante::segundos),
        inventario: base.inventario.map(Instante::segundos),
        apps: apps.collect(),
    })?;
    if bytes.len() > limites::LINEA_BASE_BYTES {
        return Err(ErrorContrato::DemasiadoGrande(limites::LINEA_BASE_BYTES));
    }
    Ok(bytes)
}

/// Lee la línea base. [`ErrorContrato::VersionDesconocida`] es una lectura fallida, porque puede ser válida para
/// otra versión de la app. Cualquier otro error significa que está dañada.
pub fn leer_linea_base(bytes: &[u8]) -> Result<LineaBase, ErrorContrato> {
    let json: LineaBaseJson = leer_documento(bytes, TIPO, limites::LINEA_BASE_BYTES)?;
    if json.apps.len() > MAXIMO_APPS {
        return Err(ErrorContrato::FueraDeLimite("apps"));
    }
    let mut base = LineaBase {
        revision: instante(json.revision)?,
        inventario: instante(json.inventario)?,
        ..LineaBase::default()
    };
    for app in json.apps {
        let paquete = Paquete::nuevo(&app.paquete)?;
        let registro = RegistroApp {
            version_codigo: app.version_codigo,
            certificados: certificados_de_json(app.certificados_sha256)?,
            instalador: app
                .instalador
                .map(|texto| Paquete::nuevo(&texto))
                .transpose()?,
            origen: app.origen.map(origen_de_json).transpose()?,
            iniciadores: app.iniciadores.map(iniciadores_de_json).transpose()?,
            permisos: AccesosJson::leer(&app.declarados, &app.concedidos)?,
            ultima_revision: Fecha::desde_texto(&app.ultima_revision)?,
            cronologia: (app.cronologia.map(cronologia_de_json).transpose()?).unwrap_or_default(),
        };
        if base.apps.insert(paquete, registro).is_some() {
            return Err(ErrorContrato::Repetido("apps"));
        }
    }
    if escribir_linea_base(&base)? != bytes {
        return Err(ErrorContrato::NoCanonico);
    }
    Ok(base)
}

fn instante(segundos: Option<i64>) -> Result<Option<Instante>, ErrorContrato> {
    Ok(segundos.map(Instante::nuevo).transpose()?)
}

fn cronologia_a_json(c: &Cronologia) -> Option<CronologiaJson> {
    let segundos = |i: Option<Instante>| i.map(Instante::segundos);
    (*c != Cronologia::default()).then(|| CronologiaJson {
        accesos: (c.accesos.iter())
            .map(|(acceso, visto)| AccesoVistoJson {
                acceso: acceso.nombre().to_owned(),
                sin: segundos(visto.sin),
                con: segundos(visto.con),
            })
            .collect(),
        version: c.version.map(|v| IntervaloJson {
            no_antes: segundos(v.no_antes),
            no_despues: segundos(v.no_despues),
        }),
        sin_avisos: c.sin_avisos.as_ref().map(|s| SinAvisosJson {
            revision: s.revision.segundos(),
            version_reglas: s.version_reglas,
            cambiaron_las_reglas: s.cambiaron_las_reglas,
            accesos: s.accesos.iter().map(|a| a.nombre().to_owned()).collect(),
        }),
        instalacion_falsa: segundos(c.instalacion_falsa),
        con_icono: c.con_icono.map(|f| f.to_string()),
        vista: segundos(c.vista),
        instalada: segundos(c.instalada),
        dudosa: c.dudosa,
        certificados_sha256: certificados_a_json(c.certificados.as_ref()),
    })
}

/// El orden y las repeticiones los descarta después la forma canónica.
fn cronologia_de_json(json: CronologiaJson) -> Result<Cronologia, ErrorContrato> {
    let acceso =
        |t: &str| Capacidad::desde_nombre(t).ok_or(ErrorContrato::CampoInvalido("cronologia"));
    let mut accesos = BTreeMap::new();
    for visto in json.accesos {
        let datos = AccesoVisto {
            sin: instante(visto.sin)?,
            con: instante(visto.con)?,
        };
        accesos.insert(acceso(&visto.acceso)?, datos);
    }
    let version = |v: IntervaloJson| {
        Ok::<_, ErrorContrato>(Intervalo {
            no_antes: instante(v.no_antes)?,
            no_despues: instante(v.no_despues)?,
        })
    };
    let sin_avisos = |s: SinAvisosJson| {
        Ok::<_, ErrorContrato>(SinAvisos {
            revision: Instante::nuevo(s.revision)?,
            version_reglas: s.version_reglas,
            cambiaron_las_reglas: s.cambiaron_las_reglas,
            accesos: s
                .accesos
                .iter()
                .map(|a| acceso(a))
                .collect::<Result<_, _>>()?,
        })
    };
    Ok(Cronologia {
        accesos,
        version: json.version.map(version).transpose()?,
        sin_avisos: json.sin_avisos.map(sin_avisos).transpose()?,
        instalacion_falsa: instante(json.instalacion_falsa)?,
        con_icono: json.con_icono.map(|f| Fecha::desde_texto(&f)).transpose()?,
        vista: instante(json.vista)?,
        instalada: instante(json.instalada)?,
        dudosa: json.dudosa,
        certificados: certificados_de_json(json.certificados_sha256)?,
    })
}

fn iniciador_a_json(i: &IniciadorVisto) -> IniciadorJson {
    IniciadorJson {
        paquete: i.paquete.texto().to_owned(),
        certificados_sha256: certificados_a_json(i.certificados.as_ref()),
        del_sistema: i.del_sistema,
        visto: i.visto.to_string(),
    }
}

fn iniciadores_de_json(json: IniciadoresJson) -> Result<Iniciadores, ErrorContrato> {
    let leer = |i: IniciadorJson| {
        Ok::<_, ErrorContrato>(IniciadorVisto {
            paquete: Paquete::nuevo(&i.paquete)?,
            certificados: certificados_de_json(i.certificados_sha256)?,
            del_sistema: i.del_sistema,
            visto: Fecha::desde_texto(&i.visto)?,
        })
    };
    Ok(Iniciadores {
        certificados: certificados_de_json(json.certificados_sha256)?,
        primero: leer(json.primero)?,
        ultimo: json.ultimo.map(leer).transpose()?,
    })
}

fn origen_de_json(json: OrigenJson) -> Result<OrigenVisto, ErrorContrato> {
    let origen = Origen::desde_nombre(&json.origen)
        // Uno en duda nunca se guarda.
        .filter(|o| !matches!(o, Origen::Desconocido | Origen::NoComprobable))
        .ok_or(ErrorContrato::CampoInvalido("origen"))?;
    Ok(OrigenVisto {
        origen,
        certificados: certificados_de_json(json.certificados_sha256)?,
        fecha: Fecha::desde_texto(&json.fecha)?,
    })
}
