//! Lectura de enteros con límites comprobados.

use aplicacion::{ErrorLectura, FuenteApk};

fn trozo<const N: usize>(bytes: &[u8], en: usize) -> Option<[u8; N]> {
    bytes.get(en..en.checked_add(N)?)?.try_into().ok()
}

pub(crate) fn u16_en(bytes: &[u8], en: usize) -> Option<u16> {
    trozo(bytes, en).map(u16::from_le_bytes)
}

pub(crate) fn u32_en(bytes: &[u8], en: usize) -> Option<u32> {
    trozo(bytes, en).map(u32::from_le_bytes)
}

pub(crate) fn u64_en(bytes: &[u8], en: usize) -> Option<u64> {
    trozo(bytes, en).map(u64::from_le_bytes)
}

/// Fila `indice` de una tabla de filas de `ancho` bytes, si cabe entera.
pub(crate) fn fila(bytes: &[u8], tabla: u32, indice: u32, ancho: usize) -> Option<&[u8]> {
    let en = usize::try_from(indice)
        .ok()?
        .checked_mul(ancho)?
        .checked_add(usize::try_from(tabla).ok()?)?;
    bytes.get(en..en.checked_add(ancho)?)
}

/// Un archivo que ya está en memoria.
pub(crate) struct EnMemoria<'a>(pub(crate) &'a [u8]);

impl FuenteApk for EnMemoria<'_> {
    fn tamano(&self) -> Result<u64, ErrorLectura> {
        Ok(self.0.len() as u64)
    }

    fn leer(&self, desde: u64, destino: &mut [u8]) -> Result<usize, ErrorLectura> {
        let resto = usize::try_from(desde)
            .ok()
            .and_then(|d| self.0.get(d..))
            .unwrap_or(&[]);
        let n = resto.len().min(destino.len());
        for (d, o) in destino.iter_mut().zip(resto) {
            *d = *o;
        }
        Ok(n)
    }
}
