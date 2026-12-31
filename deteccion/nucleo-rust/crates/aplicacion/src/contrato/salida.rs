//! Informe de una revisión.

use dominio::{
    CambiosApp, DatoDelTelefono, Hallazgo, IdSenal, Lectura, PUEDE_SER_DEL_TRABAJO, Rasgo,
    ReferenciaRegla, ResultadoReglas, SenalDispositivo, SenalSinComprobar,
};
use serde::Serialize;

use super::analisis::{AnalisisSalida, analisis};
use super::historias::{HistoriasSalida, historias};
use super::perfil::{PerfilSalida, RelacionesSalida, RespaldoSalida, perfil, relaciones, respaldo};
use super::{ErrorContrato, VERSION, escribir_documento};
use crate::{InformeApp, InformeRevision};

/// Se incluye en cada informe para que ninguna interfaz lo presente como una garantía.
const AVISO: &str = "Describe lo que Android permitió comprobar. No garantiza que el teléfono esté libre de \
software malicioso y ningún hallazgo confirma por sí solo que una app lo sea.";

#[derive(Serialize)]
struct SenalSalida {
    senal: String,
    descripcion: String,
}

#[derive(Serialize)]
struct SinComprobarSalida {
    senal: String,
    descripcion: String,
    motivo: &'static str,
    explicacion: &'static str,
}

#[derive(Serialize)]
struct ReglaSalida<'a> {
    id: &'a str,
    version: u32,
}

#[derive(Serialize)]
struct HallazgoSalida<'a> {
    regla: ReglaSalida<'a>,
    clasificacion: &'static str,
    gravedad: &'static str,
    confianza: &'static str,
    guia: &'static str,
    titulo: &'a str,
    explicacion: &'a str,
    causas: Vec<SenalSalida>,
    sin_comprobar: Vec<SinComprobarSalida>,
    falsos_positivos: &'a [String],
    tecnicas_mitre: &'a [String],
    sustituye: Vec<&'a str>,
    experimental: bool,
    rebajado: bool,
}

#[derive(Serialize)]
struct ReglaSinComprobarSalida<'a> {
    regla: ReglaSalida<'a>,
    clasificacion: &'static str,
    guia: &'static str,
    gravedad: &'static str,
    presentes: Vec<SenalSalida>,
    faltan: Vec<SinComprobarSalida>,
    experimental: bool,
    rebajado: bool,
}

#[derive(Serialize)]
struct ReglaExcluidaSalida<'a> {
    regla: ReglaSalida<'a>,
    por: Vec<SenalSalida>,
}

/// Lo que se supo antes y Android ya no dice.
#[derive(Serialize)]
struct OrigenAnteriorSalida {
    origen: &'static str,
    fecha: String,
}

/// Dejó de mostrar su icono. No es una regla: no cambia la gravedad ni la guía.
#[derive(Serialize)]
struct IconoRetiradoSalida {
    visto: String,
    texto: &'static str,
}

/// Si se abrió su archivo. Que falte no dice nada bueno de la app.
#[derive(Serialize)]
struct ArchivoSalida {
    estado: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    dia: Option<String>,
    texto: &'static str,
}

fn archivo(app: &InformeApp) -> ArchivoSalida {
    let (estado, texto) = match &app.analisis {
        None => ("sin_analizar", "Archivo sin analizar"),
        Some(Lectura::Presente(a)) if !a.cobertura.completa() => {
            ("analizado_en_parte", "Archivo analizado solo en parte")
        }
        Some(Lectura::Presente(_)) => ("analizado", "Archivo analizado"),
        Some(_) => ("no_comprobable", "No se pudo analizar el archivo"),
    };
    ArchivoSalida {
        estado,
        dia: app.analizado.map(|d| d.to_string()),
        texto,
    }
}

const ICONO_RETIRADO: &str = "Antes mostraba un icono y ya no. Puede ser una decisión de su autor. Si no la \
reconoces, no la quites todavía. Pide ayuda a Seguridad desde otro teléfono.";

#[derive(Serialize)]
struct ResultadoSalida<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    paquete: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    origen: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    origen_anterior: Option<OrigenAnteriorSalida>,
    #[serde(skip_serializing_if = "Option::is_none")]
    icono_retirado: Option<IconoRetiradoSalida>,
    #[serde(skip_serializing_if = "Option::is_none")]
    se_parece_a: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cambios: Option<Vec<SenalSalida>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cambios_sin_comprobar: Option<Vec<SinComprobarSalida>>,
    version_reglas: u64,
    reglas_evaluadas: usize,
    veredicto: &'static str,
    incompleto: bool,
    gravedad: Option<&'static str>,
    gravedad_sin_comprobar: Option<&'static str>,
    guia: Option<&'static str>,
    guia_pasos: &'static [&'static str],
    hallazgos: Vec<HallazgoSalida<'a>>,
    reglas_sin_comprobar: Vec<ReglaSinComprobarSalida<'a>>,
    reglas_excluidas: Vec<ReglaExcluidaSalida<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    perfil: Option<PerfilSalida>,
    #[serde(skip_serializing_if = "Option::is_none")]
    archivo: Option<ArchivoSalida>,
    #[serde(skip_serializing_if = "Option::is_none")]
    analisis: Option<AnalisisSalida<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    respaldo: Option<Vec<RespaldoSalida>>,
}

