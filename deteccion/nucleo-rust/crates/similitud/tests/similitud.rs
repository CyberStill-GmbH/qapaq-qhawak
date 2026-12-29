//! Parecido de nombres e iconos, con datos inventados. Los de la medición están al final.
#![allow(missing_docs, clippy::unwrap_used, clippy::indexing_slicing)]

use dominio::Icono;
use proptest::prelude::*;
use similitud::{HuellaDeIcono, Nombre};

fn nombre(texto: &str) -> Nombre {
    Nombre::nuevo(texto).unwrap()
}

fn imita(app: &str, protegida: &str) -> bool {
    nombre(app).imita(&nombre(protegida))
}

#[test]
fn s05_r04_letras_que_se_confunden() {
    for igual in [
        "Banco Ejemplar",
        "BANCO EJEMPLAR",
        "Bаnсо Еjеmрlаr", // cirílico
        "Ｂａｎｃｏ Ｅｊｅｍｐｌａｒ",
        "Bánco Ejemplár",
        "Banco\u{200B} Ejem\u{AD}plar",
        "  banco   ejemplar ",
    ] {
        assert_eq!(
            nombre(igual).parecido(&nombre("Banco Ejemplar")),
            100,
            "{igual}"
        );
    }
    // Cifras y mayúsculas que se confunden, también en nombres cortos.
    for (falso, real) in [
        ("0ro", "Oro"),
        ("BlM", "BIM"),
        ("BlM", "Bim"),
        ("BlPAY", "BiPay"),
        ("LlGO", "Ligo"),
        ("lZlPAY", "izipay"),
        ("Y4pe", "Yape"),
        ("Ej3mpl4r", "Ejemplar"),
        ("Yape²", "Yape"),
        ("Bim™", "Bim"),
        ("🅱🅸🅼", "Bim"),
        ("🇧🇮🇲", "Bim"),
        ("B i m", "Bim"),
        ("Lig0", "Ligo"),
        ("l0", "IO"),
    ] {
        assert!(imita(falso, real), "{falso} {real}");
    }
}

#[test]
fn s05_r05_ajuste_por_longitud() {
    // Una letra distinta en un nombre corto es otro nombre. En uno largo, no.
    for (a, b) in [
        ("Bim", "Bam"),
        ("Yape", "Cape"),
        ("Ligo", "Lego"),
        ("iO", "iA"),
    ] {
        assert!(!imita(a, b), "{a} {b}");
    }
    for a in ["Ejemplarr", "Ejmeplar", "Ejemplaz"] {
        assert!(imita(a, "Ejemplar"), "{a}");
    }
    // Con sus palabras y alguna más, sí.
    for a in [
        "Ejemplar Perú",
        "Ejemplar Token 2",
        "Mi Banco Ejemplar",
        "EjemplarToken",
        "Ejemplar★Seguridad",
        "E j e m p l a r Token",
    ] {
        assert!(imita(a, "Banco Ejemplar"), "{a}");
    }
    assert!(imita("Mi Banco Perú", "Mibanco"));
    // Con otra palabra, lo normal es que sea otra cosa.
    for (a, b) in [
        ("Taxi Cusco", "Caja Cusco App"),
        ("Visit Arequipa", "Caja Arequipa"),
        ("Los Andes Trekking", "Caja Los Andes"),
        ("Encontrar mi dispositivo", "Dispositivo Digital"),
        ("Panda Express", "Panda"),
        ("BIM Viewer", "Bim"),
        ("Zoiper SIP", "Sip: tu billetera digital"),
        ("BBVA México", "BBVA Perú"),
        ("Cupones Ejemplar", "Banco Ejemplar"),
    ] {
        assert!(!imita(a, b), "{a} {b}");
    }
}

/// Escrito al revés y dado la vuelta con un carácter invisible.
#[test]
fn s05_r04_al_reves() {
    let real = nombre("Banco Ejemplar");
    let leidos = Nombre::leidos("\u{202E}ralpmejE ocnaB");
    assert!(leidos.iter().any(|n| n.imita(&real)));
    assert_eq!(Nombre::leidos("Banco Ejemplar").len(), 1);
}

