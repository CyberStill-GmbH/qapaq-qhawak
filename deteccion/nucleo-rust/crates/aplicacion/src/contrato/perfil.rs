//! Perfil, respaldo y relaciones en el informe.

use std::collections::{BTreeMap, BTreeSet};

use dominio::{
    ConfiguracionServicio, Correlacion, EstadoReal, EventoServicio, Indicio, Lectura, Motivo,
    NivelReal, Nodo, Objetivo, OrigenVisto, Perfil, Relacion, Respaldo, TipoIncrustado,
};
use serde::Serialize;

use crate::InformeApp;

#[derive(Serialize)]
struct ValorSalida {
    estado: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    motivo: Option<&'static str>,
}

fn valor<T>(lectura: &Lectura<T>) -> ValorSalida {
    let (estado, motivo) = match lectura {
        Lectura::Presente(_) => ("presente", None),
        Lectura::Ausente => ("ausente", None),
        Lectura::NoComprobable(m) => ("no_comprobable", Some(m.nombre())),
    };
    ValorSalida { estado, motivo }
}

#[derive(Serialize)]
struct NivelSalida {
    estado: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    alcance: Option<&'static str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    accesos: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    motivo: Option<&'static str>,
}

fn nivel(n: &NivelReal) -> NivelSalida {
    let vacio = |estado| NivelSalida {
        estado,
        alcance: None,
        accesos: Vec::new(),
        motivo: None,
    };
    match n {
        NivelReal::Si { alcance, raices } => NivelSalida {
            alcance: Some(alcance.nombre()),
            accesos: raices.iter().map(|r| r.nombre()).collect(),
            ..vacio("presente")
        },
        NivelReal::No => vacio("ausente"),
        NivelReal::NoComprobable(m) => NivelSalida {
            motivo: Some(m.nombre()),
            ..vacio("no_comprobable")
        },
        NivelReal::NoAplica => vacio("no_aplica"),
    }
}

#[derive(Serialize)]
struct EstadoSalida {
    declarada: NivelSalida,
    concedida: NivelSalida,
    activa: NivelSalida,
}

fn estado(e: &EstadoReal) -> EstadoSalida {
    EstadoSalida {
        declarada: nivel(&e.declarada),
        concedida: nivel(&e.concedida),
        activa: nivel(&e.activa),
    }
}

#[derive(Serialize)]
struct CodigoSalida {
    id: &'static str,
    descripcion: &'static str,
    aparicion: &'static str,
}

#[derive(Serialize)]
struct CapacidadSalida {
    id: &'static str,
    descripcion: &'static str,
    #[serde(flatten)]
    estado: EstadoSalida,
    codigo: Vec<CodigoSalida>,
}

#[derive(Serialize)]
struct ConfiguracionSalida {
    capacidades: Vec<&'static str>,
    eventos: Vec<&'static str>,
    objetivo: ObjetivoSalida,
    herramienta: ValorSalida,
}

#[derive(Serialize)]
struct ObjetivoSalida {
    texto: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    total: Option<u32>,
}

fn objetivo(c: &ConfiguracionServicio) -> ObjetivoSalida {
    let recibe = |e: &EventoServicio| *e != EventoServicio::Escritura;
    if !c.eventos.iter().any(recibe) {
        let texto = "No pide avisos de otras apps".to_owned();
        return ObjetivoSalida { texto, total: None };
    }
    let (texto, total) = match &c.objetivo {
        Lectura::Presente(Objetivo::Todas) => ("Pide avisos de todas las apps".to_owned(), None),
        Lectura::Presente(Objetivo::Concretas {
            total, instaladas, ..
        }) => {
            let apps = if *total == 1 { "app" } else { "apps" };
            let cuantas = match instaladas {
                Lectura::Presente(0) | Lectura::Ausente if *total == 1 => {
                    ", que no está instalada".to_owned()
                }
                Lectura::Presente(0) | Lectura::Ausente => "; ninguna está instalada".to_owned(),
                Lectura::Presente(_) if *total == 1 => ", que está instalada".to_owned(),
                Lectura::Presente(1) => "; una está instalada".to_owned(),
                Lectura::Presente(n) => format!("; {n} están instaladas"),
                Lectura::NoComprobable(_) if *total == 1 => {
                    "; no se sabe si está instalada".to_owned()
                }
                Lectura::NoComprobable(_) => "; no se sabe cuántas están instaladas".to_owned(),
            };
            (
                format!("Pide avisos de {total} {apps}{cuantas}"),
                Some(*total),
            )
        }
        _ => ("No se pudo leer de qué apps pide avisos".to_owned(), None),
    };
    ObjetivoSalida { texto, total }
}

