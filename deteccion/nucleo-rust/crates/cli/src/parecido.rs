//! Mide cuánto se parecen entre sí apps distintas, para fijar los umbrales de S05.

use std::fmt::Write;
use std::io::{BufRead, BufReader};
use std::path::Path;

use aplicacion::contrato::leer_observacion_app;
use dominio::ObservacionApp;
use similitud::{HuellaDeIcono, Nombre};

use crate::Resultado;

/// Reparto de las diferencias de icono y de los parecidos de nombre entre todas las parejas.
pub(crate) fn medir(archivo: &Path) -> Resultado<String> {
    let mut apps: Vec<ObservacionApp> = Vec::new();
    for linea in BufReader::new(std::fs::File::open(archivo)?).lines() {
        let linea = linea?;
        if !linea.trim().is_empty() {
            apps.push(leer_observacion_app(linea.as_bytes())?);
        }
    }
    let iconos: Vec<_> = (apps.iter())
        .filter_map(|a| Some((a, HuellaDeIcono::nueva(a.visible.icono.dato()?))))
        .collect();
    let lisos = iconos.iter().filter(|(_, h)| h.is_none()).count();
    let con_huella: Vec<_> = (iconos.iter())
        .filter_map(|(a, h)| h.map(|h| (*a, h)))
        .collect();
    let nombre = |a: &ObservacionApp| a.visible.nombre.dato().and_then(|n| Nombre::nuevo(n));
    let mut iconos_iguales = Vec::new();
    let mut tramos = [0usize; 11];
    let (mut ambos, mut parejas) = (0, 0);
    for (i, (a, ha)) in con_huella.iter().enumerate() {
        for (b, hb) in con_huella.iter().skip(i + 1) {
            parejas += 1;
            let d = ha.diferencia(*hb);
            if let Some(t) = tramos.get_mut((d / 10) as usize) {
                *t += 1;
            }
            if ha.se_parece(*hb) {
                iconos_iguales.push(format!(
                    "{d:>3}  {}  {}",
                    a.paquete.texto(),
                    b.paquete.texto()
                ));
                if let (Some(na), Some(nb)) = (nombre(a), nombre(b))
                    && (na.imita(&nb) || nb.imita(&na))
                {
                    ambos += 1;
                }
            }
        }
    }
    let mut t = format!(
        "{} apps con icono, {lisos} casi lisos sin huella, {parejas} parejas\n",
        iconos.len()
    );
    for (i, n) in tramos.iter().enumerate() {
        let _ = writeln!(t, "  diferencia {:>3} a {:>3}: {n}", i * 10, i * 10 + 9);
    }
    let _ = writeln!(
        t,
        "parejas con icono parecido: {}, y además el nombre: {ambos}",
        iconos_iguales.len()
    );
    for linea in iconos_iguales {
        let _ = writeln!(t, "  {linea}");
    }
    Ok(t)
}