#[test]
fn s05_r06_palabras_comunes() {
    for (a, b) in [
        ("Banco Móvil", "Banco Ejemplar"),
        ("App Clientes", "Ejemplar App Clientes"),
        ("Banca Móvil Perú", "Banca Móvil Ejemplar"),
        ("Tu cuenta digital", "Ejemplar - Cuenta digital"),
    ] {
        assert!(!imita(a, b), "{a} {b}");
    }
    // Una protegida hecha solo de palabras comunes se reconoce si es igual.
    assert!(imita("Banca Móvil", "Banca movil"));
    assert!(!imita("Banca Móvil Uno", "Banca Móvil"));
}

const LADO: usize = Icono::LADO;

fn icono(pintar: impl Fn(usize, usize) -> i32) -> Icono {
    let puntos = (0..LADO * LADO).map(|i| pintar(i % LADO, i / LADO).clamp(0, 255) as u8);
    Icono::nuevo(puntos.collect()).unwrap()
}

/// Una cruz clara sobre fondo oscuro.
fn cruz(x: usize, y: usize) -> i32 {
    if (12..20).contains(&x) || (12..20).contains(&y) {
        220
    } else {
        40
    }
}

/// Un aro.
fn aro(x: usize, y: usize) -> i32 {
    let (dx, dy) = (x as i32 - 16, y as i32 - 16);
    if (80..200).contains(&(dx * dx + dy * dy)) {
        220
    } else {
        40
    }
}

/// Un punto pequeño en una esquina, sobre fondo liso.
fn punto(x: usize, y: usize) -> i32 {
    if x < 5 && y < 5 { 230 } else { 40 }
}

fn huella(pintar: impl Fn(usize, usize) -> i32) -> HuellaDeIcono {
    HuellaDeIcono::nueva(&icono(pintar)).unwrap()
}

#[test]
fn s05_r07_icono_liso() {
    assert_eq!(HuellaDeIcono::nueva(&icono(|_, _| 128)), None);
    assert_eq!(
        HuellaDeIcono::nueva(&icono(|x, _| x as i32)),
        None,
        "un degradado suave"
    );
    assert_eq!(
        HuellaDeIcono::nueva(&icono(|x, y| 128 + (x * 7 + y * 13) as i32 % 5)),
        None,
        "ruido"
    );
    // Dos marcas pequeñas y distintas sobre el mismo fondo comparten casi todo: no se comparan.
    assert_eq!(HuellaDeIcono::nueva(&icono(punto)), None);
}

#[test]
fn s05_r07_cambios_pequenos() {
    let original = huella(cruz);
    let ruido = |x: usize, y: usize| (x * 31 + y * 17) as i32 % 9 - 4;
    let parecidos: [(&str, HuellaDeIcono); 4] = [
        ("más claro", huella(|x, y| cruz(x, y) + 25)),
        ("menos contraste", huella(|x, y| cruz(x, y) * 7 / 10 + 40)),
        ("con ruido", huella(|x, y| cruz(x, y) + ruido(x, y))),
        ("una sombra", huella(|x, y| cruz(x, y) - y as i32 / 2)),
    ];
    for (cual, otra) in parecidos {
        assert!(
            original.se_parece(otra),
            "{cual}: {}",
            original.diferencia(otra)
        );
    }
    for otra in [
        huella(aro),
        huella(|x, y| cruz(x + 9, y + 9)),
        huella(|x, _| (x as i32 / 4 % 2) * 200),
    ] {
        assert!(!original.se_parece(otra), "{}", original.diferencia(otra));
    }
    // Los mismos bordes con la claridad al revés son otro icono.
    assert!(!original.se_parece(huella(|x, y| 255 - cruz(x, y))));
}

proptest! {
    /// Cualquier texto y cualquier icono: sin pánico, y la comparación es simétrica.
    #[test]
    fn s05_r12_sin_panico(a in "\\PC{0,250}", b in "\\PC{0,250}", x in prop::collection::vec(any::<u8>(), 1024), y in prop::collection::vec(any::<u8>(), 1024)) {
        if let (Some(a), Some(b)) = (Nombre::nuevo(&a), Nombre::nuevo(&b)) {
            prop_assert_eq!(a.parecido(&b), b.parecido(&a));
            prop_assert_eq!(a.parecido(&a), 100);
            prop_assert!(a.imita(&a));
            a.imita(&b);
        }
        let huellas = [x, y].map(|p| HuellaDeIcono::nueva(&Icono::nuevo(p).unwrap()));
        if let [Some(a), Some(b)] = huellas {
            prop_assert_eq!(a.diferencia(b), b.diferencia(a));
            prop_assert!(a.diferencia(b) <= 100 && a.diferencia(a) == 0);
        }
    }
}

