//! Un paquete aceptado es canónico y se puede evaluar sin datos sin parecer limpio.
#![no_main]
use aplicacion::EvaluadorReglas;
use dominio::{Ambito, Senales};
use libfuzzer_sys::fuzz_target;
use reglas::{Canal, escribir_paquete, leer_paquete};

fuzz_target!(|bytes: &[u8]| {
    for canal in [Canal::Laboratorio, Canal::Publicacion] {
        let Ok(conjunto) = leer_paquete(bytes, canal) else {
            continue;
        };
        assert_eq!(escribir_paquete(&conjunto).unwrap(), bytes);
        let vistas: usize = [Ambito::App, Ambito::Dispositivo]
            .into_iter()
            .map(|a| conjunto.evaluar(a, &Senales::default()).sin_comprobar.len())
            .sum();
        assert_eq!(vistas, conjunto.reglas().len());
    }
});
