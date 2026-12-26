//! Ninguna observación provoca un pánico, y lo aceptado se puede evaluar y guardar.
#![no_main]
use aplicacion::contrato::{
    escribir_linea_base, leer_linea_base, leer_observacion_app, leer_observacion_dispositivo,
};
use dominio::{Fecha, LineaBase, RegistroApp};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    let _ = leer_observacion_dispositivo(bytes);
    if let Ok(app) = leer_observacion_app(bytes) {
        let hoy = Fecha::desde_texto("2026-12-26").unwrap();
        let registro = RegistroApp::nuevo(&app, hoy);
        let _ = registro.comparar(&app);
        let mut base = LineaBase::default();
        base.apps.insert(app.paquete, registro);
        let guardado = escribir_linea_base(&base).unwrap();
        assert_eq!(leer_linea_base(&guardado).unwrap(), base);
    }
});