fn configuracion(c: &Lectura<ConfiguracionServicio>) -> Option<ConfiguracionSalida> {
    c.dato().map(|c| ConfiguracionSalida {
        capacidades: c.capacidades.iter().map(|x| x.nombre()).collect(),
        eventos: c.eventos.iter().map(|x| x.nombre()).collect(),
        objetivo: objetivo(c),
        herramienta: valor(&c.herramienta),
    })
}

#[derive(Serialize)]
struct ServicioSalida {
    autorizado: ValorSalida,
    declarada: Option<ConfiguracionSalida>,
    en_uso: Option<ConfiguracionSalida>,
    cambio_en_marcha: ValorSalida,
}

#[derive(Serialize)]
struct AccesibilidadSalida {
    detalle: ValorSalida,
    servicios: Vec<ServicioSalida>,
    omitidos: u32,
}

#[derive(Serialize)]
struct NfcSalida {
    emular: EstadoSalida,
    leer: EstadoSalida,
    detalle_categorias: ValorSalida,
    categorias: Vec<&'static str>,
    elegida_para_pagar: ValorSalida,
}

#[derive(Serialize)]
pub(super) struct PerfilSalida {
    origen: String,
    capacidades: Vec<CapacidadSalida>,
    control_amplio: ValorSalida,
    accesibilidad: AccesibilidadSalida,
    nfc: NfcSalida,
}

pub(super) fn perfil(app: &InformeApp) -> PerfilSalida {
    let Perfil {
        capacidades,
        control_amplio,
        accesibilidad,
        nfc,
    } = &app.perfil;
    let detalle = accesibilidad.dato();
    PerfilSalida {
        origen: app
            .origen
            .frase(app.del_sistema, app.origen_anterior.as_ref().map(fecha)),
        capacidades: capacidades
            .iter()
            .map(|(c, e)| CapacidadSalida {
                id: c.nombre(),
                descripcion: c.frase(e),
                estado: estado(e),
                codigo: e
                    .codigo
                    .iter()
                    .map(|(r, a)| CodigoSalida {
                        id: r.nombre(),
                        descripcion: r.descripcion(),
                        aparicion: a.nombre(),
                    })
                    .collect(),
            })
            .collect(),
        control_amplio: valor(control_amplio),
        accesibilidad: AccesibilidadSalida {
            detalle: valor(accesibilidad),
            servicios: detalle
                .iter()
                .flat_map(|d| &d.servicios)
                .map(|s| ServicioSalida {
                    autorizado: valor(&s.autorizado),
                    declarada: configuracion(&s.manifiesto),
                    en_uso: configuracion(&s.enlazada),
                    cambio_en_marcha: valor(&s.cambio_en_marcha()),
                })
                .collect(),
            omitidos: detalle.map_or(0, |d| d.omitidos),
        },
        nfc: NfcSalida {
            emular: estado(&nfc.emular),
            leer: estado(&nfc.leer),
            detalle_categorias: valor(&nfc.detalle.categorias),
            categorias: (nfc.detalle.categorias.dato().into_iter().flatten())
                .map(|c| c.nombre())
                .collect(),
            elegida_para_pagar: valor(&nfc.detalle.elegida_para_pagar),
        },
    }
}

