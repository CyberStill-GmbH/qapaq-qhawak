//! Firma Ed25519 de los paquetes recibidos después de instalar la app.
//!
//! Formato: `QHAWAKP1`, huella de la clave pública (32 bytes), firma (64) y el paquete tal cual. La firma cubre un
//! prefijo propio y el paquete, para que no sirva en otro protocolo ni al revés. Aquí no hay claves privadas: se firma
//! fuera, sobre [`mensaje`], y [`sellar`] comprueba el resultado antes de publicarlo.

use aplicacion::{ErrorPaquete, PaqueteFirmado, PaqueteReglas, VerificadorPaquetes};
use dominio::HuellaSha256;
use ed25519_dalek::{Signature, VerifyingKey};

use crate::limites;
use crate::paquete::{abrir_incluido, huella, leer_paquete};

const MAGIA: &[u8; 8] = b"QHAWAKP1";
const CONTEXTO: &[u8] = b"qhawak/paquete/v1\0";

/// Claves de la app publicada. Mientras esté vacía, no se acepta ningún paquete que no venga con la app. Cómo crear la
/// primera está en `docs/claves-de-reglas.md`.
pub const CLAVES_DE_PRODUCCION: &[Clave] = &[];

/// Clave pública de confianza.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clave {
    /// Clave pública Ed25519.
    pub publica: [u8; 32],
    /// Última versión de paquete que puede firmar. `None` si es la clave en uso.
    pub hasta_version: Option<u64>,
}

struct Confiada {
    id: HuellaSha256,
    publica: VerifyingKey,
    hasta_version: Option<u64>,
}

/// Claves que acepta la app, de la nueva a las que se retiran.
pub struct ClavesDeConfianza(Vec<Confiada>);

impl ClavesDeConfianza {
    /// `None` si alguna no es una clave válida, es débil o está repetida.
    pub fn nuevas(claves: &[Clave]) -> Option<Self> {
        let mut aceptadas: Vec<Confiada> = Vec::with_capacity(claves.len());
        for clave in claves {
            let id = huella(&clave.publica);
            let publica = VerifyingKey::from_bytes(&clave.publica).ok()?;
            if publica.is_weak() || aceptadas.iter().any(|a| a.id == id) {
                return None;
            }
            aceptadas.push(Confiada {
                id,
                publica,
                hasta_version: clave.hasta_version,
            });
        }
        Some(Self(aceptadas))
    }

    fn buscar(&self, id: HuellaSha256) -> Option<&Confiada> {
        self.0.iter().find(|c| c.id == id)
    }
}

/// El paquete sin su firma, sin comprobarla. Si no la tiene, tal cual.
pub(crate) fn cuerpo_de(bytes: &[u8]) -> &[u8] {
    bytes
        .strip_prefix(MAGIA)
        .and_then(|resto| resto.get(32 + 64..))
        .unwrap_or(bytes)
}

/// Bytes exactos que hay que firmar.
pub fn mensaje(cuerpo: &[u8]) -> Vec<u8> {
    [CONTEXTO, cuerpo].concat()
}

/// Une un paquete con su firma, si es válida.
pub fn sellar(cuerpo: &[u8], publica: [u8; 32], firma: [u8; 64]) -> Result<Vec<u8>, ErrorPaquete> {
    leer_paquete(cuerpo)?;
    let sellado = [MAGIA, huella(&publica).bytes().as_slice(), &firma, cuerpo].concat();
    let clave = Clave {
        publica,
        hasta_version: None,
    };
    let claves = ClavesDeConfianza::nuevas(&[clave]).ok_or(ErrorPaquete::ClaveDesconocida)?;
    abrir_firmado(&sellado, &claves)?;
    Ok(sellado)
}

fn abrir_firmado(bytes: &[u8], claves: &ClavesDeConfianza) -> Result<PaqueteFirmado, ErrorPaquete> {
    const MAL: ErrorPaquete = ErrorPaquete::Estructura;
    if bytes.len() > limites::PAQUETE_FIRMADO_BYTES {
        return Err(ErrorPaquete::DemasiadoGrande);
    }
    let resto = bytes.strip_prefix(MAGIA).ok_or(MAL)?;
    let (id, resto) = resto.split_first_chunk::<32>().ok_or(MAL)?;
    let (firma, cuerpo) = resto.split_first_chunk::<64>().ok_or(MAL)?;
    let clave = claves
        .buscar(HuellaSha256::desde_bytes(*id))
        .ok_or(ErrorPaquete::ClaveDesconocida)?;
    clave
        .publica
        .verify_strict(&mensaje(cuerpo), &Signature::from_bytes(firma))
        .map_err(|_| ErrorPaquete::FirmaInvalida)?;
    let paquete = leer_paquete(cuerpo)?;
    if clave.hasta_version.is_some_and(|v| paquete.version > v) {
        return Err(ErrorPaquete::ClaveRetirada);
    }
    Ok(PaqueteFirmado {
        paquete,
        clave: clave.id,
        huella: huella(bytes),
    })
}

/// Decide de qué paquetes se fía la app.
pub struct Verificador<'a> {
    /// PaqueteReglas que viene con la app.
    pub incluido: &'a [u8],
    /// Su huella, fijada al compilar.
    pub huella: HuellaSha256,
    /// Claves aceptadas.
    pub claves: ClavesDeConfianza,
}

impl VerificadorPaquetes for Verificador<'_> {
    fn incluido(&self) -> Result<PaqueteReglas, ErrorPaquete> {
        abrir_incluido(self.incluido, self.huella)
    }

    fn abrir_firmado(&self, bytes: &[u8]) -> Result<PaqueteFirmado, ErrorPaquete> {
        abrir_firmado(bytes, &self.claves)
    }

    fn acepta(&self, clave: HuellaSha256, version: u64) -> bool {
        self.claves
            .buscar(clave)
            .is_some_and(|c| c.hasta_version.is_none_or(|v| version <= v))
    }
}
