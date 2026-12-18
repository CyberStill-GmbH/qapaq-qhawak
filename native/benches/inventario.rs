//! Microbenchmark del cotejo de identificadores y del lote JNI, sin la copia de la frontera JNI.
#![allow(clippy::print_stdout)] // El benchmark informa por la salida estándar.

use std::{hint::black_box, time::Instant};

/// Inventario sintético: un 10 % de control remoto, un 10 % de accesibilidad y el resto desconocido.
fn inventario() -> Vec<String> {
    (0..1000)
        .map(|i| match i % 10 {
            0 => "com.anydesk.anydeskandroid".to_string(),
            1 => "com.google.android.marvin.talkback".to_string(),
            _ => format!("org.ejemplo.app{i}"),
        })
        .collect()
}

fn main() {
    let paquetes = inventario();

    let inicio = Instant::now();
    for _ in 0..10_000 {
        for paquete in &paquetes {
            black_box(qhawak::clasificar(black_box(paquete.as_bytes())));
        }
    }
    println!("10 millones de clasificaciones en {:?}", inicio.elapsed());

    // Mismo trabajo con el formato del lote JNI, sin la copia de la frontera JNI.
    let lote = paquetes.join("\0").into_bytes();
    let inicio = Instant::now();
    for _ in 0..10_000 {
        black_box(qhawak::clasificar_lote(black_box(&lote)));
    }
    println!("10 000 lotes de 1000 paquetes en {:?}", inicio.elapsed());
}
