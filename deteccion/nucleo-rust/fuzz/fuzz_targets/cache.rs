//! Solo se acepta la forma canónica de los análisis guardados.
#![no_main]
use aplicacion::contrato::{escribir_cache, leer_cache};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    if let Ok(cache) = leer_cache(bytes) {
        assert_eq!(escribir_cache(&cache).unwrap(), bytes);
    }
});
