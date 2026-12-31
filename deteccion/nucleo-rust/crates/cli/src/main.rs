//! `qhawak-lab`, herramienta de laboratorio. No forma parte de la app.
#![forbid(unsafe_code)]
#![allow(clippy::print_stdout, clippy::print_stderr)]

mod almacen;
mod apk;
mod guias;
mod medicion;
mod paquetes;
mod parecido;
mod trazabilidad;

use std::collections::BTreeMap;
use std::error::Error;
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use aplicacion::CatalogoIndicadores;
use aplicacion::contrato::{self, ErrorContrato};
use aplicacion::{SolicitudRevision, revisar};
use dominio::Fecha;
use firmas::compilador::{Fuentes, contar, importar};
use firmas::{Indicadores, escribir_indicadores, leer_indicadores};
use reglas::familias::{self, Familia};
use reglas::{Canal, ConjuntoReglas, ErrorPaquete, compilador, escribir_paquete, leer_paquete};

use almacen::AlmacenEnArchivo;
use paquetes::Telefono;

const USO: &str = "Uso:
  qhawak-lab compilar <carpeta-yaml> <version> <laboratorio|publicacion> <reglas.json>
  qhawak-lab indicadores <carpeta-firmas> <version> <indicadores.json>
  qhawak-lab verificar <reglas.json> <indicadores.json> <laboratorio|publicacion>
  qhawak-lab empaquetar <reglas.json> <indicadores.json> <emitido> <vence> <paquete>
  qhawak-lab mensaje <paquete> <paquete-anterior> <mensaje-por-firmar> [<clave-publica.bin> <aprobacion.bin>]...
  qhawak-lab sellar <paquete> <paquete-anterior> <clave-publica.bin> <firma.bin> <paquete-firmado> [<clave-publica.bin> <aprobacion.bin>]...
  qhawak-lab excepcion <paquete> <paquete-anterior> <mensaje-por-aprobar>
  qhawak-lab instalar <paquete-incluido> <claves|ninguna> <carpeta> <AAAA-MM-DD> <paquete-firmado>
  qhawak-lab abrir <paquete-incluido> <claves|ninguna> <carpeta> <AAAA-MM-DD>
  qhawak-lab catalogo <carpeta-yaml>
  qhawak-lab cadenas <carpeta-yaml>
  qhawak-lab guias
  qhawak-lab medir-parecido <iconos.jsonl>
  qhawak-lab familias <carpeta-familias> <carpeta-yaml>
  qhawak-lab evaluar <reglas.json> <indicadores.json> <AAAA-MM-DD> [--linea-base <archivo>] [--inventario-completo] <observacion.json>...
  qhawak-lab medir <reglas.json> <indicadores.json> <AAAA-MM-DD> <medicion.jsonl>
  qhawak-lab apk <paquete> <base.apk> [<division.apk>...]
  qhawak-lab medir-apk <carpeta-con-apk>
  qhawak-lab trazabilidad <carpeta deteccion>
  git log --format='%x01%h %s%n%b%x02' --name-only … | qhawak-lab revisar-commits <carpeta deteccion>";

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
        ["compilar", carpeta, version, canal, salida] => {
            let canal = Canal::desde_nombre(canal).ok_or(USO)?;
            let conjunto = compilar(Path::new(carpeta), version.parse()?, canal)?;
            if conjunto.reglas().is_empty() {
                return Err("ninguna regla para ese canal".into());
            }
            std::fs::write(salida, escribir_paquete(&conjunto)?)?;
            println!("{} reglas compiladas", conjunto.reglas().len());
            Ok(())
        }
        ["indicadores", carpeta, version, salida] => {
            let indicadores = importar_carpeta(Path::new(carpeta), version.parse()?)?;
            std::fs::write(salida, escribir_indicadores(&indicadores)?)?;
            Ok(())
        }
        ["verificar", reglas, indicadores, canal] => {
            let canal = Canal::desde_nombre(canal).ok_or(USO)?;
            let bytes = leer(Path::new(reglas), reglas::limites::PAQUETE_BYTES)?;
            let conjunto = leer_paquete(&bytes, canal)?;
            let indicadores = abrir_indicadores(Path::new(indicadores))?;
            println!(
                "Reglas válidas: versión {}, canal {}, {} reglas",
                conjunto.version(),
                conjunto.canal().nombre(),
                conjunto.reglas().len()
            );
            println!(
                "Indicadores válidos: versión {}, {} familias, {} tiendas",
                indicadores.version(),
                indicadores.familias().len(),
                indicadores.tiendas().len()
            );
            Ok(())
        }
        ["empaquetar", reglas, indicadores, emitido, vence, salida] => {
            paquetes::empaquetar(reglas, indicadores, emitido, vence, salida)
        }
        ["mensaje", paquete, anterior, salida, aprobaciones @ ..] => {
            paquetes::mensaje(paquete, anterior, salida, aprobaciones)
        }
        [
            "sellar",
            paquete,
            anterior,
            clave,
            firma,
            salida,
            aprobaciones @ ..,
        ] => paquetes::sellar([paquete, anterior, clave, firma, salida], aprobaciones),
        ["excepcion", paquete, anterior, salida] => paquetes::excepcion(paquete, anterior, salida),
        ["instalar", incluido, claves, carpeta, hoy, paquete] => {
            Telefono::nuevo(incluido, claves, carpeta, hoy)?.instalar(paquete)
        }
        ["abrir", incluido, claves, carpeta, hoy] => {
            Telefono::nuevo(incluido, claves, carpeta, hoy)?.abrir()
        }
        ["catalogo", carpeta] => {
            print!("{}", fuentes(Path::new(carpeta), 1)?.catalogo());
            Ok(())
        }
        ["cadenas", carpeta] => {
            print!("{}", fuentes(Path::new(carpeta), 1)?.cadenas());
            Ok(())
        }
        ["familias", carpeta, reglas] => {
            print!("{}", de_familias(Path::new(carpeta), Path::new(reglas))?);
            Ok(())
        }
        ["medir-parecido", archivo] => {
            print!("{}", parecido::medir(Path::new(archivo))?);
            Ok(())
        }
        ["guias"] => {
            print!("{}", guias::documento());
            Ok(())
        }
        ["evaluar", reglas, indicadores, fecha, resto @ ..] => {
            evaluar(reglas, indicadores, fecha, resto)
        }
        ["medir", reglas, indicadores, fecha, archivo] => {
            let (reglas, indicadores) = (
                abrir_reglas(Path::new(reglas))?,
                abrir_indicadores(Path::new(indicadores))?,
            );
            let hoy = Fecha::desde_texto(fecha)?;
            print!(
                "{}",
                medicion::medir(&reglas, &indicadores, hoy, Path::new(archivo))?
            );
            Ok(())
        }
        ["apk", paquete, base, divisiones @ ..] => apk::analizar(paquete, base, divisiones),
        ["trazabilidad", raiz] => trazabilidad::trazabilidad(Path::new(raiz)),
        ["revisar-commits", raiz] => trazabilidad::revisar_commits(Path::new(raiz)),
        ["medir-apk", carpeta] => apk::medir(Path::new(carpeta)),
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

