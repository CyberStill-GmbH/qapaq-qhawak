//! Formato en reposo de los análisis guardados. Solo se acepta la forma canónica que escribe el motor.

use std::collections::BTreeSet;

use dominio::{
    AnalisisApk, Aparicion, Cobertura, Fecha, Huella, Incrustado, Instante, Paquete, Pieza,
    Referencia, TipoIncrustado,
};
use serde::{Deserialize, Serialize};

use super::accesos::{certificados_a_json, certificados_de_json};
use super::{ErrorContrato, VERSION, escribir_documento, leer_documento, limites};
use crate::MAXIMO_APPS;
use crate::analisis::LimitesAnalisis;
use crate::cache::{AnalisisGuardado, CacheAnalisis, IdentidadApp, Versiones};

const TIPO: &str = "analisis_guardados";
const MAL: ErrorContrato = ErrorContrato::CampoInvalido("analisis");

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CacheJson {
    contrato: u64,
    tipo: String,
    apps: Vec<AppJson>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    agotadas: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AppJson {
    paquete: String,
    version: u64,
    actualizada: i64,
    certificados_sha256: Option<Vec<String>>,
    archivos_sha256: String,
    /// En el orden de [`numeros`].
    limites: [u64; 10],
    version_reglas: u64,
    version_indicadores: u64,
    version_motor: u32,
    dia: String,
    analisis: AnalisisJson,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AnalisisJson {
    motivos: Vec<String>,
    /// La base es `null`; las demás, su número.
    piezas: Vec<Option<u16>>,
    anomalias: Vec<String>,
    particularidades: Vec<String>,
    incrustados: Vec<IncrustadoJson>,
    vistas: Vec<(String, String)>,
    opaco: Vec<String>,
    diferencias: Vec<String>,
    datos_cifrados: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct IncrustadoJson {
    pieza: Option<u16>,
    ruta: String,
    tipo: String,
    paquete: Option<String>,
    tamano: u64,
    sha256: String,
}

fn numeros(l: &LimitesAnalisis) -> [u64; 10] {
    [
        l.piezas as u64,
        l.entradas as u64,
        l.bloque as u64,
        l.descomprimido,
        l.por_entrada,
        l.en_memoria as u64,
        u64::from(l.filas_dex),
        l.incrustados as u64,
        l.entropia_desde,
        u64::from(l.entropia_minima),
    ]
}

fn de_numeros(n: [u64; 10]) -> Result<LimitesAnalisis, ErrorContrato> {
    const MAL: ErrorContrato = ErrorContrato::CampoInvalido("limites");
    let [
        piezas,
        entradas,
        bloque,
        descomprimido,
        por_entrada,
        en_memoria,
        filas,
        incrustados,
        desde,
        minima,
    ] = n;
    let cabe = |n: u64| usize::try_from(n).map_err(|_| MAL);
    Ok(LimitesAnalisis {
        piezas: cabe(piezas)?,
        entradas: cabe(entradas)?,
        bloque: cabe(bloque)?,
        descomprimido,
        por_entrada,
        en_memoria: cabe(en_memoria)?,
        filas_dex: u32::try_from(filas).map_err(|_| MAL)?,
        incrustados: cabe(incrustados)?,
        entropia_desde: desde,
        entropia_minima: u32::try_from(minima).map_err(|_| MAL)?,
    })
}

const fn pieza_a_json(pieza: Pieza) -> Option<u16> {
    match pieza {
        Pieza::Base => None,
        Pieza::Division(n) => Some(n),
    }
}

fn pieza_de_json(pieza: Option<u16>) -> Pieza {
    pieza.map_or(Pieza::Base, Pieza::Division)
}

/// Nombres estables de cualquier enumeración del catálogo.
macro_rules! nombres {
    ($valores:expr) => {
        $valores.iter().map(|v| v.nombre().to_owned()).collect()
    };
}

/// El orden y las repeticiones los descarta después la forma canónica.
fn valores<T: Ord>(
    nombres: &[String],
    buscar: fn(&str) -> Option<T>,
) -> Result<BTreeSet<T>, ErrorContrato> {
    nombres.iter().map(|n| buscar(n).ok_or(MAL)).collect()
}

fn analisis_a_json(a: &AnalisisApk) -> AnalisisJson {
    AnalisisJson {
        motivos: nombres!(a.cobertura.motivos),
        piezas: a
            .cobertura
            .piezas
            .iter()
            .map(|p| pieza_a_json(*p))
            .collect(),
        anomalias: nombres!(a.anomalias),
        particularidades: nombres!(a.particularidades),
        incrustados: (a.incrustados.iter())
            .map(|i| IncrustadoJson {
                pieza: pieza_a_json(i.pieza),
                ruta: i.ruta.clone(),
                tipo: i.tipo.nombre().to_owned(),
                paquete: match &i.tipo {
                    TipoIncrustado::Apk(p) => p.as_ref().map(|p| p.texto().to_owned()),
                    _ => None,
                },
                tamano: i.tamano,
                sha256: i.sha256.to_string(),
            })
            .collect(),
        vistas: (a.vistas.iter())
            .map(|(r, como)| (r.nombre().to_owned(), como.nombre().to_owned()))
            .collect(),
        opaco: nombres!(a.opaco),
        diferencias: nombres!(a.diferencias),
        datos_cifrados: a.datos_cifrados,
    }
}

fn analisis_de_json(json: AnalisisJson) -> Result<AnalisisApk, ErrorContrato> {
    let vista = |(referencia, como): (String, String)| {
        let referencia = Referencia::desde_nombre(&referencia).ok_or(MAL)?;
        // Las demás se deducen: guardarlas sería afirmar lo que nadie vio.
        let como = [Aparicion::Metodo, Aparicion::Texto]
            .into_iter()
            .find(|a| a.nombre() == como)
            .ok_or(MAL)?;
        Ok::<_, ErrorContrato>((referencia, como))
    };
    Ok(AnalisisApk {
        cobertura: Cobertura {
            motivos: valores(&json.motivos, dominio::MotivoParcial::desde_nombre)?,
            piezas: json.piezas.into_iter().map(pieza_de_json).collect(),
        },
        anomalias: valores(&json.anomalias, dominio::Anomalia::desde_nombre)?,
        particularidades: valores(
            &json.particularidades,
            dominio::Particularidad::desde_nombre,
        )?,
        incrustados: (json.incrustados.into_iter())
            .map(incrustado)
            .collect::<Result<_, _>>()?,
        vistas: json
            .vistas
            .into_iter()
            .map(vista)
            .collect::<Result<_, _>>()?,
        opaco: valores(&json.opaco, dominio::CausaOpaca::desde_nombre)?,
        diferencias: valores(
            &json.diferencias,
            dominio::DiferenciaManifiesto::desde_nombre,
        )?,
        datos_cifrados: json.datos_cifrados,
    })
}

fn incrustado(json: IncrustadoJson) -> Result<Incrustado, ErrorContrato> {
    let paquete = json.paquete.map(|p| Paquete::nuevo(&p)).transpose()?;
    Ok(Incrustado {
        pieza: pieza_de_json(json.pieza),
        ruta: json.ruta,
        tipo: match json.tipo.as_str() {
            "apk" => TipoIncrustado::Apk(paquete),
            "dex" => TipoIncrustado::Dex,
            "elf" => TipoIncrustado::Elf,
            "zip_sin_abrir" => TipoIncrustado::ZipSinAbrir,
            _ => return Err(MAL),
        },
        tamano: json.tamano,
        sha256: Huella::desde_hex(&json.sha256)?,
    })
}

/// Escribe los análisis guardados. Falla si no caben: entonces no se guarda nada.
pub fn escribir_cache(cache: &CacheAnalisis) -> Result<Vec<u8>, ErrorContrato> {
    let apps = (cache.apps.iter())
        .map(|(paquete, g)| AppJson {
            paquete: paquete.texto().to_owned(),
            version: g.identidad.version,
            actualizada: g.identidad.actualizada.segundos(),
            certificados_sha256: certificados_a_json(Some(&g.identidad.certificados)),
            archivos_sha256: g.identidad.archivos.to_string(),
            limites: numeros(&g.limites),
            version_reglas: g.versiones.reglas,
            version_indicadores: g.versiones.indicadores,
            version_motor: g.versiones.motor,
            dia: g.dia.to_string(),
            analisis: analisis_a_json(&g.analisis),
        })
        .collect();
    let bytes = escribir_documento(&CacheJson {
        contrato: VERSION,
        tipo: TIPO.to_owned(),
        apps,
        agotadas: (cache.agotadas.iter())
            .map(|p| p.texto().to_owned())
            .collect(),
    })?;
    if bytes.len() > limites::CACHE_BYTES {
        return Err(ErrorContrato::DemasiadoGrande(limites::CACHE_BYTES));
    }
    Ok(bytes)
}

/// Lee los análisis guardados. Con cualquier error hay que descartarlos todos: solo cuesta repetirlos.
pub fn leer_cache(bytes: &[u8]) -> Result<CacheAnalisis, ErrorContrato> {
    let json: CacheJson = leer_documento(bytes, TIPO, limites::CACHE_BYTES)?;
    if json.apps.len() > MAXIMO_APPS || json.agotadas.len() > MAXIMO_APPS {
        return Err(ErrorContrato::FueraDeLimite("apps"));
    }
    let mut cache = CacheAnalisis::default();
    for app in json.apps {
        let certificados = certificados_de_json(app.certificados_sha256)?
            .ok_or(ErrorContrato::CampoInvalido("certificados_sha256"))?;
        let guardado = AnalisisGuardado {
            identidad: IdentidadApp {
                version: app.version,
                actualizada: Instante::nuevo(app.actualizada)?,
                certificados,
                archivos: Huella::desde_hex(&app.archivos_sha256)?,
            },
            limites: de_numeros(app.limites)?,
            versiones: Versiones {
                reglas: app.version_reglas,
                indicadores: app.version_indicadores,
                motor: app.version_motor,
            },
            dia: Fecha::desde_texto(&app.dia)?,
            analisis: analisis_de_json(app.analisis)?,
        };
        cache.apps.insert(Paquete::nuevo(&app.paquete)?, guardado);
    }
    for paquete in &json.agotadas {
        cache.agotadas.insert(Paquete::nuevo(paquete)?);
    }
    if escribir_cache(&cache)? != bytes {
        return Err(ErrorContrato::NoCanonico);
    }
    Ok(cache)
}
