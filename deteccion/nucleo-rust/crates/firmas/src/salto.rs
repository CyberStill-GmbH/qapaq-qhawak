//! Control de versiones al firmar. Solo lo usa quien firma: el teléfono acepta cualquier versión mayor.
//!
//! Una versión demasiado alta, firmada por error, bloquearía todas las siguientes. Por eso cada paquete debe seguir al
//! anterior, salvo que dos personas aprueben ese salto concreto con sus propias claves.

use std::fmt;

use aplicacion::ErrorPaquete;
use ed25519_dalek::{Signature, VerifyingKey};

use crate::firma::cuerpo_de;
use crate::paquete::{huella, leer_paquete};

const CONTEXTO: &[u8] = b"qhawak/salto-de-version/v1\0";

/// Quién puede aprobar un salto. Mientras esté vacía, no hay excepciones. Seguridad debe nombrar al menos a dos personas.
pub const APROBADORES_DE_SALTOS: &[[u8; 32]] = &[];

/// Aprobación de una persona.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Aprobacion {
    /// Su clave pública Ed25519.
    pub publica: [u8; 32],
    /// Firma de [`mensaje_de_salto`].
    pub firma: [u8; 64],
}

/// La versión no se puede firmar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorSalto {
    /// Uno de los dos paquetes no es válido.
    Paquete(ErrorPaquete),
    /// No es mayor que la anterior. No admite excepción: ningún teléfono la aceptaría.
    NoEsPosterior,
    /// Se salta versiones y faltan dos aprobaciones válidas de personas distintas.
    SinAprobar {
        /// Última versión firmada.
        anterior: u64,
        /// La que se quiere firmar.
        nueva: u64,
    },
}

impl fmt::Display for ErrorSalto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Paquete(error) => error.fmt(f),
            Self::NoEsPosterior => f.write_str("la versión no es mayor que la anterior"),
            Self::SinAprobar { anterior, nueva } => write!(
                f,
                "la versión {nueva} no sigue a la {anterior}: hacen falta dos aprobaciones"
            ),
        }
    }
}

impl std::error::Error for ErrorSalto {}

impl From<ErrorPaquete> for ErrorSalto {
    fn from(error: ErrorPaquete) -> Self {
        Self::Paquete(error)
    }
}

/// Lo que firma cada persona para aprobar un salto. Vale solo para estos dos paquetes.
pub fn mensaje_de_salto(anterior: &[u8], cuerpo: &[u8]) -> Vec<u8> {
    let (anterior, cuerpo) = (huella(anterior), huella(cuerpo));
    [CONTEXTO, anterior.bytes(), cuerpo.bytes()].concat()
}

/// Comprueba que el paquete sigue al anterior, que es el último firmado o, si no hay ninguno, el incluido en la app.
/// `aprobadores` son [`APROBADORES_DE_SALTOS`] salvo en las pruebas.
pub fn comprobar_salto(
    anterior: &[u8],
    cuerpo: &[u8],
    aprobaciones: &[Aprobacion],
    aprobadores: &[[u8; 32]],
) -> Result<(), ErrorSalto> {
    let previa = leer_paquete(cuerpo_de(anterior))?.version;
    let nueva = leer_paquete(cuerpo)?.version;
    if nueva <= previa {
        return Err(ErrorSalto::NoEsPosterior);
    }
    if nueva - previa == 1 {
        return Ok(());
    }
    let mensaje = mensaje_de_salto(anterior, cuerpo);
    let valida = |a: &&Aprobacion| {
        aprobadores.contains(&a.publica)
            && VerifyingKey::from_bytes(&a.publica).is_ok_and(|clave| {
                clave
                    .verify_strict(&mensaje, &Signature::from_bytes(&a.firma))
                    .is_ok()
            })
    };
    let personas: std::collections::BTreeSet<_> = aprobaciones
        .iter()
        .filter(valida)
        .map(|a| a.publica)
        .collect();
    if personas.len() >= 2 {
        Ok(())
    } else {
        Err(ErrorSalto::SinAprobar {
            anterior: previa,
            nueva,
        })
    }
}
