//! Lectura por bloques, con permiso antes de cada uno.

use aplicacion::{Continuar, Control, FuenteApk};
use dominio::MotivoParcial;

pub(crate) struct Lector<'a> {
    pub(crate) fuente: &'a dyn FuenteApk,
    pub(crate) control: &'a dyn Control,
    pub(crate) bloque: usize,
    pub(crate) tamano: u64,
}

impl<'a> Lector<'a> {
    pub(crate) fn nuevo(
        fuente: &'a dyn FuenteApk,
        control: &'a dyn Control,
        bloque: usize,
    ) -> Result<Self, MotivoParcial> {
        Ok(Self {
            fuente,
            control,
            bloque: bloque.max(1),
            tamano: fuente.tamano().map_err(|_| MotivoParcial::Ilegible)?,
        })
    }

    /// Llena el destino completo o falla.
    pub(crate) fn llenar(&self, mut desde: u64, destino: &mut [u8]) -> Result<(), MotivoParcial> {
        for bloque in destino.chunks_mut(self.bloque) {
            let mut pendiente = bloque;
            while !pendiente.is_empty() {
                match self.control.continuar() {
                    Continuar::Si => {}
                    Continuar::Cancelado => return Err(MotivoParcial::Cancelado),
                    Continuar::SinTiempo => return Err(MotivoParcial::Tiempo),
                }
                let n = self
                    .fuente
                    .leer(desde, pendiente)
                    .map_err(|_| MotivoParcial::Ilegible)?;
                pendiente = match pendiente.get_mut(n..) {
                    Some(resto) if n > 0 => resto,
                    _ => return Err(MotivoParcial::Ilegible),
                };
                desde = desde.saturating_add(n as u64);
            }
        }
        Ok(())
    }

    /// Lee `cuantos` bytes en memoria, si no pasan del tope.
    pub(crate) fn trozo(
        &self,
        desde: u64,
        cuantos: u64,
        tope: usize,
    ) -> Result<Vec<u8>, MotivoParcial> {
        if desde
            .checked_add(cuantos)
            .is_none_or(|fin| fin > self.tamano)
        {
            return Err(MotivoParcial::Ilegible);
        }
        let cuantos = usize::try_from(cuantos)
            .ok()
            .filter(|&c| c <= tope)
            .ok_or(MotivoParcial::Memoria)?;
        let mut bytes = vec![0; cuantos];
        self.llenar(desde, &mut bytes)?;
        Ok(bytes)
    }

    /// Entrega por bloques los bytes entre dos posiciones. `Ok(false)` si `recibir` pidió parar.
    pub(crate) fn recorrer(
        &self,
        desde: u64,
        hasta: u64,
        recibir: &mut dyn FnMut(&[u8]) -> Result<bool, MotivoParcial>,
    ) -> Result<bool, MotivoParcial> {
        if hasta > self.tamano {
            return Err(MotivoParcial::Ilegible);
        }
        let mut memoria = vec![
            0;
            self.bloque.min(
                usize::try_from(hasta.saturating_sub(desde)).unwrap_or(usize::MAX)
            )
        ];
        let mut en = desde;
        while en < hasta {
            let n = memoria
                .len()
                .min(usize::try_from(hasta - en).unwrap_or(usize::MAX));
            let parte = memoria.get_mut(..n).unwrap_or_default();
            self.llenar(en, parte)?;
            if !recibir(parte)? {
                return Ok(false);
            }
            en += n as u64;
        }
        Ok(true)
    }
}
