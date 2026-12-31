//! Accesos y certificados, escritos igual en la línea base y en los casos.

use std::collections::BTreeSet;

use dominio::{Capacidad, Huella, HuellaSha256, PermisoGuardado, Permisos};
use serde::{Deserialize, Serialize};

use super::{ErrorContrato, limites};

/// Accesos comprobados. Los que no figuran en ninguna lista no se pudieron comprobar.
#[derive(Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub(super) struct AccesosJson {
    si: Vec<String>,
    no: Vec<String>,
}

impl AccesosJson {
    pub(super) fn nuevo(permisos: &Permisos, leer: fn(&PermisoGuardado) -> Option<bool>) -> Self {
        let mut json = Self::default();
        for (capacidad, permiso) in permisos {
            match leer(permiso) {
                Some(true) => json.si.push(capacidad.nombre().to_owned()),
                Some(false) => json.no.push(capacidad.nombre().to_owned()),
                None => {}
            }
        }
        json
    }

    pub(super) fn leer(declarados: &Self, concedidos: &Self) -> Result<Permisos, ErrorContrato> {
        let mut permisos: Permisos = Capacidad::TODOS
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
}

pub(super) fn certificados_a_json(
    certificados: Option<&BTreeSet<HuellaSha256>>,
) -> Option<Vec<String>> {
    certificados.map(|c| c.iter().map(ToString::to_string).collect())
}

pub(super) fn certificados_de_json(
    textos: Option<Vec<String>>,
) -> Result<Option<BTreeSet<HuellaSha256>>, ErrorContrato> {
    let Some(textos) = textos else {
        return Ok(None);
    };
    if textos.is_empty() || textos.len() > limites::CERTIFICADOS {
        return Err(ErrorContrato::FueraDeLimite("certificados_sha256"));
    }
    let huellas: Result<_, _> = textos.iter().map(|t| Huella::desde_hex(t)).collect();
    Ok(Some(huellas?))
}
