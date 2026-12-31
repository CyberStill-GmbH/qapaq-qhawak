//! Un paquete de indicadores aceptado es canónico.
#![no_main]
use firmas::{escribir_indicadores, leer_indicadores};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    if let Ok(indicadores) = leer_indicadores(bytes) {
        assert_eq!(escribir_indicadores(&indicadores).unwrap(), bytes);
    }
});
