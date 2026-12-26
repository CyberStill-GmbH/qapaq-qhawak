//! PaqueteReglas de reglas: una línea JSON con la cabecera, las reglas y los indicadores, uno detrás de otro.
//!
//! Aquí se decide de quién se fía el motor. Nada de lo que hay dentro se analiza antes de comprobar su origen.

use aplicacion::{ErrorPaquete, PaqueteReglas};
use dominio::{Fecha, HuellaSha256};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::limites;

/// Versión del formato del paquete.
const FORMATO: u64 = 1;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cabecera {
    formato: u64,
    version: u64,
    emitido: String,
    vence: String,
    bytes_reglas: usize,
    bytes_indicadores: usize,
}

#[derive(Deserialize)]
struct SoloFormato {
    formato: u64,
}

/// SHA-256 de unos bytes.
pub fn huella(bytes: &[u8]) -> HuellaSha256 {
    HuellaSha256::desde_bytes(Sha256::digest(bytes).into())
}

/// Escribe un paquete. El mismo contenido produce siempre los mismos bytes.
pub fn escribir_paquete(paquete: &PaqueteReglas) -> Result<Vec<u8>, ErrorPaquete> {
    if paquete.version == 0 || paquete.vence < paquete.emitido {
        return Err(ErrorPaquete::Estructura);
    }
    let cabecera = Cabecera {
        formato: FORMATO,
        version: paquete.version,
        emitido: paquete.emitido.to_string(),
        vence: paquete.vence.to_string(),
        bytes_reglas: paquete.reglas.len(),
        bytes_indicadores: paquete.indicadores.len(),
    };
    let mut bytes = serde_json::to_vec(&cabecera).map_err(|_| ErrorPaquete::Estructura)?;
    bytes.push(b'\n');
    if bytes.len() > limites::CABECERA_BYTES {
        return Err(ErrorPaquete::Estructura);
    }
    bytes.extend_from_slice(&paquete.reglas);
    bytes.extend_from_slice(&paquete.indicadores);
    if bytes.len() > limites::PAQUETE_COMPLETO_BYTES {
        return Err(ErrorPaquete::DemasiadoGrande);
    }
    Ok(bytes)
}

/// Separa las partes. No es pública: quien llama ya comprobó de dónde vienen los bytes.
pub(crate) fn leer_paquete(bytes: &[u8]) -> Result<PaqueteReglas, ErrorPaquete> {
    const MAL: ErrorPaquete = ErrorPaquete::Estructura;
    if bytes.len() > limites::PAQUETE_COMPLETO_BYTES {
        return Err(ErrorPaquete::DemasiadoGrande);
    }
    let inicio = bytes.get(..limites::CABECERA_BYTES).unwrap_or(bytes);
    let fin = inicio.iter().position(|&b| b == b'\n').ok_or(MAL)?;
    let (linea, resto) = bytes.split_at_checked(fin + 1).ok_or(MAL)?;
    let SoloFormato { formato } = serde_json::from_slice(linea).map_err(|_| MAL)?;
    if formato != FORMATO {
        return Err(ErrorPaquete::FormatoDesconocido(formato));
    }
    let cabecera: Cabecera = serde_json::from_slice(linea).map_err(|_| MAL)?;
    let (reglas, indicadores) = resto.split_at_checked(cabecera.bytes_reglas).ok_or(MAL)?;
    let fecha = |texto: &str| Fecha::desde_texto(texto).map_err(|_| MAL);
    let paquete = PaqueteReglas {
        version: cabecera.version,
        emitido: fecha(&cabecera.emitido)?,
        vence: fecha(&cabecera.vence)?,
        reglas: reglas.to_vec(),
        indicadores: indicadores.to_vec(),
    };
    // Comprueba también el tamaño de los indicadores, la versión, las fechas y que la cabecera sea la canónica.
    if escribir_paquete(&paquete)? != bytes {
        return Err(MAL);
    }
    Ok(paquete)
}

/// Abre el paquete que viene con la app. `esperada` es su huella, fijada al compilar la app: cualquier otro archivo se
/// rechaza sin analizarlo.
pub fn abrir_incluido(bytes: &[u8], esperada: HuellaSha256) -> Result<PaqueteReglas, ErrorPaquete> {
    if bytes.len() > limites::PAQUETE_COMPLETO_BYTES {
        return Err(ErrorPaquete::DemasiadoGrande);
    }
    if huella(bytes) != esperada {
        return Err(ErrorPaquete::NoEsElIncluido);
    }
    leer_paquete(bytes)
}

#[cfg(test)]
mod tests {
    use super::{abrir_incluido, escribir_paquete, huella, leer_paquete};
    use aplicacion::{ErrorPaquete, PaqueteReglas};
    use dominio::Fecha;

    fn paquete(version: u64) -> PaqueteReglas {
        let fecha = |texto| Fecha::desde_texto(texto).unwrap();
        PaqueteReglas {
            version,
            emitido: fecha("2026-12-26"),
            vence: fecha("2027-03-26"),
            reglas: b"reglas\n".to_vec(),
            indicadores: b"indicadores\n".to_vec(),
        }
    }

    #[test]
    fn solo_se_abre_el_incluido() {
        let bytes = escribir_paquete(&paquete(3)).unwrap();
        let esperada = huella(&bytes);
        assert_eq!(abrir_incluido(&bytes, esperada).unwrap(), paquete(3));

        // Bien formado y más nuevo, pero de fuera.
        let externo = escribir_paquete(&paquete(4)).unwrap();
        let rechazo = Err(ErrorPaquete::NoEsElIncluido);
        assert_eq!(abrir_incluido(&externo, esperada), rechazo);
        // Cualquier cambio de un byte, y las formas cortadas o alargadas.
        for i in 0..bytes.len() {
            let mut alterado = bytes.clone();
            alterado[i] ^= 1;
            assert_eq!(abrir_incluido(&alterado, esperada), rechazo);
            assert_eq!(abrir_incluido(&bytes[..i], esperada), rechazo);
        }
        let largo = [bytes.as_slice(), b"\n"].concat();
        assert_eq!(abrir_incluido(&largo, esperada), rechazo);
    }

    #[test]
    fn la_cabecera_es_estricta() {
        let bytes = escribir_paquete(&paquete(3)).unwrap();
        let texto = String::from_utf8(bytes).unwrap();
        let mal = Err(ErrorPaquete::Estructura);
        for (antes, despues) in [
            ("\"version\":3", "\"version\":0"),
            ("\"version\":3", "\"version\": 3"),
            ("\"version\":3", "\"version\":3,\"extra\":1"),
            ("2027-03-26", "2026-12-25"),
            ("2027-03-26", "2027-02-30"),
            ("\"bytes_reglas\":7", "\"bytes_reglas\":8"),
            ("\"bytes_reglas\":7", "\"bytes_reglas\":700"),
            ("\"bytes_indicadores\":12", "\"bytes_indicadores\":11"),
            ("}\n", "}"),
        ] {
            assert!(texto.contains(antes));
            let alterado = texto.replacen(antes, despues, 1);
            assert_eq!(leer_paquete(alterado.as_bytes()), mal, "{despues}");
        }
        let otro = texto.replacen("\"formato\":1", "\"formato\":2", 1);
        assert_eq!(
            leer_paquete(otro.as_bytes()),
            Err(ErrorPaquete::FormatoDesconocido(2))
        );
    }
}
