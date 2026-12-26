//! Recorrido completo: compilar, verificar y evaluar. El informe debe ser idéntico al ejemplo publicado.
#![allow(missing_docs, clippy::unwrap_used)]

use std::path::PathBuf;
use std::process::{Command, Output};

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn lab(argumentos: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_qhawak-lab"))
        .args(argumentos)
        .output()
        .unwrap()
}

#[test]
fn el_informe_coincide_con_el_ejemplo_del_contrato() {
    let paquete = std::env::temp_dir().join(format!("qhawak-paquete-{}.json", std::process::id()));
    let paquete = paquete.to_str().unwrap();
    let indicadores =
        std::env::temp_dir().join(format!("qhawak-indicadores-{}.json", std::process::id()));
    let indicadores = indicadores.to_str().unwrap();
    let firmas = raiz().join("../firmas/tests/datos");
    let yaml = raiz().join("../reglas/tests/datos");
    let ejemplos = raiz().join("../../../contratos/v1/ejemplos/validos");
    let ejemplo = |nombre: &str| ejemplos.join(nombre).to_str().unwrap().to_owned();

    assert!(
        lab(&[
            "compilar",
            yaml.to_str().unwrap(),
            "3",
            "laboratorio",
            paquete
        ])
        .status
        .success()
    );
    assert!(
        lab(&["indicadores", firmas.to_str().unwrap(), "2", indicadores])
            .status
            .success()
    );
    let verificar = |canal| {
        lab(&["verificar", paquete, indicadores, canal])
            .status
            .success()
    };
    assert!(verificar("laboratorio"));
    assert!(!verificar("publicacion"));
    let archivos = [
        "app-completa.json",
        "app-incompleta.json",
        "dispositivo.json",
    ]
    .map(ejemplo);
    let evaluar = |orden: [usize; 3]| {
        let mut argumentos = vec!["evaluar", paquete, indicadores, "2026-12-26"];
        argumentos.extend(
            orden
                .iter()
                .filter_map(|&i| archivos.get(i))
                .map(String::as_str),
        );
        let salida = lab(&argumentos);
        assert!(salida.status.success());
        salida.stdout
    };
    let informe = evaluar([0, 1, 2]);
    assert_eq!(
        informe,
        evaluar([2, 1, 0]),
        "el orden de las entradas influye"
    );
    std::fs::remove_file(paquete).unwrap();
    std::fs::remove_file(indicadores).unwrap();
    assert_eq!(informe, std::fs::read(ejemplo("informe.json")).unwrap());
}

#[test]
fn una_entrada_invalida_termina_con_error_sin_informe() {
    let malo = raiz().join("../../../contratos/v1/ejemplos/invalidos/paquete-invalido.json");
    let salida = lab(&["verificar", malo.to_str().unwrap(), malo.to_str().unwrap()]);
    assert_eq!(salida.status.code(), Some(2));
    assert!(salida.stdout.is_empty());
}
