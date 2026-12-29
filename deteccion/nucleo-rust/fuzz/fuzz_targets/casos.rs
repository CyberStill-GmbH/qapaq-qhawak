//! Unos casos aceptados son canónicos, y con cualquier evento siguen siendo guardables.
#![no_main]
use aplicacion::contrato::{escribir_casos, leer_casos};
use dominio::{AccesosVistos, Evento, Fecha, Lectura, Motivo, MotivoBloqueo, Quien, Ruta};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    let Ok(mut casos) = leer_casos(bytes) else {
        return;
    };
    assert_eq!(escribir_casos(&casos).unwrap(), bytes);
    let hoy = Fecha::desde_texto("2026-12-26").unwrap();
    let valores = [
        Lectura::Presente(()),
        Lectura::Ausente,
        Lectura::NoComprobable(Motivo::ErrorLectura),
    ];
    // Los propios bytes deciden los eventos.
    for (i, byte) in bytes.iter().enumerate().take(200) {
        let valor = |n: u8| valores[usize::from(n % 3)];
        let evento = match byte % 23 {
            0 => Evento::LaReconoce,
            1 => Evento::NoLaReconoce,
            2 => Evento::AyudaRecibida,
            3 => Evento::ConexionCortada,
            4 => Evento::BancoAvisado,
            5 => Evento::OtroTelefonoListo,
            6 => Evento::EvidenciaEntregada,
            7 => Evento::DialogoCerrado,
            8 => Evento::PresenciaObservada(valor(byte / 12)),
            9 => Evento::AccesosObservados {
                vistos: AccesosVistos {
                    accesibilidad: valor(byte / 12),
                    administrador: valor(byte / 36),
                    notificaciones: valor(byte / 24),
                    superposicion: valor(byte / 48),
                },
                segun_la_persona: byte & 1 == 0,
            },
            10 => Evento::CuentasRevisadas,
            11 => Evento::NecesitaAyuda,
            12 => Evento::SeguridadSeEncarga,
            13 => Evento::EvidenciaOmitida,
            14 => Evento::Teme(byte & 1 == 0),
            15 => Evento::SinOtroTelefono,
            16 => Evento::AceptaGuardar,
            17 => Evento::DiceQueNoEsta,
            18 => Evento::LaPidio(Quien::TODOS[usize::from(byte / 21) % Quien::TODOS.len()]),
            19 => Evento::NoSePuede(
                MotivoBloqueo::TODOS[usize::from(byte / 21) % MotivoBloqueo::TODOS.len()],
            ),
            21 => Evento::ConstaDesactivada,
            20 => Evento::HayAlguien(byte & 2 == 0),
            _ => Evento::Conservar,
        };
        for caso in casos.values_mut() {
            let _ = caso.aplicar(evento, hoy);
            let _ = caso.plan();
            if i % 16 == 0 {
                caso.agravar(Ruta::TODOS[usize::from(byte % 3)].into(), hoy);
            }
        }
    }
    let guardado = escribir_casos(&casos).unwrap();
    assert_eq!(leer_casos(&guardado).unwrap(), casos);
});
