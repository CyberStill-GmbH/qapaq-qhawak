//! Resultado del análisis del archivo de una app.

use dominio::{AnalisisApk, Lectura, LecturaAnalisis, Pieza, Referencia, TipoIncrustado};
use serde::Serialize;

use super::{ErrorContrato, VERSION, escribir_documento};

#[derive(Serialize)]
struct Nombrado {
    id: &'static str,
    descripcion: &'static str,
}

#[derive(Serialize)]
struct ReferenciaSalida {
    id: &'static str,
    descripcion: &'static str,
    aparicion: &'static str,
}

#[derive(Serialize)]
struct IncrustadoSalida<'a> {
    pieza: String,
    ruta: &'a str,
    tipo: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    paquete: Option<&'a str>,
    tamano: u64,
    sha256: String,
}

#[derive(Serialize)]
pub(super) struct AnalisisSalida<'a> {
    estado: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    motivo: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    detalle: Option<DetalleSalida<'a>>,
}

#[derive(Serialize)]
struct DetalleSalida<'a> {
    completo: bool,
    resumen: Vec<String>,
    motivos: Vec<Nombrado>,
    piezas_incompletas: Vec<String>,
    codigo_opaco: Vec<Nombrado>,
    anomalias: Vec<Nombrado>,
    particularidades: Vec<Nombrado>,
    diferencias: Vec<Nombrado>,
    referencias: Vec<ReferenciaSalida>,
    incrustados: Vec<IncrustadoSalida<'a>>,
    datos_cifrados: bool,
}

/// Convierte cualquier enumeración del catálogo.
macro_rules! nombrar {
    ($valores:expr) => {
        $valores
            .iter()
            .map(|v| Nombrado {
                id: v.nombre(),
                descripcion: v.descripcion(),
            })
            .collect()
    };
}

fn pieza(p: Pieza) -> String {
    match p {
        Pieza::Base => "base".to_owned(),
        Pieza::Division(n) => format!("division_{n}"),
    }
}

fn detalle(a: &AnalisisApk) -> DetalleSalida<'_> {
    DetalleSalida {
        completo: a.cobertura.completa(),
        resumen: a.resumen(),
        motivos: nombrar!(a.cobertura.motivos),
        piezas_incompletas: a.cobertura.piezas.iter().map(|p| pieza(*p)).collect(),
        codigo_opaco: nombrar!(a.opaco),
        anomalias: nombrar!(a.anomalias),
        particularidades: nombrar!(a.particularidades),
        diferencias: nombrar!(a.diferencias),
        referencias: Referencia::TODOS
            .iter()
            .map(|&r| ReferenciaSalida {
                id: r.nombre(),
                descripcion: r.descripcion(),
                aparicion: a.referencia(r).nombre(),
            })
            .collect(),
        incrustados: a
            .incrustados
            .iter()
            .map(|i| IncrustadoSalida {
                pieza: pieza(i.pieza),
                ruta: &i.ruta,
                tipo: i.tipo.nombre(),
                paquete: match &i.tipo {
                    TipoIncrustado::Apk(p) => p.as_ref().map(|p| p.texto()),
                    _ => None,
                },
                tamano: i.tamano,
                sha256: i.sha256.to_string(),
            })
            .collect(),
        datos_cifrados: a.datos_cifrados,
    }
}

pub(super) fn analisis(lectura: &LecturaAnalisis) -> AnalisisSalida<'_> {
    let (estado, motivo, dentro) = match lectura {
        Lectura::Presente(a) => ("presente", None, Some(detalle(a))),
        Lectura::Ausente => ("ausente", None, None),
        Lectura::NoComprobable(m) => ("no_comprobable", Some(m.nombre()), None),
    };
    AnalisisSalida {
        estado,
        motivo,
        detalle: dentro,
    }
}

#[derive(Serialize)]
struct Documento<'a> {
    contrato: u64,
    tipo: &'static str,
    analisis: AnalisisSalida<'a>,
}

/// Escribe el análisis solo, para el laboratorio. El mismo análisis produce siempre los mismos bytes.
pub fn escribir_analisis(lectura: &LecturaAnalisis) -> Result<Vec<u8>, ErrorContrato> {
    escribir_documento(&Documento {
        contrato: VERSION,
        tipo: "analisis_apk",
        analisis: analisis(lectura),
    })
}
