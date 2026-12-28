use std::{hint::black_box, time::Instant};

fn main() {
    let paquetes = (0..1000)
        .map(|i| match i % 10 {
            0 => "com.anydesk.anydeskandroid".to_string(),
            1 => "com.google.android.marvin.talkback".to_string(),
            _ => format!("org.ejemplo.app{i}"),
        })
        .collect::<Vec<_>>();
    let inicio = Instant::now();
    for _ in 0..10000 {
        for paquete in &paquetes {
            black_box(dominio::clasificar(black_box(paquete.as_bytes())));
        }
    }
    println!("10 millones de clasificaciones en {:?}", inicio.elapsed());
}
