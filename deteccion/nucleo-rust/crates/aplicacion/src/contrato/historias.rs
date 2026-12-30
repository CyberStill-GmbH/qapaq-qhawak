//! Grupos de hallazgos y cadenas en el informe.

use std::collections::BTreeSet;

use dominio::{
    CadenaReconocida, EstadoEtapa, Grupo, Hecho, Historias, Nota, Orden, PasoGuia, Pista,
};
use serde::Serialize;

/// Miembros de un grupo que se enseñan primero. Propuesta: la interfaz puede enseñar más.
const MIEMBROS_VISIBLES: usize = 5;

#[derive(Serialize)]
pub(super) struct HistoriasSalida<'a> {
    grupos: Vec<GrupoSalida<'a>>,
    notas: Vec<NotaSalida<'a>>,
    reloj_no_fiable: bool,
}

#[derive(Serialize)]
struct GrupoSalida<'a> {
    titulo: &'a str,
    gravedad: &'static str,
    guia: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    hipotesis: Option<&'static str>,
    confianza: &'static str,
    pasos: Vec<PasoSalida>,
    miembros: Vec<MiembroSalida<'a>>,
    ocultos: usize,
    apps_ocultas: usize,
    sin_hallazgos: Vec<AcompananteSalida<'a>>,
    cadenas: Vec<CadenaSalida<'a>>,
}

#[derive(Serialize)]
struct PasoSalida {
    paso: &'static str,
    texto: &'static str,
}

#[derive(Serialize)]
struct MiembroSalida<'a> {
    paquete: &'a str,
    regla: &'a str,
    version: u32,
    clasificacion: &'static str,
    gravedad: &'static str,
    guia: &'static str,
    guia_pasos: &'static [&'static str],
    sustituye: Vec<&'a str>,
    visible: bool,
}

#[derive(Serialize)]
struct AcompananteSalida<'a> {
    paquete: &'a str,
    texto: &'static str,
}

#[derive(Serialize)]
struct CadenaSalida<'a> {
    id: &'a str,
    version: u32,
    experimental: bool,
    paquete: &'a str,
    estado: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    instalador: Option<InstaladorSalida<'a>>,
    etapas: Vec<EtapaSalida<'a>>,
    orden: Vec<OrdenSalida>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    contexto: Vec<ContextoSalida>,
}

/// Dato del teléfono que tiene que ver con la cadena. No es una etapa.
#[derive(Serialize)]
struct ContextoSalida {
    dato: &'static str,
    texto: &'static str,
}

#[derive(Serialize)]
struct InstaladorSalida<'a> {
    paquete: &'a str,
    visto: String,
    presente: Option<bool>,
    texto: String,
}

#[derive(Serialize)]
struct EtapaSalida<'a> {
    etapa: &'static str,
    texto: &'static str,
    estado: &'static str,
    frases: Vec<&'static str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pistas: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    tecnicas_mitre: Vec<&'a str>,
}

#[derive(Serialize)]
struct OrdenSalida {
    antes: &'static str,
    despues: &'static str,
    orden: &'static str,
    texto: String,
}

#[derive(Serialize)]
struct NotaSalida<'a> {
    paquete: &'a str,
    frases: Vec<&'static str>,
}

pub(super) fn historias(h: &Historias) -> HistoriasSalida<'_> {
    HistoriasSalida {
        grupos: h.grupos.iter().map(grupo).collect(),
        notas: h.notas.iter().map(nota).collect(),
        reloj_no_fiable: h.reloj_no_fiable,
    }
}

fn nota(n: &Nota) -> NotaSalida<'_> {
    let mut frases: Vec<_> = n.faltan.iter().map(Pista::duda).collect();
    frases.dedup();
    NotaSalida {
        paquete: n.paquete.texto(),
        frases,
    }
}

