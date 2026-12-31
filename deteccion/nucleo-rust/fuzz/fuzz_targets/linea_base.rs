//! Solo se acepta la forma canónica de la línea base.
#![no_main]
use aplicacion::contrato::{escribir_linea_base, leer_linea_base};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    if let Ok(base) = leer_linea_base(bytes) {
        assert_eq!(escribir_linea_base(&base).unwrap(), bytes);
    }
});
