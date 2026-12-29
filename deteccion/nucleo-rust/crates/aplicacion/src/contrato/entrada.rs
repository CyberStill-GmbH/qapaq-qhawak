//! Observaciones del recolector.

use std::collections::BTreeSet;

use dominio::{
    Ambito, Fecha, Huella, IdSenal, InstalacionApp, Instante, Lectura, Motivo, ObservacionApp,
    ObservacionDispositivo, Paquete, Senales,
};
use serde::Deserialize;

use super::{ErrorContrato, LecturaJson, detalle, leer_documento, limites, sin_null};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SenalJson {
    senal: String,
    estado: String,
    #[serde(default, deserialize_with = "sin_null")]
    motivo: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AppJson {
    #[serde(rename = "contrato")]
    _contrato: u64,
    #[serde(rename = "tipo")]
    _tipo: String,
    paquete: String,
    version_codigo: LecturaJson<u64>,
    etiqueta: LecturaJson<String>,
    instalador: LecturaJson<String>,
    #[serde(default, deserialize_with = "sin_null")]
    iniciador: Option<LecturaJson<String>>,
    #[serde(default, deserialize_with = "sin_null")]
    iniciador_certificados_sha256: Option<LecturaJson<Vec<String>>>,
    certificados_sha256: LecturaJson<Vec<String>>,
    #[serde(default, deserialize_with = "sin_null")]
    certificados_anteriores_sha256: Option<LecturaJson<Vec<String>>>,
    certificados_sha1: LecturaJson<Vec<String>>,
    senales: Vec<SenalJson>,
    #[serde(default, deserialize_with = "sin_null")]
    instalada: Option<LecturaJson<i64>>,
    #[serde(default, deserialize_with = "sin_null")]
    actualizada: Option<LecturaJson<i64>>,
    #[serde(default, deserialize_with = "sin_null")]
    habilitada: Option<LecturaJson<bool>>,
    #[serde(default, deserialize_with = "sin_null")]
    accesibilidad_servicios: Option<LecturaJson<detalle::ServiciosJson>>,
    #[serde(default, deserialize_with = "sin_null")]
    nfc_detalle: Option<detalle::NfcJson>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DispositivoJson {
    #[serde(rename = "contrato")]
    _contrato: u64,
    #[serde(rename = "tipo")]
    _tipo: String,
    nivel_api: u16,
    parche_seguridad: LecturaJson<String>,
    senales: Vec<SenalJson>,
}

/// Lee una observación de app.
pub fn leer_observacion_app(bytes: &[u8]) -> Result<ObservacionApp, ErrorContrato> {
    let json: AppJson = leer_documento(bytes, "observacion_app", limites::OBSERVACION_BYTES)?;
    Ok(ObservacionApp {
        paquete: Paquete::nuevo(&json.paquete)?,
        version_codigo: siempre_existe(
            json.version_codigo.convertir("version_codigo", Ok)?,
            "version_codigo",
        )?,
        etiqueta: json.etiqueta.convertir("etiqueta", |texto| {
            if texto.chars().count() > limites::ETIQUETA_CARACTERES {
                return Err(ErrorContrato::FueraDeLimite("etiqueta"));
            }
            Ok(texto)
        })?,
        instalador: json
            .instalador
            .convertir("instalador", |texto| Ok(Paquete::nuevo(&texto)?))?,
        iniciador: opcional(json.iniciador, |l| {
            l.convertir("iniciador", |texto| Ok(Paquete::nuevo(&texto)?))
        })?,
        iniciador_certificados_sha256: opcional(json.iniciador_certificados_sha256, |l| {
            const CAMPO: &str = "iniciador_certificados_sha256";
            l.convertir(CAMPO, |t| huellas(&t, CAMPO))
        })?,
        certificados_sha256: siempre_existe(
            json.certificados_sha256
                .convertir("certificados_sha256", |t| {
                    huellas(&t, "certificados_sha256")
                })?,
            "certificados_sha256",
        )?,
        certificados_anteriores: opcional(json.certificados_anteriores_sha256, |l| {
            const CAMPO: &str = "certificados_anteriores_sha256";
            l.convertir(CAMPO, |t| huellas(&t, CAMPO))
        })?,
        certificados_sha1: siempre_existe(
            json.certificados_sha1
                .convertir("certificados_sha1", |t| huellas(&t, "certificados_sha1"))?,
            "certificados_sha1",
        )?,
        senales: senales(json.senales, Ambito::App)?,
        detalle: detalle::leer(json.accesibilidad_servicios, json.nfc_detalle)?,
        instalacion: InstalacionApp {
            instalada: instante(json.instalada, "instalada")?,
            actualizada: instante(json.actualizada, "actualizada")?,
            habilitada: opcional(json.habilitada, |l| {
                siempre_existe(l.convertir("habilitada", Ok)?, "habilitada")
            })?,
        },
    })
}

/// Lee una observación del dispositivo.
pub fn leer_observacion_dispositivo(bytes: &[u8]) -> Result<ObservacionDispositivo, ErrorContrato> {
    let json: DispositivoJson =
        leer_documento(bytes, "observacion_dispositivo", limites::OBSERVACION_BYTES)?;
    if !(1..=1000).contains(&json.nivel_api) {
        return Err(ErrorContrato::FueraDeLimite("nivel_api"));
    }
    Ok(ObservacionDispositivo {
        nivel_api: json.nivel_api,
        parche_seguridad: siempre_existe(
            json.parche_seguridad
                .convertir("parche_seguridad", |texto| Ok(Fecha::desde_texto(&texto)?))?,
            "parche_seguridad",
        )?,
        senales: senales(json.senales, Ambito::Dispositivo)?,
    })
}

fn instante(
    json: Option<LecturaJson<i64>>,
    campo: &'static str,
) -> Result<Lectura<Instante>, ErrorContrato> {
    opcional(json, |l| {
        siempre_existe(l.convertir(campo, |s| Ok(Instante::nuevo(s)?))?, campo)
    })
}

/// Un campo opcional que falta no se comprobó.
fn opcional<T, U>(
    json: Option<LecturaJson<T>>,
    convertir: impl FnOnce(LecturaJson<T>) -> Result<Lectura<U>, ErrorContrato>,
) -> Result<Lectura<U>, ErrorContrato> {
    json.map_or(Ok(Lectura::NoComprobable(Motivo::NoInformada)), convertir)
}

/// Toda app instalada tiene versión y firma: si no se leyeron, el dato es no comprobable, no ausente.
fn siempre_existe<T>(
    lectura: Lectura<T>,
    campo: &'static str,
) -> Result<Lectura<T>, ErrorContrato> {
    match lectura {
        Lectura::Ausente => Err(ErrorContrato::CampoInvalido(campo)),
        otra => Ok(otra),
    }
}

fn huellas<const N: usize>(
    textos: &[String],
    campo: &'static str,
) -> Result<BTreeSet<Huella<N>>, ErrorContrato> {
    if textos.is_empty() || textos.len() > limites::CERTIFICADOS {
        return Err(ErrorContrato::FueraDeLimite(campo));
    }
    let huellas = textos
        .iter()
        .map(|t| Huella::desde_hex(t))
        .collect::<Result<BTreeSet<_>, _>>()?;
    if huellas.len() != textos.len() {
        return Err(ErrorContrato::Repetido(campo));
    }
    Ok(huellas)
}

fn senales(lista: Vec<SenalJson>, ambito: Ambito) -> Result<Senales, ErrorContrato> {
    if lista.len() > limites::SENALES {
        return Err(ErrorContrato::FueraDeLimite("senales"));
    }
    let mut senales = Senales::default();
    for json in lista {
        let id = IdSenal::desde_nombre(&json.senal).ok_or(ErrorContrato::SenalDesconocida)?;
        if id.ambito() != ambito || id.es_derivada() {
            return Err(ErrorContrato::SenalNoAdmitida);
        }
        let valor = detalle::valor(&json.estado, json.motivo.as_deref(), "senales")?;
        if !senales.agregar(id, valor) {
            return Err(ErrorContrato::Repetido("senales"));
        }
    }
    Ok(senales)
}