fn grupo(g: &Grupo) -> GrupoSalida<'_> {
    let visibles = g.visibles(MIEMBROS_VISIBLES);
    let apps: BTreeSet<_> = g.miembros.iter().map(|m| &m.paquete).collect();
    let a_la_vista: BTreeSet<_> = (g.miembros.iter().zip(&visibles))
        .filter_map(|(m, visible)| visible.then_some(&m.paquete))
        .collect();
    let varias = apps.len() > 1;
    GrupoSalida {
        titulo: &g.titulo,
        gravedad: g.gravedad.nombre(),
        guia: g.guia.nombre(),
        hipotesis: g.hipotesis.map(|h| h.nombre()),
        confianza: g.confianza.nombre(),
        pasos: (g.pasos.iter())
            .map(|p| PasoSalida {
                paso: p.nombre(),
                texto: match p {
                    PasoGuia::NoDesinstalar if varias => {
                        "No desinstales todavía ninguna de estas apps"
                    }
                    _ => p.descripcion(),
                },
            })
            .collect(),
        apps_ocultas: apps.len() - a_la_vista.len(),
        ocultos: visibles.iter().filter(|v| !**v).count(),
        miembros: (g.miembros.iter().zip(visibles))
            .map(|(m, visible)| MiembroSalida {
                paquete: m.paquete.texto(),
                regla: m.regla.id.texto(),
                version: m.regla.version,
                clasificacion: m.clasificacion.nombre(),
                gravedad: m.gravedad.nombre(),
                guia: m.guia.nombre(),
                guia_pasos: m.guia.pasos(),
                sustituye: m.sustituye.iter().map(|id| id.texto()).collect(),
                visible,
            })
            .collect(),
        sin_hallazgos: (g.acompanantes.iter())
            .map(|a| AcompananteSalida {
                paquete: a.paquete.texto(),
                texto: a.frase(),
            })
            .collect(),
        cadenas: g.cadenas.iter().map(cadena).collect(),
    }
}

fn cadena(c: &CadenaReconocida) -> CadenaSalida<'_> {
    CadenaSalida {
        id: c.id.texto(),
        version: c.version,
        experimental: c.experimental,
        paquete: c.paquete.texto(),
        estado: c.estado.nombre(),
        instalador: c.portadora.as_ref().map(|p| InstaladorSalida {
            paquete: p.paquete.texto(),
            visto: p.visto.to_string(),
            presente: p.presente,
            texto: p.frase(),
        }),
        etapas: (c.etapas.iter())
            .map(|(etapa, estado)| {
                let (pistas, tecnicas) = match estado {
                    EstadoEtapa::Observada { pistas, tecnicas } => (
                        pistas.iter().map(Pista::nombre).collect(),
                        tecnicas.iter().map(String::as_str).collect(),
                    ),
                    _ => (Vec::new(), Vec::new()),
                };
                EtapaSalida {
                    etapa: etapa.nombre(),
                    texto: etapa.descripcion(),
                    estado: estado.nombre(),
                    frases: estado.frases(),
                    pistas,
                    tecnicas_mitre: tecnicas,
                }
            })
            .collect(),
        orden: (c.orden.iter())
            .map(|&(antes, despues, orden)| OrdenSalida {
                antes: antes.nombre(),
                despues: despues.nombre(),
                orden: orden.nombre(),
                texto: texto_orden(antes, despues, orden, c.limpia_entre_medias),
            })
            .collect(),
        contexto: (c.contexto.iter())
            .map(|d| ContextoSalida {
                dato: d.nombre(),
                texto: d.descripcion(),
            })
            .collect(),
    }
}

/// Solo un orden seguro se cuenta como un hecho.
fn texto_orden(antes: Hecho, despues: Hecho, orden: Orden, limpia_entre_medias: bool) -> String {
    let (a, b) = (antes.descripcion(), despues.descripcion());
    let mut texto = match orden {
        Orden::Seguro => format!("Primero {a}; después {b}"),
        // Decir que «posiblemente» se instaló antes de tener accesos sonaría a sospecha.
        _ if antes == Hecho::Instalacion => {
            "No se sabe cuánto tiempo pasó entre que se instaló y que tuvo sus accesos".to_owned()
        }
        Orden::Posible => format!("Posiblemente primero {a} y después {b}: no se sabe con certeza"),
        _ => format!("No se sabe si primero {a} o {b}"),
    };
    if limpia_entre_medias && antes == Hecho::Actualizacion {
        texto.push_str(
            ". Entre las dos cosas hubo una revisión sin avisos: pueden no tener relación",
        );
    }
    texto
}