/// El laboratorio abre los dos canales. La app debe exigir el suyo.
fn abrir_reglas(ruta: &Path) -> Resultado<ConjuntoReglas> {
    let bytes = leer(ruta, reglas::limites::PAQUETE_BYTES)?;
    match leer_paquete(&bytes, Canal::Laboratorio) {
        Err(ErrorPaquete::CanalDistinto) => Ok(leer_paquete(&bytes, Canal::Publicacion)?),
        otro => Ok(otro?),
    }
}

fn abrir_indicadores(ruta: &Path) -> Resultado<Indicadores> {
    Ok(leer_indicadores(&leer(
        ruta,
        firmas::limites::PAQUETE_BYTES,
    )?)?)
}

fn importar_carpeta(carpeta: &Path, version: u64) -> Resultado<Indicadores> {
    let abrir = |ruta: PathBuf| leer(&ruta, firmas::compilador::ARCHIVO_BYTES);
    let fuente = carpeta.join("stalkerware-indicators");
    let (espionaje, supervision, procedencia, reclasificacion, tiendas) = (
        abrir(fuente.join("ioc.yaml"))?,
        abrir(fuente.join("watchware.yaml"))?,
        abrir(fuente.join("fuente.yaml"))?,
        abrir(carpeta.join("reclasificacion.yaml"))?,
        abrir(carpeta.join("tiendas.yaml"))?,
    );
    let fuentes = Fuentes {
        espionaje: &espionaje,
        supervision: &supervision,
        fuente: &procedencia,
        reclasificacion: &reclasificacion,
        tiendas: &tiendas,
    };
    for (nombre, t) in ["Espionaje", "Supervisión"]
        .into_iter()
        .zip(contar(fuentes)?)
    {
        println!(
            "{nombre}: {} familias; {} con paquete y certificado, {} solo paquete, {} solo certificado, {} sin ninguno",
            t.familias, t.paquete_y_certificado, t.solo_paquete, t.solo_certificado, t.ninguno
        );
    }
    Ok(importar(version, fuentes)?)
}

