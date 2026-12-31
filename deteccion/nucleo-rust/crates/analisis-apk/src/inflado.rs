//! Descompresión por bloques. Cuenta lo que sale de verdad, no lo que se declara.

use dominio::MotivoParcial;
use miniz_oxide::inflate::stream::{InflateState, inflate};
use miniz_oxide::{DataFormat, MZError, MZFlush, MZStatus};

use crate::lector::Lector;
use crate::zip::{DEFLATE, Entrada};

/// Lo que queda por descomprimir en toda la app, y el tope de cada archivo.
pub(crate) struct Presupuesto {
    pub(crate) resto: u64,
    pub(crate) por_entrada: u64,
}

impl Presupuesto {
    /// Ya no queda nada para ningún archivo.
    pub(crate) fn agotado(&self) -> bool {
        self.resto == 0
    }
}

/// Cómo terminó una lectura completa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Fin {
    pub(crate) largo: u64,
    /// Había más bytes comprimidos después del final.
    pub(crate) sobrantes: bool,
}

/// Entrega el contenido por bloques. Todo lo que no es deflate se entrega tal cual, como hace Android con los recursos.
pub(crate) fn recorrer(
    lector: &Lector<'_>,
    entrada: &Entrada,
    presupuesto: &mut Presupuesto,
    recibir: &mut dyn FnMut(&[u8]) -> Result<(), MotivoParcial>,
) -> Result<Fin, MotivoParcial> {
    let desde = entrada.datos.ok_or(MotivoParcial::Ilegible)?;
    let hasta = desde + entrada.comprimido;
    let mut largo = 0_u64;
    let mut entregar = |bloque: &[u8]| {
        let n = bloque.len() as u64;
        largo += n;
        if n > presupuesto.resto || largo > presupuesto.por_entrada {
            presupuesto.resto = presupuesto.resto.saturating_sub(n);
            return Err(MotivoParcial::Descomprimido);
        }
        presupuesto.resto -= n;
        recibir(bloque)
    };
    if entrada.metodo != DEFLATE {
        lector.recorrer(desde, hasta, &mut |b| entregar(b).map(|()| true))?;
        return Ok(Fin {
            largo,
            sobrantes: false,
        });
    }
    let mut estado = InflateState::new_boxed(DataFormat::Raw);
    let mut salida = vec![0; lector.bloque];
    let mut consumidos = 0_u64;
    let mut terminado = false;
    lector.recorrer(desde, hasta, &mut |bloque| {
        let mut pendiente = bloque;
        loop {
            let r = inflate(&mut estado, pendiente, &mut salida, MZFlush::None);
            consumidos += r.bytes_consumed as u64;
            pendiente = pendiente.get(r.bytes_consumed..).unwrap_or_default();
            entregar(salida.get(..r.bytes_written).unwrap_or_default())?;
            match r.status {
                Ok(MZStatus::StreamEnd) => {
                    terminado = true;
                    return Ok(false);
                }
                // Sin salida nueva y sin entrada pendiente, hace falta otro bloque.
                Ok(_) | Err(MZError::Buf) if r.bytes_written == 0 && pendiente.is_empty() => {
                    return Ok(true);
                }
                Ok(_) if r.bytes_written > 0 || r.bytes_consumed > 0 => {}
                _ => return Err(MotivoParcial::Ilegible),
            }
        }
    })?;
    if !terminado {
        return Err(MotivoParcial::Ilegible);
    }
    Ok(Fin {
        largo,
        sobrantes: consumidos < entrada.comprimido,
    })
}
