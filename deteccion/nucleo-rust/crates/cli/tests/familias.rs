//! Fichas de familias (S06) y NFC-02.
#![allow(missing_docs, clippy::unwrap_used, clippy::indexing_slicing)]

mod comun;

use std::collections::BTreeSet;

use aplicacion::contrato::escribir_informe;
use comun::*;
use dominio::*;
use reglas::familias::Familia;
use reglas::{Canal, escribir_paquete};

fn fichas() -> Vec<(String, String)> {
    let mut fichas: Vec<_> = (std::fs::read_dir(carpeta().join("../familias")).unwrap())
        .map(|e| e.unwrap().path())
        .map(|r| {
            let nombre = r.file_name().unwrap().to_str().unwrap().to_owned();
            (
                nombre,
                std::fs::read_to_string(r).unwrap().replace('\r', ""),
            )
        })
        .collect();
    fichas.sort();
    fichas
}

fn leer((nombre, texto): &(String, String)) -> Familia {
    Familia::leer(nombre, texto.as_bytes()).unwrap()
}

/// Lee la primera ficha con un cambio, y devuelve el error.
fn con(cambiar: impl Fn(&str) -> String) -> String {
    let (nombre, texto) = &fichas()[0];
    let otro = cambiar(texto);
    assert_ne!(&otro, texto);
    let error = Familia::leer(nombre, otro.as_bytes()).err();
    error.unwrap_or_else(|| "se aceptó".to_owned())
}

/// Vacía una lista de primer nivel.
fn sin_lista(texto: &str, clave: &str) -> String {
    let inicio = texto.find(&format!("\n{clave}:")).unwrap() + 1;
    let resto = &texto[inicio..];
    let fin = (resto.match_indices('\n'))
        .map(|(i, _)| i + 1)
        .find(|&i| !resto[i..].starts_with([' ', '-']))
        .unwrap_or(resto.len());
    format!("{}{clave}: []\n{}", &texto[..inicio], &resto[fin..])
}

#[test]
fn s06_r01_ficha_completa() {
    assert_eq!(fichas().len(), 4);
    for clave in [
        "fuentes",
        "etapas",
        "visible",
        "no_visible",
        "estable",
        "caduca",
        "comportamientos",
    ] {
        assert!(
            con(|t| sin_lista(t, clave)).contains(&format!("falta {clave}")),
            "{clave}"
        );
    }
    assert!(con(|t| t.replacen("id: btmob", "id: otra", 1)).contains("llamarse"));
}

#[test]
fn s06_r02_etapas_y_peru_con_fuente() {
    let malos: [(&str, &str, &str); 6] = [
        ("fuentes: [ZI, E1, E2] }", "fuentes: [] }", "no cita"),
        ("fuentes: [ZI, E1, E2] }", "fuentes: [NADIE] }", "no cita"),
        ("fecha: 2025-04-23", "fecha: hace poco", "incompleta"),
        ("fecha: 2025-04-23", "fecha: 2025-02-30", "incompleta"),
        ("leida: resumen", "leida: de oídas", "incompleta"),
        ("\"https://zimperium", "\"http://zimperium", "incompleta"),
    ];
    for (antes, despues, error) in malos {
        let real = con(|t| t.replacen(antes, despues, 1));
        assert!(real.contains(error), "{despues}: {real}");
    }
    let sobra = "  - { id: X1, titulo: Otra, editor: Otro, fecha: no_consta, leida: resumen, url: \"https://securelist.com/x\" }\netapas:";
    assert!(con(|t| t.replacen("etapas:", sobra, 1)).contains("X1 no se cita"));
}

#[test]
fn s06_r03_sin_indicadores() {
    let huella = "ab".repeat(32);
    let con_guiones = huella.replace("abab", "abab-");
    let entre_acentos = format!("`{huella}`");
    for indicador in [
        huella.as_str(),
        &con_guiones,
        &entre_acentos,
        "servidor.ejemplo.top",
        "ejemplo[.]top",
        "`ejemplo.top`",
        "@ejemplo.top",
        "*.ejemplo.top",
        "1ejemplo.top",
        "com.ejemplo.falsa",
        "10.20.30.40",
        "10.20.30.40.",
        "fe80::1:2",
    ] {
        let real = con(|t| {
            t.replacen(
                "Pide la accesibilidad",
                &format!("Usa {indicador} y pide la accesibilidad"),
                1,
            )
        });
        assert!(real.contains("indicador"), "{indicador}: {real}");
    }
}

#[test]
fn s06_r03_las_fuentes_tampoco() {
    for (antes, despues, error) in [
        ("titulo: BTMOB RAT", "titulo: ejemplo.top", "indicador"),
        ("editor: Zimperium", "editor: ejemplo.top", "indicador"),
        (
            "https://zimperium.com/",
            "https://ejemplo.top/",
            "incompleta",
        ),
        (
            "https://zimperium.com/",
            "https://zimperium.com.ejemplo.top/",
            "incompleta",
        ),
        ("fecha: 2025-04-23", "fecha: 2099-01-01", "incompleta"),
        ("estable: [\"", "estable: [\" \", \"", "vacío"),
    ] {
        let real = con(|t| t.replacen(antes, despues, 1));
        assert!(real.contains(error), "{despues}: {real}");
    }
}

