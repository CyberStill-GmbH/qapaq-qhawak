//! Un paquete aceptado es canónico y se puede evaluar sin datos sin parecer limpio.
#![no_main]
use aplicacion::EvaluadorReglas;
use dominio::{Ambito, Senales};
use libfuzzer_sys::fuzz_target;
use reglas::{escribir_paquete, leer_paquete};

fuzz_target!(|bytes: &[u8]| {
    if let Ok(conjunto) = leer_paquete(bytes) {
        assert_eq!(escribir_paquete(&conjunto).unwrap(), bytes);
        let vistas: usize = [Ambito::App, Ambito::Dispositivo]
            .into_iter()
            .map(|a| conjunto.evaluar(a, &Senales::default()).sin_comprobar.len())
            .sum();
        assert_eq!(vistas, conjunto.reglas().len());
    }
});
