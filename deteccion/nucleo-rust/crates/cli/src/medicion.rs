//! Evalúa la medición que exporta la app de laboratorio. Sirve para contar falsos positivos.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;

use aplicacion::contrato::{self, ErrorContrato};
use aplicacion::{CatalogoIndicadores, EvaluadorReglas, SolicitudRevision, revisar};
use dominio::Fecha;

use crate::almacen::AlmacenEnArchivo;

/// Una línea por regla y app: hallazgo, pendiente o excluida. Al final, los totales por regla.
///
/// La primera línea del archivo describe la medición y se muestra tal cual. Las demás son observaciones del
/// contrato. Sin línea base, porque una medición no se compara con otra.
pub(crate) fn medir(
    reglas: &impl EvaluadorReglas,
    indicadores: &impl CatalogoIndicadores,
    hoy: Fecha,
    ruta: &Path,
) -> Result<String, Box<dyn Error>> {
    let mut lineas = BufReader::new(File::open(ruta)?);
    let resumen = String::from_utf8(leer_linea(&mut lineas)?.ok_or("la medición está vacía")?)?;
    if !resumen.contains("\"tipo\":\"medicion\"") || resumen.contains(|c: char| c.is_control()) {
        return Err("la primera línea no describe una medición".into());
    }
    let mut apps = Vec::new();
    let mut dispositivo = None;
    while let Some(linea) = leer_linea(&mut lineas)? {
        match contrato::leer_observacion_app(&linea) {
            Ok(app) => apps.push(app),
            Err(ErrorContrato::TipoInesperado) => {
                dispositivo = Some(contrato::leer_observacion_dispositivo(&linea)?);
            }
            Err(error) => return Err(error.into()),
        }
    }
    let solicitud = SolicitudRevision {
        analisis: BTreeMap::new(),
        paquete: None,
        apps,
        inventario: None,
        dispositivo,
        hoy,
        instante: None,
    };
    let informe = revisar(
        reglas,
        indicadores,
        &mut AlmacenEnArchivo::nuevo(None),
        &motor::GRAFO,
        solicitud,
    )?;

    let mut filas = Vec::new();
    for app in &informe.apps {
        let r = &app.resultado;
        filas.extend(r.hallazgos.iter().map(|h| (&h.regla.id, "hallazgo", app)));
        filas.extend(
            r.sin_comprobar
                .iter()
                .map(|s| (&s.regla.id, "pendiente", app)),
        );
        filas.extend(r.excluidas.iter().map(|e| (&e.regla.id, "excluida", app)));
    }
    filas.sort_by_key(|(regla, estado, app)| (*regla, *estado, &app.paquete));

    let mut salida = format!("{resumen}\n\nregla\testado\tpaquete\n");
    let mut totales = BTreeMap::new();
    for (regla, estado, app) in filas {
        salida += &format!("{}\t{estado}\t{}\n", regla.texto(), app.paquete.texto());
        *totales.entry((regla.texto(), estado)).or_insert(0_usize) += 1;
    }
    salida += &format!("\n{} apps evaluadas\n", informe.apps.len());
    for ((regla, estado), total) in totales {
        salida += &format!("{regla}\t{estado}\t{total}\n");
    }
    Ok(salida)
}

/// Lee como máximo el tamaño de una observación más un byte. `None` al terminar.
fn leer_linea(lineas: &mut impl BufRead) -> Result<Option<Vec<u8>>, Box<dyn Error>> {
    let limite = contrato::limites::OBSERVACION_BYTES as u64 + 1;
    let mut linea = Vec::new();
    if lineas.take(limite).read_until(b'\n', &mut linea)? == 0 {
        return Ok(None);
    }
    if linea.pop() != Some(b'\n') {
        return Err("una línea está cortada o es demasiado larga".into());
    }
    Ok(Some(linea))
}