#[derive(Serialize)]
struct SinActivarSalida<'a> {
    regla: ReglaSalida<'a>,
    titulo: &'a str,
}

#[derive(Serialize)]
struct PaqueteSalida {
    version: u64,
    procedencia: &'static str,
    vence: String,
    vigencia: &'static str,
    guardado_descartado: bool,
    marca_sin_comprobar: bool,
    version_perdida: Option<u64>,
}

#[derive(Serialize)]
struct InformeSalida<'a> {
    contrato: u64,
    tipo: &'static str,
    aviso: &'static str,
    fecha: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    instante: Option<i64>,
    linea_base: &'static str,
    linea_base_guardada: bool,
    version_indicadores: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    paquete: Option<PaqueteSalida>,
    incompleta: bool,
    detecciones_sin_activar: Vec<SinActivarSalida<'a>>,
    apps: Vec<ResultadoSalida<'a>>,
    dispositivo: Option<ResultadoSalida<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    estado_del_telefono: Option<TelefonoSalida>,
    #[serde(skip_serializing_if = "Option::is_none")]
    relaciones: Option<RelacionesSalida>,
    #[serde(skip_serializing_if = "Option::is_none")]
    historias: Option<HistoriasSalida<'a>>,
}

/// Un dato del teléfono. Describe: no es un aviso ni suma puntos.
#[derive(Serialize)]
struct DatoSalida {
    dato: &'static str,
    estado: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    motivo: Option<&'static str>,
    texto: &'static str,
    por_que: &'static str,
    cuando_es_normal: &'static str,
}

#[derive(Serialize)]
struct TelefonoSalida {
    datos: Vec<DatoSalida>,
    #[serde(skip_serializing_if = "Option::is_none")]
    nota: Option<&'static str>,
}

fn telefono(informe: &InformeRevision) -> Option<TelefonoSalida> {
    let datos = &informe.telefono;
    let administrado = (datos.iter())
        .any(|d| d.dato == SenalDispositivo::ConAdministracion && d.valor != Lectura::Ausente);
    let dato = |d: &DatoDelTelefono| {
        let (estado, motivo) = match d.valor {
            Lectura::Presente(()) => ("presente", None),
            Lectura::Ausente => ("ausente", None),
            Lectura::NoComprobable(m) => ("no_comprobable", Some(m.nombre())),
        };
        DatoSalida {
            dato: d.dato.nombre(),
            estado,
            motivo,
            texto: d.frase(),
            por_que: d.por_que(),
            cuando_es_normal: d.cuando_es_normal(),
        }
    };
    (!datos.is_empty()).then(|| TelefonoSalida {
        datos: datos.iter().map(dato).collect(),
        nota: administrado.then_some(PUEDE_SER_DEL_TRABAJO),
    })
}

/// Escribe el informe. El mismo informe produce siempre los mismos bytes.
pub fn escribir_informe(informe: &InformeRevision) -> Result<Vec<u8>, ErrorContrato> {
    escribir_documento(&InformeSalida {
        contrato: VERSION,
        tipo: "informe_revision",
        aviso: AVISO,
        fecha: informe.fecha.to_string(),
        instante: informe.instante.map(|i| i.segundos()),
        linea_base: informe.linea_base.nombre(),
        linea_base_guardada: informe.linea_base_guardada,
        version_indicadores: informe.version_indicadores,
        paquete: informe.paquete.map(|p| PaqueteSalida {
            version: p.version,
            procedencia: p.procedencia.nombre(),
            vence: p.vence.to_string(),
            vigencia: p.vigencia.nombre(),
            guardado_descartado: p.guardado_descartado,
            marca_sin_comprobar: p.marca_sin_comprobar,
            version_perdida: p.version_perdida,
        }),
        incompleta: informe.incompleta(),
        detecciones_sin_activar: informe
            .sin_activar
            .iter()
            .map(|d| SinActivarSalida {
                regla: regla(&d.regla),
                titulo: &d.titulo,
            })
            .collect(),
        apps: informe.apps.iter().map(informe_app).collect(),
        dispositivo: informe.dispositivo.as_ref().map(resultado),
        estado_del_telefono: telefono(informe),
        relaciones: relaciones(&informe.correlacion),
        historias: informe.correlacion.historias.as_ref().map(historias),
    })
}

