//! Paquete compilado: JSON con una única representación posible.

use std::collections::BTreeSet;

use aplicacion::CatalogoIndicadores;
use dominio::{Huella, Paquete};
use serde::{Deserialize, Serialize};

use crate::error::{ErrorIndicador, ErrorIndicadores};
use crate::indicadores::{Familia, Indicadores, Tienda, Tipo};
use crate::limites;

/// Versión del formato compilado.
pub const FORMATO: u64 = 2;

#[derive(Deserialize)]
struct Cabecera {
    formato: u64,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct FamiliaTexto {
    tipo: String,
    paquetes: Vec<String>,
    certificados_sha1: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TiendaTexto {
    paquete: String,
    certificados_sha256: Vec<String>,
    admite_app_del_sistema: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PaqueteTexto {
    formato: u64,
    version: u64,
    atribucion: String,
    familias: Vec<FamiliaTexto>,
    tiendas: Vec<TiendaTexto>,
}

/// Escribe el paquete. Los mismos indicadores producen siempre los mismos bytes.
pub fn escribir_indicadores(indicadores: &Indicadores) -> Result<Vec<u8>, ErrorIndicadores> {
    let familias = indicadores.familias().iter().map(|f| FamiliaTexto {
        tipo: f.tipo.nombre().to_owned(),
        paquetes: f.paquetes.iter().map(|p| p.texto().to_owned()).collect(),
        certificados_sha1: f.certificados.iter().map(ToString::to_string).collect(),
    });
    let tiendas = indicadores.tiendas().iter().map(|t| TiendaTexto {
        paquete: t.paquete.texto().to_owned(),
        certificados_sha256: t.certificados.iter().map(ToString::to_string).collect(),
        admite_app_del_sistema: t.admite_app_del_sistema,
    });
    let texto = PaqueteTexto {
        formato: FORMATO,
        version: indicadores.version(),
        atribucion: indicadores.atribucion().to_owned(),
        familias: familias.collect(),
        tiendas: tiendas.collect(),
    };
    let mut bytes = serde_json::to_vec(&texto).map_err(|_| ErrorIndicadores::Escritura)?;
    bytes.push(b'\n');
    if bytes.len() > limites::PAQUETE_BYTES {
        return Err(ErrorIndicadores::DemasiadoGrande);
    }
    Ok(bytes)
}

/// Lee un paquete sin confiar en que lo produjo el compilador: repite todas las validaciones.
///
/// Comprueba la forma, no el origen: la app debe usar `motor::abrir`.
pub fn leer_indicadores(bytes: &[u8]) -> Result<Indicadores, ErrorIndicadores> {
    if bytes.len() > limites::PAQUETE_BYTES {
        return Err(ErrorIndicadores::DemasiadoGrande);
    }
    let cabecera: Cabecera =
        serde_json::from_slice(bytes).map_err(|_| ErrorIndicadores::Estructura)?;
    if cabecera.formato != FORMATO {
        return Err(ErrorIndicadores::FormatoDesconocido(cabecera.formato));
    }
    let texto: PaqueteTexto =
        serde_json::from_slice(bytes).map_err(|_| ErrorIndicadores::Estructura)?;
    let familias = texto.familias.iter().map(|f| {
        Ok(Familia {
            tipo: Tipo::desde_nombre(&f.tipo).ok_or(ErrorIndicador::Campo("tipo"))?,
            paquetes: f
                .paquetes
                .iter()
                .map(|p| paquete(p))
                .collect::<Result<_, _>>()?,
            certificados: huellas(&f.certificados_sha1)?,
        })
    });
    let tiendas = texto.tiendas.iter().map(|t| {
        Ok(Tienda {
            paquete: paquete(&t.paquete)?,
            certificados: huellas(&t.certificados_sha256)?,
            admite_app_del_sistema: t.admite_app_del_sistema,
        })
    });
    let familias = familias.collect::<Result<_, ErrorIndicador>>()?;
    let tiendas = tiendas.collect::<Result<_, ErrorIndicador>>()?;
    let indicadores = Indicadores::nuevo(texto.version, texto.atribucion, familias, tiendas)?;
    // También rechaza elementos repetidos, que los conjuntos absorben.
    if escribir_indicadores(&indicadores)? != bytes {
        return Err(ErrorIndicadores::NoCanonico);
    }
    Ok(indicadores)
}

fn paquete(texto: &str) -> Result<Paquete, ErrorIndicador> {
    Paquete::de_catalogo(texto).map_err(|_| ErrorIndicador::Campo("paquete"))
}

fn huellas<const N: usize>(textos: &[String]) -> Result<BTreeSet<Huella<N>>, ErrorIndicador> {
    textos
        .iter()
        .map(|t| Huella::desde_hex(t).map_err(|_| ErrorIndicador::Campo("certificado")))
        .collect()
}