const fn fecha(visto: &OrigenVisto) -> dominio::Fecha {
    visto.fecha
}

#[derive(Serialize)]
struct IndicioSalida {
    fuente: String,
    descripcion: String,
    raiz: String,
    fuerza: &'static str,
}

fn indicio(i: &Indicio) -> IndicioSalida {
    IndicioSalida {
        fuente: i.fuente.nombre(),
        descripcion: i.fuente.descripcion(),
        raiz: i.raiz.nombre(),
        fuerza: i.fuerza.nombre(),
    }
}

#[derive(Serialize)]
struct FaltaSalida {
    fuente: String,
    descripcion: String,
    motivo: &'static str,
    explicacion: &'static str,
}

fn falta(respaldo: &Respaldo, (i, motivo): &(Indicio, Motivo)) -> FaltaSalida {
    // Consta que el acceso está: lo que falta es saber cuánto permite.
    let consta = respaldo.indicios.iter().any(|c| c.fuente == i.fuente);
    FaltaSalida {
        fuente: i.fuente.nombre(),
        descripcion: if consta {
            format!("Qué permite exactamente: {}", i.raiz.descripcion())
        } else {
            format!("Sin comprobar: {}", i.fuente.descripcion())
        },
        motivo: motivo.nombre(),
        explicacion: motivo.descripcion(),
    }
}

#[derive(Serialize)]
pub(super) struct RespaldoSalida {
    hipotesis: &'static str,
    descripcion: &'static str,
    confianza: Option<&'static str>,
    podria_llegar_a: Option<&'static str>,
    indicios: Vec<IndicioSalida>,
    faltan: Vec<FaltaSalida>,
}

pub(super) fn respaldo(r: &Respaldo) -> RespaldoSalida {
    RespaldoSalida {
        hipotesis: r.hipotesis.nombre(),
        descripcion: r.hipotesis.descripcion(),
        confianza: r.confianza.map(|c| c.nombre()),
        podria_llegar_a: r.podria_llegar_a.map(|c| c.nombre()),
        indicios: r.indicios.iter().map(indicio).collect(),
        faltan: r.faltan.iter().map(|f| falta(r, f)).collect(),
    }
}

#[derive(Serialize)]
struct NodoSalida {
    id: usize,
    tipo: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    paquete: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sha256: Option<String>,
    /// Acceso, cambio o tipo de archivo.
    #[serde(skip_serializing_if = "Option::is_none")]
    cual: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    descripcion: Option<&'static str>,
    /// App que lleva dentro, si es un APK con nombre.
    #[serde(skip_serializing_if = "Option::is_none")]
    dentro: Option<String>,
    /// Solo en un instalador.
    #[serde(skip_serializing_if = "Option::is_none")]
    estado: Option<&'static str>,
}

fn nodo(id: usize, n: &Nodo) -> NodoSalida {
    let base = |tipo, paquete: Option<&dominio::Paquete>| NodoSalida {
        id,
        tipo,
        paquete: paquete.map(|p| p.texto().to_owned()),
        sha256: None,
        cual: None,
        descripcion: None,
        dentro: None,
        estado: None,
    };
    match n {
        Nodo::App(p) => base("app", Some(p)),
        Nodo::Instalador {
            paquete,
            estado,
            clase,
        } => NodoSalida {
            cual: Some(clase.nombre()),
            descripcion: Some(clase.descripcion()),
            estado: Some(estado.nombre()),
            ..base("instalador", Some(paquete))
        },
        Nodo::Certificado(h) => NodoSalida {
            sha256: Some(h.to_string()),
            ..base("certificado", None)
        },
        Nodo::Acceso(p, c) => NodoSalida {
            cual: Some(c.nombre()),
            descripcion: Some(c.descripcion()),
            ..base("acceso", Some(p))
        },
        Nodo::Cambio(p, r) => NodoSalida {
            cual: Some(r.nombre()),
            descripcion: Some(r.descripcion()),
            ..base("cambio", Some(p))
        },
        Nodo::Artefacto(p, h, tipo) => NodoSalida {
            sha256: Some(h.to_string()),
            cual: Some(tipo.nombre()),
            dentro: match tipo {
                TipoIncrustado::Apk(Some(dentro)) => Some(dentro.texto().to_owned()),
                _ => None,
            },
            ..base("artefacto", Some(p))
        },
    }
}

