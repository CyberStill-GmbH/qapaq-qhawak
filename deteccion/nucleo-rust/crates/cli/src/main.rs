//! `qhawak-lab`, herramienta de laboratorio. No forma parte de la app.
#![forbid(unsafe_code)]
#![allow(clippy::print_stdout, clippy::print_stderr)]

mod almacen;

use std::error::Error;
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use aplicacion::contrato::{self, ErrorContrato};
use aplicacion::{SolicitudRevision, revisar};
use dominio::Fecha;
use reglas::{ConjuntoReglas, compilador, escribir_paquete, leer_paquete};

use almacen::AlmacenEnArchivo;

const USO: &str = "Uso:
  qhawak-lab compilar <carpeta-yaml> <version> <paquete.json>
  qhawak-lab verificar <paquete.json>
  qhawak-lab catalogo <carpeta-yaml>
  qhawak-lab evaluar <paquete.json> <AAAA-MM-DD> [--linea-base <archivo>] [--inventario-completo] <observacion.json>...";

type Resultado<T> = Result<T, Box<dyn Error>>;

fn main() -> ExitCode {
    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    match ejecutar(&argumentos) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

fn ejecutar(argumentos: &[String]) -> Resultado<()> {
    let argumentos: Vec<&str> = argumentos.iter().map(String::as_str).collect();
    match argumentos.as_slice() {
        ["compilar", carpeta, version, salida] => {
            let conjunto = compilar(Path::new(carpeta), version.parse()?)?;
            std::fs::write(salida, escribir_paquete(&conjunto)?)?;
            println!("{} reglas compiladas", conjunto.reglas().len());
            Ok(())
        }
        ["verificar", paquete] => {
            let conjunto = abrir_paquete(Path::new(paquete))?;
            println!(
                "Paquete válido: versión {}, {} reglas",
                conjunto.version(),
                conjunto.reglas().len()
            );
            Ok(())
        }
        ["catalogo", carpeta] => {
            print!(
                "{}",
                compilador::catalogo(&compilar(Path::new(carpeta), 1)?)
            );
            Ok(())
        }
        ["evaluar", paquete, fecha, resto @ ..] => evaluar(paquete, fecha, resto),
        _ => Err(USO.into()),
    }
}

/// Lee como máximo `limite + 1` bytes, para que el lector del formato detecte el exceso.
fn leer(ruta: &Path, limite: usize) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(ruta)?
        .take(limite as u64 + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn abrir_paquete(ruta: &Path) -> Resultado<ConjuntoReglas> {
    Ok(leer_paquete(&leer(ruta, reglas::limites::PAQUETE_BYTES)?)?)
}

fn compilar(carpeta: &Path, version: u64) -> Resultado<ConjuntoReglas> {
    let mut archivos = Vec::new();
    for entrada in std::fs::read_dir(carpeta)? {
        let ruta = entrada?.path();
        if ruta.extension().is_some_and(|e| e == "yaml") {
            let nombre = ruta
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or("nombre de archivo no válido")?
                .to_owned();
            archivos.push((nombre, leer(&ruta, compilador::ARCHIVO_BYTES)?));
        } else if ruta.file_name().is_none_or(|n| n != "README.md") {
            // Ignorarlo en silencio podría dejar fuera una regla, por ejemplo un «.yml».
            return Err(format!("archivo inesperado: {}", ruta.display()).into());
        }
    }
    // Ordenar hace que, si hay varios errores, siempre se informe el mismo.
    archivos.sort();
    let archivos = archivos.iter().map(|(n, b)| (n.as_str(), b.as_slice()));
    Ok(compilador::compilar(version, archivos)?)
}

fn evaluar(paquete: &str, fecha: &str, resto: &[&str]) -> Resultado<()> {
    let conjunto = abrir_paquete(Path::new(paquete))?;
    let mut linea_base: Option<PathBuf> = None;
    let mut inventario_completo = false;
    let mut apps = Vec::new();
    let mut dispositivo = None;
    let mut resto = resto.iter();
    while let Some(&argumento) = resto.next() {
        match argumento {
            "--linea-base" => linea_base = Some(resto.next().ok_or(USO)?.into()),
            "--inventario-completo" => inventario_completo = true,
            ruta => {
                let con_archivo = |e: ErrorContrato| format!("{ruta}: {e}");
                let bytes = leer(Path::new(ruta), contrato::limites::OBSERVACION_BYTES)?;
                match contrato::leer_observacion_app(&bytes) {
                    Ok(app) => apps.push(app),
                    Err(ErrorContrato::TipoInesperado) => {
                        let leida =
                            contrato::leer_observacion_dispositivo(&bytes).map_err(con_archivo)?;
                        if dispositivo.replace(leida).is_some() {
                            return Err("hay más de una observación del dispositivo".into());
                        }
                    }
                    Err(error) => return Err(con_archivo(error).into()),
                }
            }
        }
    }
    if apps.is_empty() && dispositivo.is_none() {
        return Err(USO.into());
    }
    let solicitud = SolicitudRevision {
        inventario: inventario_completo.then(|| apps.iter().map(|a| a.paquete.clone()).collect()),
        apps,
        dispositivo,
        hoy: Fecha::desde_texto(fecha)?,
    };
    let informe = revisar(
        &conjunto,
        &mut AlmacenEnArchivo::nuevo(linea_base),
        solicitud,
    )?;
    std::io::stdout().write_all(&contrato::escribir_informe(&informe)?)?;
    Ok(())
}
