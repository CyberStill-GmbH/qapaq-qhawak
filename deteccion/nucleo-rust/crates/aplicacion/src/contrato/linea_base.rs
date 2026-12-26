//! Formato en reposo de la línea base. Solo se acepta la forma canónica que escribe el motor.

use std::collections::{BTreeMap, BTreeSet};

use dominio::{Capacidad, Fecha, Huella, LineaBase, Paquete, PermisoGuardado, RegistroApp};
use serde::{Deserialize, Serialize};

use super::{ErrorContrato, VERSION, escribir_documento, leer_documento, limites};
use crate::MAXIMO_APPS;

const TIPO: &str = "linea_base";

/// Accesos comprobados. Los que no figuran en ninguna lista no se pudieron comprobar.
#[derive(Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct AccesosJson {
    si: Vec<String>,
    no: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RegistroJson {
    paquete: String,
    version_codigo: Option<u64>,
    certificados_sha256: Option<Vec<String>>,
    instalador: Option<String>,
    declarados: AccesosJson,
    concedidos: AccesosJson,
    ultima_revision: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LineaBaseJson {
    contrato: u64,
    tipo: String,
    apps: Vec<RegistroJson>,
}

/// Escribe la línea base en su forma canónica.
pub fn escribir_linea_base(base: &LineaBase) -> Result<Vec<u8>, ErrorContrato> {
    if base.apps.len() > MAXIMO_APPS {
        return Err(ErrorContrato::FueraDeLimite("apps"));
    }
    let accesos = |registro: &RegistroApp, leer: fn(&PermisoGuardado) -> Option<bool>| {
        let mut json = AccesosJson::default();
        for (capacidad, permiso) in &registro.permisos {
            match leer(permiso) {
                Some(true) => json.si.push(capacidad.nombre().to_owned()),
                Some(false) => json.no.push(capacidad.nombre().to_owned()),
                None => {}
            }
        }
        json
    };
    let apps = base.apps.iter().map(|(paquete, r)| RegistroJson {
        paquete: paquete.texto().to_owned(),
        version_codigo: r.version_codigo,
        certificados_sha256: r
            .certificados
            .as_ref()
            .map(|c| c.iter().map(ToString::to_string).collect()),
        instalador: r.instalador.as_ref().map(|p| p.texto().to_owned()),
        declarados: accesos(r, |p| p.declarado),
        concedidos: accesos(r, |p| p.concedido),
        ultima_revision: r.ultima_revision.to_string(),
    });
    let bytes = escribir_documento(&LineaBaseJson {
        contrato: VERSION,
        tipo: TIPO.to_owned(),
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
    let mut base = LineaBase::default();
    for app in json.apps {
        let paquete = Paquete::nuevo(&app.paquete)?;
        let certificados = app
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
        let registro = RegistroApp {
            version_codigo: app.version_codigo,
            certificados,
            instalador: app
                .instalador
                .map(|texto| Paquete::nuevo(&texto))
                .transpose()?,
            permisos: permisos(&app.declarados, &app.concedidos)?,
            ultima_revision: Fecha::desde_texto(&app.ultima_revision)?,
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

fn permisos(
    declarados: &AccesosJson,
    concedidos: &AccesosJson,
) -> Result<BTreeMap<Capacidad, PermisoGuardado>, ErrorContrato> {
    let mut permisos: BTreeMap<_, _> = Capacidad::TODOS
        .iter()
        .map(|&c| (c, PermisoGuardado::default()))
        .collect();
    let mut anotar = |nombres: &[String], fijar: fn(&mut PermisoGuardado)| {
        for nombre in nombres {
            let permiso = Capacidad::desde_nombre(nombre)
                .and_then(|c| permisos.get_mut(&c))
                .ok_or(ErrorContrato::CampoInvalido("permisos"))?;
            fijar(permiso);
        }
        Ok::<(), ErrorContrato>(())
    };
    anotar(&declarados.si, |p| p.declarado = Some(true))?;
    anotar(&declarados.no, |p| p.declarado = Some(false))?;
    anotar(&concedidos.si, |p| p.concedido = Some(true))?;
    anotar(&concedidos.no, |p| p.concedido = Some(false))?;
    Ok(permisos)
}
