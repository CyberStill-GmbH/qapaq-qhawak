//! Análisis de APK en laboratorio.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

use analisis_apk::{Analizador, ArchivoApk};
use aplicacion::contrato::escribir_analisis;
use aplicacion::{
    AppInstalada, Continuar, Control, ErrorLectura, FuenteApk, LimitesAnalisis, analizar_app,
};
use dominio::{Aparicion, InformadoPorAndroid, Lectura, LecturaAnalisis, Paquete, Referencia};

use crate::Resultado;

/// Límites de laboratorio, generosos a propósito para medir. Los de publicación están por decidir.
const LIMITES: LimitesAnalisis = LimitesAnalisis {
    piezas: 64,
    entradas: 65_535,
    bloque: 64 * 1024,
    descomprimido: 1 << 30,
    por_entrada: 512 << 20,
    en_memoria: 32 << 20,
    filas_dex: 2_000_000,
    incrustados: 64,
    entropia_desde: 64 * 1024,
    entropia_minima: 7950,
};

struct SinLimiteDeTiempo;
impl Control for SinLimiteDeTiempo {
    fn continuar(&self) -> Continuar {
        Continuar::Si
    }
}

/// APK sueltos en el ordenador, como si fueran una app instalada.
struct EnDisco {
    paquete: Paquete,
    rutas: Vec<PathBuf>,
}

impl AppInstalada for EnDisco {
    type Identidad = Vec<u64>;
    type Fuente = ArchivoApk;

    fn identidad(&self) -> Result<Vec<u64>, ErrorLectura> {
        self.abrir(&Vec::new())?
            .iter()
            .map(FuenteApk::tamano)
            .collect()
    }

    fn abrir(&self, _: &Vec<u64>) -> Result<Vec<ArchivoApk>, ErrorLectura> {
        self.rutas.iter().map(|r| ArchivoApk::abrir(r)).collect()
    }

    fn informado(&self) -> InformadoPorAndroid {
        InformadoPorAndroid::solo_paquete(self.paquete.clone())
    }
}

fn leer(paquete: &str, rutas: Vec<PathBuf>) -> Resultado<LecturaAnalisis> {
    let app = EnDisco {
        paquete: Paquete::nuevo(paquete)?,
        rutas,
    };
    Ok(analizar_app(
        &app,
        None,
        &Analizador,
        &LIMITES,
        &SinLimiteDeTiempo,
    ))
}

pub(crate) fn analizar(paquete: &str, base: &str, divisiones: &[&str]) -> Resultado<()> {
    let rutas = [base].iter().chain(divisiones).map(PathBuf::from).collect();
    std::io::stdout().write_all(&escribir_analisis(&leer(paquete, rutas)?)?)?;
    Ok(())
}

/// Resume una carpeta de APK sin decir de qué app es cada uno.
pub(crate) fn medir(carpeta: &Path) -> Resultado<()> {
    let mut rutas = Vec::new();
    for entrada in std::fs::read_dir(carpeta)? {
        let ruta = entrada?.path();
        if ruta.extension().is_some_and(|e| e == "apk") {
            rutas.push(ruta);
        }
    }
    rutas.sort();
    let mut cuentas: BTreeMap<String, usize> = BTreeMap::new();
    let mut tiempos = Vec::new();
    let mut total_bytes = 0;
    for ruta in &rutas {
        let bytes = std::fs::metadata(ruta)?.len();
        let inicio = Instant::now();
        let lectura = leer("desconocido", vec![ruta.clone()])?;
        tiempos.push((inicio.elapsed().as_millis(), bytes));
        total_bytes += bytes;
        let mut contar = |que: String| *cuentas.entry(que).or_default() += 1;
        let Lectura::Presente(a) = &lectura else {
            contar("no_comprobable".to_owned());
            continue;
        };
        for x in &a.anomalias {
            contar(format!("anomalia.{}", x.nombre()));
        }
        for x in &a.particularidades {
            contar(format!("particularidad.{}", x.nombre()));
        }
        for x in &a.opaco {
            contar(format!("opaco.{}", x.nombre()));
        }
        for x in &a.cobertura.motivos {
            contar(format!("parcial.{}", x.nombre()));
        }
        for &r in Referencia::TODOS {
            let aparicion = a.referencia(r);
            if matches!(aparicion, Aparicion::Metodo | Aparicion::Texto) {
                contar(format!("codigo.{}.{}", r.nombre(), aparicion.nombre()));
            }
        }
        if !a.incrustados.is_empty() {
            contar("con_incrustados".to_owned());
        }
        if a.datos_cifrados {
            contar("datos_cifrados".to_owned());
        }
    }
    tiempos.sort_unstable();
    println!("apk: {}, bytes: {total_bytes}", rutas.len());
    for (nombre, por_ciento) in [("mediana", 50), ("p95", 95), ("máximo", 100)] {
        if let Some((ms, bytes)) = tiempos.get((tiempos.len() * por_ciento / 100).saturating_sub(1))
        {
            println!("tiempo {nombre}: {ms} ms, de un archivo de {bytes} bytes");
        }
    }
    for (que, cuantas) in cuentas {
        println!("{que}: {cuantas}");
    }
    Ok(())
}
