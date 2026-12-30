//! La medición exportada por la app de laboratorio, con las reglas y los indicadores del repositorio.
#![allow(missing_docs, clippy::unwrap_used)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const RESUMEN: &str = r#"{"contrato":1,"tipo":"medicion","entorno":"emulador"}"#;

fn lab(argumentos: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_qhawak-lab"))
        .args(argumentos)
        .output()
        .unwrap()
}

/// Una app instalada por ADB con accesibilidad, superposición y notificaciones.
fn app(paquete: &str, notificaciones: &str) -> String {
    let huella = |n: usize| format!(r#"{{"estado":"presente","valor":["{}"]}}"#, "e".repeat(n));
    let shell = r#"{"estado":"presente","valor":"com.android.shell"}"#;
    let mut senales: Vec<String> = [
        "accesibilidad.activo",
        "superposicion.declarado",
        "app.iniciador_del_sistema",
    ]
    .iter()
    .map(|s| format!(r#"{{"senal":"{s}","estado":"presente"}}"#))
    .collect();
    for s in [
        "sms.concedido",
        "app.app_del_sistema",
        "app.gestionada_por_mdm",
    ] {
        senales.push(format!(r#"{{"senal":"{s}","estado":"ausente"}}"#));
    }
    senales.push(format!(
        r#"{{"senal":"notificaciones.activo",{notificaciones}}}"#
    ));
    format!(
        r#"{{"contrato":1,"tipo":"observacion_app","paquete":"{paquete}","version_codigo":{{"estado":"presente","valor":1}},"etiqueta":{{"estado":"ausente"}},"instalador":{shell},"iniciador":{shell},"iniciador_certificados_sha256":{},"certificados_sha256":{},"certificados_sha1":{},"senales":[{}]}}"#,
        huella(64),
        huella(64),
        huella(40),
        senales.join(",")
    )
}

fn medir(nombre: &str, contenido: &str) -> Output {
    let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let carpeta = Path::new(env!("CARGO_TARGET_TMPDIR")).join(nombre);
    std::fs::create_dir_all(&carpeta).unwrap();
    let ruta = |n: &str| carpeta.join(n).to_str().unwrap().to_owned();
    let (reglas, indicadores, medicion) = (ruta("r.json"), ruta("i.json"), ruta("m.jsonl"));
    let del_repositorio = |n: &str| raiz.join(n).to_str().unwrap().to_owned();
    assert!(
        lab(&[
            "compilar",
            &del_repositorio("reglas"),
            "1",
            "laboratorio",
            &reglas
        ])
        .status
        .success()
    );
    assert!(
        lab(&["indicadores", &del_repositorio("firmas"), "1", &indicadores])
            .status
            .success()
    );
    std::fs::write(&medicion, contenido).unwrap();
    lab(&["medir", &reglas, &indicadores, "2026-12-26", &medicion])
}

#[test]
fn cuenta_hallazgos_y_pendientes_por_regla() {
    let salida = medir(
        "cuenta",
        &format!(
            "{RESUMEN}\n{}\n{}\n",
            app("pe.ejemplo.uno", r#""estado":"presente""#),
            app(
                "pe.ejemplo.dos",
                r#""estado":"no_comprobable","motivo":"error_lectura""#
            )
        ),
    );
    let texto = String::from_utf8(salida.stdout).unwrap();
    assert!(texto.starts_with(RESUMEN), "{texto}");
    for esperado in [
        "TRO-01\thallazgo\tpe.ejemplo.uno\n",
        "TRO-01\tpendiente\tpe.ejemplo.dos\n",
        "\n2 apps evaluadas\n",
        "TRO-01\thallazgo\t1\n",
        "TRO-01\tpendiente\t1\n",
    ] {
        assert!(texto.contains(esperado), "falta {esperado:?} en\n{texto}");
    }
}

#[test]
fn rechaza_una_medicion_cortada_o_ajena() {
    let entera = app("pe.ejemplo.uno", r#""estado":"presente""#);
    for (nombre, contenido) in [
        ("vacia", String::new()),
        ("sin-resumen", format!("{entera}\n")),
        ("cortada", format!("{RESUMEN}\n{entera}")),
        ("basura", format!("{RESUMEN}\n{{}}\n")),
        ("larga", format!("{RESUMEN}\n{}\n", " ".repeat(70_000))),
    ] {
        assert!(!medir(nombre, &contenido).status.success(), "{nombre}");
    }
}
