//! Formato en reposo de la marca del último paquete aceptado.

use dominio::Huella;
use serde::{Deserialize, Serialize};

use super::{ErrorContrato, VERSION, escribir_documento, leer_documento, limites};
use crate::Marca;

const TIPO: &str = "marca_paquete";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MarcaJson {
    contrato: u64,
    tipo: String,
    version: u64,
    clave_sha256: String,
    paquete_sha256: String,
}

/// Escribe la marca en su forma canónica.
pub fn escribir_marca(marca: &Marca) -> Result<Vec<u8>, ErrorContrato> {
    escribir_documento(&MarcaJson {
        contrato: VERSION,
        tipo: TIPO.to_owned(),
        version: marca.version,
        clave_sha256: marca.clave.to_string(),
        paquete_sha256: marca.huella.to_string(),
    })
}

/// Lee la marca.
pub fn leer_marca(bytes: &[u8]) -> Result<Marca, ErrorContrato> {
    let json: MarcaJson = leer_documento(bytes, TIPO, limites::MARCA_BYTES)?;
    let marca = Marca {
        version: json.version,
        clave: Huella::desde_hex(&json.clave_sha256)?,
        huella: Huella::desde_hex(&json.paquete_sha256)?,
    };
    if escribir_marca(&marca)? != bytes {
        return Err(ErrorContrato::NoCanonico);
    }
    Ok(marca)
}