/// Cambios comprobados y cambios en duda. Omitir los segundos los haría parecer «sin cambios».
fn cambios(c: CambiosApp) -> (Vec<SenalSalida>, Vec<SinComprobarSalida>) {
    let (mut presentes, mut en_duda) = (Vec::new(), Vec::new());
    for (rasgo, valor) in [
        (Rasgo::CambioCertificado, c.certificado),
        (Rasgo::CambioPermisosDeclarados, c.permisos_declarados),
        (Rasgo::CambioPermisosConcedidos, c.permisos_concedidos),
    ] {
        let senal = IdSenal::Rasgo(rasgo);
        match valor {
            Lectura::Presente(()) => presentes.push(senal),
            Lectura::NoComprobable(motivo) => en_duda.push(SenalSinComprobar { senal, motivo }),
            Lectura::Ausente => {}
        }
    }
    (senales(&presentes), sin_comprobar(&en_duda))
}

fn informe_app(app: &InformeApp) -> ResultadoSalida<'_> {
    let (cambios, cambios_sin_comprobar) = cambios(app.cambios);
    ResultadoSalida {
        paquete: Some(app.paquete.texto()),
        origen: Some(app.origen.nombre()),
        origen_anterior: app
            .origen_anterior
            .as_ref()
            .map(|visto| OrigenAnteriorSalida {
                origen: visto.origen.nombre(),
                fecha: visto.fecha.to_string(),
            }),
        icono_retirado: app.icono_retirado.map(|visto| IconoRetiradoSalida {
            visto: visto.to_string(),
            texto: ICONO_RETIRADO,
        }),
        se_parece_a: app.parecida.as_deref(),
        cambios: Some(cambios),
        cambios_sin_comprobar: Some(cambios_sin_comprobar),
        perfil: Some(perfil(app)),
        archivo: Some(archivo(app)),
        analisis: app.analisis.as_ref().map(analisis),
        respaldo: Some(app.respaldo.iter().map(respaldo).collect()),
        ..resultado(&app.resultado)
    }
}

fn resultado(r: &ResultadoReglas) -> ResultadoSalida<'_> {
    ResultadoSalida {
        paquete: None,
        origen: None,
        origen_anterior: None,
        icono_retirado: None,
        se_parece_a: None,
        cambios: None,
        cambios_sin_comprobar: None,
        perfil: None,
        archivo: None,
        analisis: None,
        respaldo: None,
        version_reglas: r.version_reglas,
        reglas_evaluadas: r.reglas_evaluadas,
        veredicto: r.veredicto().nombre(),
        incompleto: r.incompleto(),
        gravedad: r.gravedad().map(|g| g.nombre()),
        gravedad_sin_comprobar: r.gravedad_sin_comprobar().map(|g| g.nombre()),
        guia: r.guia().map(|g| g.nombre()),
        guia_pasos: r.guia().map_or(&[], |g| g.pasos()),
        hallazgos: r.hallazgos.iter().map(hallazgo).collect(),
        reglas_sin_comprobar: r
            .sin_comprobar
            .iter()
            .map(|s| ReglaSinComprobarSalida {
                regla: regla(&s.regla),
                clasificacion: s.clasificacion.nombre(),
                guia: s.guia.nombre(),
                gravedad: s.gravedad.nombre(),
                presentes: senales(&s.presentes),
                faltan: sin_comprobar(&s.faltan),
                experimental: s.experimental,
                rebajado: s.rebajado,
            })
            .collect(),
        reglas_excluidas: r
            .excluidas
            .iter()
            .map(|e| ReglaExcluidaSalida {
                regla: regla(&e.regla),
                por: senales(&e.por),
            })
            .collect(),
    }
}

fn hallazgo(h: &Hallazgo) -> HallazgoSalida<'_> {
    HallazgoSalida {
        regla: regla(&h.regla),
        clasificacion: h.clasificacion.nombre(),
        gravedad: h.gravedad.nombre(),
        confianza: h.confianza.nombre(),
        guia: h.guia.nombre(),
        titulo: &h.titulo,
        explicacion: &h.explicacion,
        causas: senales(&h.causas),
        sin_comprobar: sin_comprobar(&h.sin_comprobar),
        falsos_positivos: &h.falsos_positivos,
        tecnicas_mitre: &h.tecnicas,
        sustituye: h.sustituye.iter().map(|id| id.texto()).collect(),
        experimental: h.experimental,
        rebajado: h.rebajado,
    }
}

fn regla(r: &ReferenciaRegla) -> ReglaSalida<'_> {
    ReglaSalida {
        id: r.id.texto(),
        version: r.version,
    }
}

fn senales(ids: &[IdSenal]) -> Vec<SenalSalida> {
    ids.iter()
        .map(|id| SenalSalida {
            senal: id.nombre(),
            descripcion: id.descripcion(),
        })
        .collect()
}

fn sin_comprobar(faltan: &[SenalSinComprobar]) -> Vec<SinComprobarSalida> {
    faltan
        .iter()
        .map(|f| SinComprobarSalida {
            senal: f.senal.nombre(),
            descripcion: f.senal.descripcion(),
            motivo: f.motivo.nombre(),
            explicacion: f.motivo.descripcion(),
        })
        .collect()
}
