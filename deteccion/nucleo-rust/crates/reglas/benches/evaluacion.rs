//! Mediciones sin dependencias. Las reglas son sintéticas: miden el motor, no la detección.
#![allow(
    missing_docs,
    clippy::print_stdout,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use std::hint::black_box;
use std::time::{Duration, Instant};

use aplicacion::EvaluadorReglas;
use aplicacion::contrato::leer_observacion_app;
use dominio::{
    Ambito, Clasificacion, Confianza, Gravedad, Guia, IdRegla, IdSenal, Lectura, Senales,
};
use reglas::{Canal, Condicion, ConjuntoReglas, Estado, Regla, escribir_paquete, leer_paquete};

fn regla(numero: usize, senales: &[IdSenal]) -> Regla {
    let toma = |i: usize| Condicion::Senal(senales[(numero * 7 + i * 5) % senales.len()]);
    Regla {
        id: IdRegla::nuevo(&format!("PRU-{numero:03}")).unwrap(),
        version: 1,
        estado: Estado::Activa,
        titulo: "Regla sintética".to_owned(),
        clasificacion: Clasificacion::Revisar,
        gravedad: Gravedad::Media,
        confianza: Confianza::Baja,
        guia: Guia::RevisarEnAjustes,
        tecnicas: vec!["T1417".to_owned()],
        explicacion: "Texto de una longitud parecida a la de una explicación real. "
            .repeat(4)
            .trim()
            .to_owned(),
        falsos_positivos: vec!["Caso legítimo de ejemplo.".to_owned(); 1],
        condicion: Condicion::Todas(vec![
            toma(0),
            Condicion::Alguna(vec![toma(1), toma(2)]),
            Condicion::AlMenos {
                cantidad: 2,
                de: vec![toma(3), toma(4), toma(5)],
            },
        ]),
        salvo: vec![],
        sustituye: vec![],
        variante: None,
        tienda_verificada: None,
    }
}

/// Mediana y percentil 95 de 200 muestras.
fn medir(nombre: &str, mut operacion: impl FnMut()) {
    let mut muestras: Vec<Duration> = (0..220)
        .map(|_| {
            let inicio = Instant::now();
            operacion();
            inicio.elapsed()
        })
        .skip(20)
        .collect();
    muestras.sort();
    println!(
        "{nombre:<52} mediana {:>10.1?}  p95 {:>10.1?}",
        muestras[100], muestras[190]
    );
}

fn main() {
    let ids: Vec<_> = IdSenal::todas()
        .filter(|s| s.ambito() == Ambito::App && !matches!(s, IdSenal::Identidad(_)))
        .collect();
    let mut senales = Senales::default();
    for (i, &id) in ids.iter().enumerate() {
        let valor = if i % 3 == 0 {
            Lectura::Ausente
        } else {
            Lectura::Presente(())
        };
        senales.fijar(id, valor);
    }
    let observacion = {
        let lista: Vec<_> = ids
            .iter()
            .filter(|s| !s.es_derivada())
            .map(|s| format!(r#"{{"senal":"{}","estado":"presente"}}"#, s.nombre()))
            .collect();
        format!(
            r#"{{"contrato":1,"tipo":"observacion_app","paquete":"pe.ejemplo.app","version_codigo":{{"estado":"presente","valor":1}},"etiqueta":{{"estado":"ausente"}},"instalador":{{"estado":"ausente"}},"certificados_sha256":{{"estado":"presente","valor":["{}"]}},"certificados_sha1":{{"estado":"presente","valor":["{}"]}},"senales":[{}]}}"#,
            "a".repeat(64),
            "b".repeat(40),
            lista.join(",")
        )
    };

    for cantidad in [20, 100, 500] {
        let reglas: Vec<_> = (0..cantidad).map(|n| regla(n, &ids)).collect();
        let conjunto = ConjuntoReglas::nuevo(1, Canal::Laboratorio, reglas).unwrap();
        let paquete = escribir_paquete(&conjunto).unwrap();
        println!("\n{cantidad} reglas · paquete de {} bytes", paquete.len());
        medir("  leer y validar el paquete", || {
            black_box(leer_paquete(black_box(&paquete), Canal::Laboratorio).unwrap());
        });
        medir("  evaluar 1 app", || {
            black_box(conjunto.evaluar(Ambito::App, black_box(&senales)));
        });
        medir("  evaluar 500 apps", || {
            for _ in 0..500 {
                black_box(conjunto.evaluar(Ambito::App, black_box(&senales)));
            }
        });
    }
    println!("\nObservación de {} bytes", observacion.len());
    medir("  leer y validar 1 observación", || {
        black_box(leer_observacion_app(black_box(observacion.as_bytes())).unwrap());
    });
}