#[derive(Serialize)]
struct RelacionSalida {
    tipo: &'static str,
    de: usize,
    a: usize,
    como: &'static str,
    fuente: &'static str,
    fecha: String,
}

#[derive(Serialize)]
struct DeSalida {
    tipo: &'static str,
    paquete: String,
    fecha: String,
}

#[derive(Serialize)]
struct PropuestaSalida {
    paquete: String,
    motivo: &'static str,
    descripcion: &'static str,
    por: String,
    como: &'static str,
    de: Vec<DeSalida>,
}

#[derive(Serialize)]
struct HuecoSalida {
    paquete: String,
    relacion: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    cual: Option<&'static str>,
    motivo: &'static str,
    explicacion: &'static str,
}

#[derive(Serialize)]
pub(super) struct RelacionesSalida {
    nodos: Vec<NodoSalida>,
    uniones: Vec<RelacionSalida>,
    por_revisar: Vec<PropuestaSalida>,
    sin_comprobar: Vec<HuecoSalida>,
    actualizadas_solas: Vec<String>,
    recortado: bool,
}

/// `None` si no hay nada que relacionar.
pub(super) fn relaciones(c: &Correlacion) -> Option<RelacionesSalida> {
    if c.nodos.is_empty() && c.propuestas.is_empty() && !c.recortado {
        return None;
    }
    let ids: BTreeMap<&Nodo, usize> = c.nodos.iter().zip(0..).collect();
    let union = |r: &Relacion| {
        Some(RelacionSalida {
            tipo: r.tipo.nombre(),
            de: *ids.get(&r.de)?,
            a: *ids.get(&r.a)?,
            como: "observada",
            fuente: r.fuente.nombre(),
            fecha: r.fecha.to_string(),
        })
    };
    let app = |n: &Nodo| match n {
        Nodo::App(p) => p.texto().to_owned(),
        _ => String::new(),
    };
    let solas: BTreeSet<_> = c.actualizadas_solas.iter().map(|p| p.texto()).collect();
    Some(RelacionesSalida {
        nodos: ids.iter().map(|(n, &id)| nodo(id, n)).collect(),
        uniones: c.relaciones.iter().filter_map(union).collect(),
        por_revisar: c
            .propuestas
            .iter()
            .map(|p| PropuestaSalida {
                paquete: p.paquete.texto().to_owned(),
                motivo: p.motivo.nombre(),
                descripcion: p.motivo.descripcion(),
                por: p.por.texto().to_owned(),
                como: "deducida",
                de: p
                    .de
                    .iter()
                    .map(|r| DeSalida {
                        tipo: r.tipo.nombre(),
                        paquete: app(&r.a),
                        fecha: r.fecha.to_string(),
                    })
                    .collect(),
            })
            .collect(),
        sin_comprobar: c
            .sin_comprobar
            .iter()
            .map(|h| HuecoSalida {
                paquete: h.paquete.texto().to_owned(),
                relacion: h.relacion.nombre(),
                cual: h.detalle,
                motivo: h.motivo.nombre(),
                explicacion: h.motivo.descripcion(),
            })
            .collect(),
        actualizadas_solas: solas.into_iter().map(ToOwned::to_owned).collect(),
        recortado: c.recortado,
    })
}