/// Los nombres de la propuesta de apps protegidas, por entidad.
const PROPUESTA: [(&str, &[&str]); 30] = [
    ("SUNAT", &["Personas SUNAT", "Emprender SUNAT"]),
    (
        "BCP",
        &["Banca Móvil BCP", "iO", "Yape", "Telecrédito Móvil BCP"],
    ),
    (
        "Interbank",
        &["Interbank APP", "Interbank Negocios", "Interbank Empresas"],
    ),
    (
        "Scotiabank",
        &[
            "Scotiabank Perú",
            "Telebanking móvil - Scotiabank",
            "Dispositivo Digital",
        ],
    ),
    (
        "Nación",
        &["Banco de la Nación", "Págalo.pe", "Cuenta DNI Perú"],
    ),
    ("Falabella", &["Banco Falabella Perú"]),
    ("Ripley", &["Banco Ripley Perú"]),
    ("Mibanco", &["Mibanco"]),
    ("Santander", &["Santander Consumer Perú"]),
    ("Alfin", &["Alfin Banco", "App Alfin Banco"]),
    ("Compartamos", &["Compartamos App"]),
    ("Bim", &["Bim"]),
    ("Ligo", &["Ligo"]),
    ("Prex", &["Prexpe - Cuenta digital gratis"]),
    ("Bancom", &["Luqea: Paga, cobra y envía", "Ilana - Luqea"]),
    ("Efectiva", &["Efectibank"]),
    ("Pichincha", &["Pibank Perú", "APP Banco Pichincha Perú"]),
    ("BBVA", &["BBVA Perú | Banca Móvil", "BBVA Empresas"]),
    (
        "BanBif",
        &["Nueva BanBif App", "BanBif App Empresas", "BanBif Empresas"],
    ),
    ("GNB", &["Banca Móvil Banco GNB Perú"]),
    ("Qapaq", &["Qapaq"]),
    ("Izipay", &["izipay"]),
    ("Sip", &["Sip: tu billetera digital"]),
    ("Bitel", &["BiPay"]),
    ("GMoney", &["Panda", "Kontigo"]),
    ("Lemon", &["Lemon - Billetera virtual"]),
    ("Global66", &["Global66: Tu Cuenta Global"]),
    (
        "Ajustes",
        &[
            "Ajustes",
            "Teléfono",
            "Mensajes",
            "Contactos",
            "Cámara",
            "Reloj",
            "Calculadora",
            "Archivos",
        ],
    ),
    (
        "Google",
        &[
            "Google",
            "Gmail",
            "Maps",
            "YouTube",
            "Drive",
            "Chrome",
            "Fotos",
            "Google Play Store",
        ],
    ),
    (
        "Otras",
        &[
            "WhatsApp",
            "Facebook",
            "Instagram",
            "TikTok",
            "Netflix",
            "Spotify",
            "Uber",
            "Waze",
            "Zoom",
            "Telegram",
        ],
    ),
];

/// Ninguna entidad se confunde con otra. Sale de aquí el umbral: ver `docs/rendimiento.md`.
#[test]
fn s05_r09_umbrales_medidos() {
    let todos: Vec<_> = (PROPUESTA.iter())
        .flat_map(|(entidad, nombres)| nombres.iter().map(move |n| (entidad, *n, nombre(n))))
        .collect();
    let mut mayor = (0, "", "");
    for (e1, n1, a) in &todos {
        for (e2, n2, b) in &todos {
            if e1 != e2 {
                assert!(!a.imita(b), "{n1} parece {n2}");
                let p = a.parecido(b);
                if p > mayor.0 {
                    mayor = (p, *n1, *n2);
                }
            }
        }
    }
    // La pareja distinta que más se parece. El umbral es 80, y además hace falta una palabra propia en común.
    assert_eq!(mayor.0, 72, "{mayor:?}");
}
