//! Cualquier archivo se analiza sin pánicos, dentro de los límites y siempre con el mismo resultado.
#![no_main]
use std::cell::Cell;

use analisis_apk::Analizador;
use aplicacion::{
    AnalizadorApk, Continuar, Control, ErrorLectura, FuenteApk, LimitesAnalisis, SolicitudAnalisis,
};
use dominio::{InformadoPorAndroid, Paquete};
use libfuzzer_sys::fuzz_target;

const LIMITES: LimitesAnalisis = LimitesAnalisis {
    piezas: 3,
    entradas: 500,
    bloque: 1024,
    descomprimido: 4 << 20,
    por_entrada: 1 << 20,
    en_memoria: 256 << 10,
    filas_dex: 50_000,
    incrustados: 8,
    entropia_desde: 1024,
    entropia_minima: 7900,
};

struct Archivo<'a>(&'a [u8], Cell<u64>);
impl FuenteApk for Archivo<'_> {
    fn tamano(&self) -> Result<u64, ErrorLectura> {
        Ok(self.0.len() as u64)
    }
    fn leer(&self, desde: u64, destino: &mut [u8]) -> Result<usize, ErrorLectura> {
        assert!(destino.len() <= LIMITES.bloque);
        let resto = self.0.get(desde as usize..).unwrap_or(&[]);
        let n = resto.len().min(destino.len());
        destino[..n].copy_from_slice(&resto[..n]);
        self.1.set(self.1.get() + n as u64);
        Ok(n)
    }
}

struct Siempre;
impl Control for Siempre {
    fn continuar(&self) -> Continuar {
        Continuar::Si
    }
}

fuzz_target!(|bytes: &[u8]| {
    let informado = InformadoPorAndroid::solo_paquete(Paquete::nuevo("pe.ejemplo.app").unwrap());
    let mitad = bytes.len() / 2;
    let fuentes = [bytes, bytes, &bytes[mitad..]].map(|b| Archivo(b, Cell::new(0)));
    let analizar = |divisiones: Vec<&dyn FuenteApk>| {
        let solicitud = SolicitudAnalisis {
            base: &fuentes[0],
            divisiones,
            informado: &informado,
        };
        Analizador.analizar(&solicitud, &LIMITES, &Siempre)
    };
    let uno = analizar(vec![&fuentes[1], &fuentes[2]]);
    assert_eq!(uno, analizar(vec![&fuentes[2], &fuentes[1]]));
    if let Ok(analisis) = uno {
        assert!(analisis.incrustados.len() <= LIMITES.incrustados);
    }
});