/// Valida las fichas y ejecuta sus comportamientos con todas las reglas.
fn de_familias(carpeta: &Path, reglas: &Path) -> Resultado<String> {
    let conjunto = compilar(reglas, 1, Canal::Laboratorio)?;
    let mut rutas: Vec<_> = (std::fs::read_dir(carpeta)?)
        .map(|e| e.map(|e| e.path()))
        .collect::<Result<_, _>>()?;
    rutas.sort();
    let mut fichas = Vec::new();
    for ruta in rutas {
        let nombre = (ruta.file_name().and_then(|n| n.to_str())).ok_or("nombre no válido")?;
        let ficha = Familia::leer(nombre, &leer(&ruta, compilador::ARCHIVO_BYTES)?)?;
        ficha.comprobar(&conjunto)?;
        fichas.push(ficha);
    }
    Ok(familias::documento(&fichas))
}

fn compilar(carpeta: &Path, version: u64, canal: Canal) -> Resultado<ConjuntoReglas> {
    Ok(fuentes(carpeta, version)?.para(canal)?)
}

/// Lee las reglas de `carpeta` y las cadenas de su carpeta `cadenas`.
fn fuentes(carpeta: &Path, version: u64) -> Resultado<compilador::Fuentes> {
    let mut archivos = Vec::new();
    let cadenas = carpeta.join("cadenas");
    let mut entradas: Vec<_> = std::fs::read_dir(carpeta)?.collect::<Result<_, _>>()?;
    if cadenas.is_dir() {
        entradas.retain(|e| e.path() != cadenas);
        for entrada in std::fs::read_dir(&cadenas)? {
            entradas.push(entrada?);
        }
    }
    for entrada in entradas {
        let ruta = entrada.path();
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
    Ok(compilador::Fuentes::nuevas(version, archivos)?)
}

fn evaluar(reglas: &str, indicadores: &str, fecha: &str, resto: &[&str]) -> Resultado<()> {
    let conjunto = abrir_reglas(Path::new(reglas))?;
    let indicadores = abrir_indicadores(Path::new(indicadores))?;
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
        analisis: BTreeMap::new(),
        paquete: None,
        inventario: inventario_completo.then(|| apps.iter().map(|a| a.paquete.clone()).collect()),
        apps,
        dispositivo,
        hoy: Fecha::desde_texto(fecha)?,
        instante: None,
    };
    let informe = revisar(
        &conjunto,
        &indicadores,
        &mut AlmacenEnArchivo::nuevo(linea_base),
        &motor::GRAFO,
        solicitud,
    )?;
    std::io::stdout().write_all(&contrato::escribir_informe(&informe)?)?;
    Ok(())
}
