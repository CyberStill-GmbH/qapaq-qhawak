//! Qué es de verdad un archivo interno: se mira su contenido, no su nombre.

use dominio::MotivoParcial;
use sha2::{Digest, Sha256};

use crate::inflado::{self, Fin, Presupuesto};
use crate::lector::Lector;
use crate::zip::Entrada;

/// Comienzos de formatos que ya están comprimidos. En ellos la entropía alta es normal.
const COMPRIMIDOS: [&[u8]; 13] = [
    b"PK\x03\x04",
    b"\x89PNG",
    b"\xff\xd8\xff",
    b"\x1f\x8b",
    b"RIFF",
    b"OggS",
    b"ID3",
    b"wOF2",
    b"wOFF",
    b"GIF8",
    b"7z\xbc\xaf",
    b"\x28\xb5\x2f\xfd",
    b"\xfd7zXZ",
];
const COMIENZO: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Formato {
    Zip,
    Dex,
    Elf,
    Otro,
}

impl Formato {
    fn de(comienzo: &[u8]) -> Self {
        if comienzo.starts_with(b"PK\x03\x04") {
            Self::Zip
        } else if comienzo.starts_with(b"dex\n") {
            Self::Dex
        } else if comienzo.starts_with(b"\x7fELF") {
            Self::Elf
        } else {
            Self::Otro
        }
    }
}

pub(crate) struct Contenido {
    pub(crate) formato: Formato,
    pub(crate) fin: Fin,
    pub(crate) sha256: [u8; 32],
    /// El archivo completo, si es un ZIP y cupo.
    pub(crate) zip: Option<Vec<u8>>,
    pub(crate) parece_cifrado: bool,
}

/// Recorre un archivo interno una sola vez.
pub(crate) fn mirar(
    lector: &Lector<'_>,
    entrada: &Entrada,
    presupuesto: &mut Presupuesto,
    en_memoria: usize,
    entropia: (u64, u32),
) -> Result<Contenido, MotivoParcial> {
    let mut comienzo = Vec::with_capacity(COMIENZO);
    let mut huella = Sha256::new();
    let mut zip = Some(Vec::new());
    let mut veces = [0_u64; 256];
    let fin = inflado::recorrer(lector, entrada, presupuesto, &mut |bloque| {
        let faltan = COMIENZO - comienzo.len();
        comienzo.extend(bloque.iter().take(faltan));
        // La marca más larga mide cuatro bytes. Hasta tenerlos, todo puede ser aún un formato conocido.
        let formato = Formato::de(&comienzo);
        if formato != Formato::Otro || comienzo.len() < 4 {
            huella.update(bloque);
        }
        if formato == Formato::Zip || comienzo.len() < 4 {
            zip = zip.take().filter(|z| z.len() + bloque.len() <= en_memoria);
            if let Some(z) = &mut zip {
                z.extend(bloque);
            }
        }
        if formato == Formato::Otro {
            for b in bloque {
                if let Some(v) = veces.get_mut(usize::from(*b)) {
                    *v += 1;
                }
            }
        }
        Ok(())
    })?;
    let formato = Formato::de(&comienzo);
    let comprimido =
        COMPRIMIDOS.iter().any(|c| comienzo.starts_with(c)) || comienzo.get(4..8) == Some(b"ftyp");
    Ok(Contenido {
        formato,
        fin,
        sha256: huella.finalize().into(),
        zip: zip.filter(|_| formato == Formato::Zip),
        parece_cifrado: formato == Formato::Otro
            && !comprimido
            && fin.largo >= entropia.0
            && milibits(&veces) >= entropia.1,
    })
}

/// Entropía en milésimas de bit por byte, hacia abajo.
fn milibits(veces: &[u64; 256]) -> u32 {
    let total: u64 = veces.iter().sum();
    let bits: f64 = veces
        .iter()
        .filter(|v| **v > 0)
        .map(|v| {
            let p = *v as f64 / total as f64;
            -p * p.log2()
        })
        .sum();
    (bits * 1000.0) as u32
}

/// Lee entero un archivo interno que se necesita en memoria.
pub(crate) fn entero(
    lector: &Lector<'_>,
    entrada: &Entrada,
    presupuesto: &mut Presupuesto,
    tope: usize,
) -> Result<(Vec<u8>, Fin), MotivoParcial> {
    let mut bytes: Vec<u8> = Vec::new();
    let fin = inflado::recorrer(lector, entrada, presupuesto, &mut |bloque| {
        if bytes.len() + bloque.len() > tope {
            return Err(MotivoParcial::Memoria);
        }
        bytes.extend(bloque);
        Ok(())
    })?;
    Ok((bytes, fin))
}