#[test]
fn s06_r04_estable_y_caduca() {
    // Lo exige el validador: aquí, que cada ficha del repositorio lo cumple y que consta lo que no coincide.
    for ficha in fichas() {
        leer(&ficha);
        assert!(ficha.1.contains("\ncontradicciones:\n  - "), "{}", ficha.0);
    }
}

#[test]
fn s06_r05_los_comportamientos_se_cumplen() {
    for ficha in fichas() {
        leer(&ficha).comprobar(&laboratorio()).unwrap();
    }
    // Si una regla deja de avisar, la ficha lo nota.
    let (nombre, texto) = &fichas()[0];
    let otra = Familia::leer(
        nombre,
        texto
            .replacen("avisa: [ESP-02]", "avisa: [TRO-02]", 1)
            .as_bytes(),
    );
    assert!(
        otra.unwrap()
            .comprobar(&laboratorio())
            .unwrap_err()
            .contains("se esperaba")
    );
}

#[test]
fn s06_r06_la_persona_no_ve_familias() {
    let mut textos = String::new();
    for (_, bytes) in archivos() {
        textos.push_str(&String::from_utf8(bytes).unwrap());
    }
    let informe = una_vez(vec![troyano("a.b", "a.nav"), app("espia.b", &[])]);
    textos.push_str(&String::from_utf8(escribir_informe(&informe).unwrap()).unwrap());
    let guias = std::fs::read_to_string(carpeta().join("../docs/guias-para-el-soc.md")).unwrap();
    textos.push_str(&guias);
    let textos = textos.to_lowercase();
    let mas = [
        "ngate",
        "supercard",
        "phantomcard",
        "raton",
        "spymax",
        "cypherrat",
    ];
    let nombres: Vec<_> = fichas()
        .iter()
        .map(|f| leer(f).nombre().to_lowercase())
        .collect();
    for nombre in nombres.iter().map(String::as_str).chain(mas) {
        assert!(!textos.contains(nombre), "{nombre}");
    }
}

#[test]
fn s06_r07_no_llegan_al_telefono() {
    let fuentes = compilar(&archivos()).unwrap();
    for canal in [Canal::Laboratorio, Canal::Publicacion] {
        let paquete = escribir_paquete(&fuentes.para(canal).unwrap()).unwrap();
        let texto = String::from_utf8(paquete).unwrap().to_lowercase();
        assert!(!texto.contains("zanubis") && !texto.contains("familias"));
    }
}

#[test]
fn s06_r08_peru() {
    for ficha in fichas() {
        leer(&ficha);
        let peru = ficha.1.lines().find(|l| l.starts_with("peru:")).unwrap();
        // Solo una lo confirma. En las demás se dice que ninguna fuente lo hace.
        assert_eq!(
            peru.contains("no aparece"),
            ficha.0 != "zanubis.yaml",
            "{}",
            ficha.0
        );
    }
}

#[test]
fn s06_r09_pago_predeterminado() {
    let cartera = |elegida, de: &str| {
        let mut a = por(app("a.cartera", &["app.emula_tarjeta_nfc"]), de);
        if de == PLAY {
            a = app("a.cartera", &["app.emula_tarjeta_nfc"]);
        }
        a.detalle.nfc.elegida_para_pagar = elegida;
        una_vez(vec![a])
    };
    let pendientes = |i: &aplicacion::InformeRevision| -> BTreeSet<String> {
        let faltan = i.apps[0].resultado.sin_comprobar.iter();
        faltan.map(|r| r.regla.id.to_string()).collect()
    };
    let elegida = cartera(SI, "a.tienda");
    assert_eq!(reglas_de(&elegida, "a.cartera"), ["NFC-02"]);
    assert_eq!(elegida.apps[0].resultado.hallazgos[0].sustituye.len(), 1);
    // La cadena de relé la reconoce igual.
    assert!(cadena(&elegida, "CAD-04").is_some());
    let no_elegida = cartera(NO, "a.tienda");
    assert_eq!(reglas_de(&no_elegida, "a.cartera"), ["NFC-01"]);
    // Android 15: sigue la pregunta de siempre, y no pide dejar de usar el banco por no saberlo.
    let sin_saber = cartera(
        Lectura::NoComprobable(Motivo::RestringidoPorSistema),
        "a.tienda",
    );
    assert_eq!(reglas_de(&sin_saber, "a.cartera"), ["NFC-01"]);
    assert_eq!(pendientes(&sin_saber), ["NFC-02".to_owned()].into());
    let guia = sin_saber.apps[0].resultado.guia();
    assert_eq!(guia, Some(Guia::ConfirmarSiLaReconoces));
    assert!(reglas_de(&cartera(SI, PLAY), "a.cartera").is_empty());
}

#[test]
fn s06_r10_tecnicas_vigentes() {
    let vigentes = include_str!("datos/attack-mobile-20.2.txt");
    let vigentes: BTreeSet<_> = (vigentes.lines())
        .filter_map(|l| l.split_whitespace().next())
        .collect();
    for ficha in fichas() {
        for tecnica in leer(&ficha).tecnicas() {
            assert!(
                vigentes.contains(tecnica.as_str()),
                "{}: {tecnica}",
                ficha.0
            );
        }
    }
    for regla in laboratorio().reglas() {
        for tecnica in &regla.tecnicas {
            assert!(
                vigentes.contains(tecnica.as_str()),
                "{}: {tecnica}",
                regla.id
            );
        }
    }
}
