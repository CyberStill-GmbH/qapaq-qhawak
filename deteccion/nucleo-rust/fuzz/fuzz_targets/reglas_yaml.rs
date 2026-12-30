//! Todo YAML que compila produce un paquete que el teléfono acepta.
#![no_main]
use libfuzzer_sys::fuzz_target;
use reglas::compilador::compilar;
use reglas::{Canal, escribir_paquete, leer_paquete};

fuzz_target!(|bytes: &[u8]| {
    if let Ok(conjunto) = compilar(1, Canal::Laboratorio, [("PRU-01.yaml", bytes)]) {
        let paquete = escribir_paquete(&conjunto).unwrap();
        assert_eq!(
            leer_paquete(&paquete, Canal::Laboratorio).unwrap(),
            conjunto
        );
    }
});
