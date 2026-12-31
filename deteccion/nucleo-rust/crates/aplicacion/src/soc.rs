//! Informe de un solo hallazgo para Seguridad. La persona lo ve entero antes de que exista, y es ella quien lo comparte.
//!
//! Solo lleva hechos comprobados. Nada de lo que la persona contestó, ni nada que permita deducirlo.

use std::collections::BTreeSet;

use dominio::{
    Capacidad, Caso, Clasificacion, Confianza, Fecha, Gravedad, Hallazgo, HuellaSha256, IdSenal,
    Lectura, Motivo, Origen, Paquete, Permisos, ReferenciaRegla, SenalSinComprobar,
};
use serde::Serialize;
use serde_json::Value;

use crate::casos::{InformeApp, InformeRevision};
use crate::contrato::{ErrorContrato, VERSION, escribir_documento, limites};
use crate::respuesta::PlanesActivos;

const TIPO: &str = "informe_soc";

const AVISO: &str = "Describe lo que Android permitió comprobar en una app. No confirma que sea dañina, ni dice nada \
del resto del teléfono.";

/// Hay que mostrarlo siempre: una regla «por revisar» también puede tratar de una app de vigilancia.
const PUEDE_VERSE: &str = "Otra persona que use este teléfono podría ver el archivo. Compártelo solo con Seguridad, por el \
contacto que aparece en Qhawak, y bórralo después. Nadie debería pedírtelo por teléfono ni por mensaje. Si crees que \
alguien te vigila con este teléfono, no lo envíes desde aquí: esa app podría ver lo que haces. Pide ayuda a Seguridad desde \
otro teléfono";

/// Hallazgos y reglas sin comprobar que caben.
const MAXIMO: usize = 32;

/// Qué acepta incluir la persona, además de lo imprescindible.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OpcionesSoc {
    /// El nombre de la app que la instaló.
    pub con_instalador: bool,
}

#[derive(Serialize)]
struct Regla {
    id: String,
    version: u32,
}

#[derive(Serialize)]
struct Falta {
    senal: String,
    motivo: &'static str,
}

#[derive(Serialize)]
struct Visto {
    regla: Regla,
    clasificacion: &'static str,
    gravedad: &'static str,
    confianza: &'static str,
    experimental: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    tecnicas_mitre: Vec<String>,
    causas: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    sin_comprobar: Vec<Falta>,
}

#[derive(Serialize)]
struct Pendiente {
    regla: Regla,
    gravedad: &'static str,
    faltan: Vec<Falta>,
}

#[derive(Serialize)]
struct App {
    paquete: String,
    /// Día en que se vio así.
    #[serde(skip_serializing_if = "Option::is_none")]
    vista: Option<String>,
    /// Día del primer aviso, si ya no está. Lo demás es lo último que se supo de ella, que puede ser posterior.
    #[serde(skip_serializing_if = "Option::is_none")]
    primer_aviso: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    version_codigo: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    certificados_sha256: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    origen: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    instalador: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    accesos_concedidos: Option<Vec<&'static str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    accesos_sin_comprobar: Option<Vec<&'static str>>,
}

#[derive(Serialize)]
struct Cobertura {
    #[serde(skip_serializing_if = "Option::is_none")]
    archivo: Option<&'static str>,
    linea_base: &'static str,
    /// Solo el identificador: su título nombraría amenazas que esta app no tiene.
    detecciones_sin_activar: Vec<String>,
    recortado: bool,
}

#[derive(Serialize)]
struct Documento {
    contrato: u64,
    tipo: &'static str,
    aviso: &'static str,
    fecha: String,
    version_reglas: u64,
    version_indicadores: u64,
    app: App,
    /// Se comprobó que falta en una lista completa de apps.
    ya_no_instalada: bool,
    /// Tuvo otra firma mientras su caso estaba abierto. Puede ser otra app con el mismo identificador, o un cambio de clave
    /// de su autor: lo de antes puede no ser de la de hoy.
    cambio_de_firma: bool,
    hallazgos: Vec<Visto>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    reglas_sin_comprobar: Vec<Pendiente>,
    /// Reglas que la señalaron antes y hoy no.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    reglas_anteriores: Vec<Regla>,
    cobertura: Cobertura,
}

/// Un dato del archivo, como se enseña.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilaSoc {
    /// Qué es.
    pub nombre: String,
    /// Su valor, tal como está en el archivo.
    pub valor: String,
    /// Lo mismo en palabras corrientes, si en el archivo va como un código. Hay que mostrarlo primero.
    pub en_claro: Option<String>,
}

/// Lo que llevaría el archivo. Aceptarla es la única manera de obtenerlo.
pub struct VistaPrevia(Documento);

fn regla(r: &ReferenciaRegla) -> Regla {
    Regla {
        id: r.id.texto().to_owned(),
        version: r.version,
    }
}

fn faltan(lista: &[SenalSinComprobar]) -> Vec<Falta> {
    (lista.iter())
        .map(|f| Falta {
            senal: f.senal.nombre(),
            motivo: f.motivo.nombre(),
        })
        .collect()
}

fn visto(h: &Hallazgo) -> Visto {
    Visto {
        regla: regla(&h.regla),
        clasificacion: h.clasificacion.nombre(),
        gravedad: h.gravedad.nombre(),
        confianza: h.confianza.nombre(),
        experimental: h.experimental,
        tecnicas_mitre: h.tecnicas.clone(),
        causas: h.causas.iter().map(|c| IdSenal::nombre(*c)).collect(),
        sin_comprobar: faltan(&h.sin_comprobar),
    }
}

fn certificados(c: Option<&BTreeSet<HuellaSha256>>) -> Option<Vec<String>> {
    c.map(|c| c.iter().map(ToString::to_string).collect())
}

fn cambio_de_firma(caso: &Caso, hoy: Option<&InformeApp>) -> bool {
    let antes = caso.visto();
    let ahora = hoy.and_then(|a| a.visto.certificados.as_ref());
    let otra = matches!((&antes.certificados, ahora), (Some(a), Some(b)) if a != b);
    otra || !antes.anteriores.is_empty()
}

fn accesos(permisos: &Permisos, estado: Option<bool>) -> Vec<&'static str> {
    (permisos.iter())
        // Uno que no declara no está «sin comprobar»: no puede tenerlo.
        .filter(|(_, p)| p.concedido == estado && (estado.is_some() || p.declarado != Some(false)))
        .map(|(c, _)| c.nombre())
        .collect()
}

impl App {
    fn de_la_revision(app: &InformeApp, fecha: Fecha, opciones: OpcionesSoc) -> Self {
        let instalador = app.visto.instalador.as_ref();
        Self {
            paquete: app.paquete.texto().to_owned(),
            vista: Some(fecha.to_string()),
            primer_aviso: None,
            version_codigo: app.visto.version_codigo,
            certificados_sha256: certificados(app.visto.certificados.as_ref()),
            origen: Some(app.origen.nombre()),
            instalador: (instalador.filter(|_| opciones.con_instalador))
                .map(|p| p.texto().to_owned()),
            accesos_concedidos: Some(accesos(&app.visto.permisos, Some(true))),
            accesos_sin_comprobar: Some(accesos(&app.visto.permisos, None)),
        }
    }

    /// Ya no está, o no se leyó hoy. Sin accesos: en el caso constan también los que la persona dijo haber quitado.
    /// Sin origen ni instalador: solo están en la evidencia, y que aparezcan diría si la persona quiso guardarla.
    fn del_caso(caso: &Caso) -> Self {
        Self {
            paquete: caso.paquete.texto().to_owned(),
            vista: None,
            primer_aviso: Some(caso.abierto.to_string()),
            version_codigo: caso.visto().version_codigo,
            certificados_sha256: certificados(caso.visto().certificados.as_ref()),
            origen: None,
            instalador: None,
            accesos_concedidos: None,
            accesos_sin_comprobar: None,
        }
    }
}

impl VistaPrevia {
    /// Prepara el informe de una app señalada hoy, o de una con un caso. `None` si no es ninguna de las dos.
    ///
    /// Exige los planes activos: sin un canal de Seguridad comprobado, el archivo solo serviría a quien se haga pasar por
    /// ella.
    pub fn nueva(
        _: &PlanesActivos,
        informe: &InformeRevision,
        caso: Option<&Caso>,
        paquete: &Paquete,
        opciones: OpcionesSoc,
    ) -> Option<Self> {
        let caso = caso.filter(|c| c.paquete == *paquete);
        let hoy = informe.apps.iter().find(|a| a.paquete == *paquete);
        let hoy = hoy.filter(|a| caso.is_some() || !a.resultado.hallazgos.is_empty());
        let app = match (hoy, caso) {
            (Some(app), _) => App::de_la_revision(app, informe.fecha, opciones),
            (None, Some(caso)) => App::del_caso(caso),
            (None, None) => return None,
        };
        let resultado = hoy.map(|a| &a.resultado);
        let hallazgos: Vec<_> = resultado.into_iter().flat_map(|r| &r.hallazgos).collect();
        let pendientes: Vec<_> = (resultado.into_iter())
            .flat_map(|r| &r.sin_comprobar)
            .collect();
        let anteriores: Vec<_> = (caso.into_iter())
            .flat_map(|c| &c.visto().reglas)
            .filter(|r| hallazgos.iter().all(|h| h.regla.id != r.id))
            .collect();
        let recortado = [hallazgos.len(), pendientes.len(), anteriores.len()]
            .iter()
            .any(|n| *n > MAXIMO);
        let quitada = caso.is_some_and(|c| {
            let p = c.progreso();
            p.retirada && !p.retirada_sin_comprobar
        });
        Some(Self(Documento {
            contrato: VERSION,
            tipo: TIPO,
            aviso: AVISO,
            fecha: informe.fecha.to_string(),
            version_reglas: resultado.map_or_else(
                || {
                    informe
                        .apps
                        .first()
                        .map_or(0, |a| a.resultado.version_reglas)
                },
                |r| r.version_reglas,
            ),
            version_indicadores: informe.version_indicadores,
            app,
            ya_no_instalada: quitada && hoy.is_none(),
            cambio_de_firma: caso.is_some_and(|c| cambio_de_firma(c, hoy)),
            hallazgos: hallazgos.into_iter().take(MAXIMO).map(visto).collect(),
            reglas_sin_comprobar: (pendientes.into_iter().take(MAXIMO))
                .map(|p| Pendiente {
                    regla: regla(&p.regla),
                    gravedad: p.gravedad.nombre(),
                    faltan: faltan(&p.faltan),
                })
                .collect(),
            reglas_anteriores: anteriores.into_iter().take(MAXIMO).map(regla).collect(),
            cobertura: Cobertura {
                archivo: hoy.map(|a| match &a.analisis {
                    None => "sin_analizar",
                    Some(Lectura::Presente(a)) if a.cobertura.completa() => "analizado",
                    Some(Lectura::Presente(_)) => "analizado_en_parte",
                    Some(_) => "no_comprobable",
                }),
                linea_base: informe.linea_base.nombre(),
                detecciones_sin_activar: (informe.sin_activar.iter())
                    .map(|d| d.regla.id.texto().to_owned())
                    .collect(),
                recortado,
            },
        }))
    }

    /// Todo lo que lleva el archivo, sin quitar nada.
    pub fn filas(&self) -> Result<Vec<FilaSoc>, ErrorContrato> {
        let valor = serde_json::to_value(&self.0).map_err(|_| ErrorContrato::Escritura)?;
        let mut filas = Vec::new();
        recorrer("", "", &valor, &mut filas);
        Ok(filas)
    }

    /// Hay que enseñarlo antes de pedir que acepte.
    pub const fn aviso(&self) -> &'static str {
        PUEDE_VERSE
    }

    /// Los bytes del archivo. La app solo debe llamarla cuando la persona acepte lo que vio.
    pub fn aceptar(self) -> Result<Vec<u8>, ErrorContrato> {
        let bytes = escribir_documento(&self.0)?;
        if bytes.len() > limites::INFORME_SOC_BYTES {
            return Err(ErrorContrato::DemasiadoGrande(limites::INFORME_SOC_BYTES));
        }
        Ok(bytes)
    }
}

/// Cómo se llama cada dato en la vista previa. Uno sin nombre sale con el del archivo: nunca se esconde.
fn nombre_visible(clave: &str) -> &str {
    match clave {
        "contrato" => "Versión del formato",
        "tipo" => "Tipo de archivo",
        "aviso" => "Qué dice este archivo",
        "fecha" => "Fecha de la revisión",
        "version_reglas" => "Versión de las reglas",
        "version_indicadores" => "Versión de los indicadores",
        "app" => "App",
        "paquete" => "Identificador",
        "vista" => "Vista así el",
        "primer_aviso" => "Primer aviso",
        "version_codigo" => "Versión",
        "certificados_sha256" => "Firma",
        "origen" => "Quién la instaló, por tipo",
        "instalador" => "App que la instaló",
        "accesos_concedidos" => "Accesos que tiene",
        "accesos_sin_comprobar" => "Accesos sin comprobar",
        "ya_no_instalada" => "Se comprobó que ya no está",
        "cambio_de_firma" => "Cambió de firma: puede ser otra app",
        "hallazgos" => "Avisos de hoy",
        "regla" => "Regla",
        "id" => "Código",
        "version" => "Versión",
        "clasificacion" => "Qué podría ser",
        "gravedad" => "Gravedad",
        "confianza" => "Confianza",
        "experimental" => "En pruebas",
        "tecnicas_mitre" => "Técnicas",
        "causas" => "Qué se vio",
        "sin_comprobar" => "Sin comprobar",
        "senal" => "Dato",
        "motivo" => "Motivo",
        "reglas_sin_comprobar" => "Regla sin comprobar",
        "faltan" => "Falta",
        "reglas_anteriores" => "Regla que la señaló antes",
        "cobertura" => "Qué se revisó",
        "archivo" => "Archivo de la app",
        "linea_base" => "Revisión anterior",
        "detecciones_sin_activar" => "Reglas que esta versión no aplica",
        "recortado" => "No cupo todo",
        otra => otra,
    }
}

/// Un código del archivo, en palabras corrientes.
fn en_claro(clave: &str, valor: &str) -> Option<String> {
    let fijo = match (clave, valor) {
        ("tipo", TIPO) => Some("Informe para Seguridad"),
        ("clasificacion", v) => Clasificacion::desde_nombre(v).map(Clasificacion::descripcion),
        ("gravedad", v) => Gravedad::desde_nombre(v).map(Gravedad::descripcion),
        ("confianza", v) => Confianza::desde_nombre(v).map(Confianza::descripcion),
        ("origen", v) => Origen::desde_nombre(v).map(Origen::descripcion),
        ("motivo", v) => Motivo::desde_nombre(v).map(Motivo::descripcion),
        ("accesos_concedidos" | "accesos_sin_comprobar", v) => {
            Capacidad::desde_nombre(v).map(Capacidad::descripcion)
        }
        ("archivo", "analizado") => Some("Se revisó entero"),
        ("archivo", "analizado_en_parte") => Some("Se revisó una parte"),
        ("archivo", "sin_analizar") => Some("No se revisó"),
        ("archivo", "no_comprobable") => Some("No se pudo revisar"),
        ("linea_base", "disponible") => Some("Se comparó con la anterior"),
        ("linea_base", "no_creada") => Some("No había una anterior"),
        ("linea_base", "danada") => Some("La anterior estaba dañada"),
        ("causas" | "senal", v) => {
            return IdSenal::desde_nombre(v).map(IdSenal::descripcion);
        }
        _ => None,
    };
    fijo.map(str::to_owned)
}

fn recorrer(ruta: &str, clave: &str, valor: &Value, filas: &mut Vec<FilaSoc>) {
    let mut fila = |valor: String| {
        filas.push(FilaSoc {
            nombre: ruta.to_owned(),
            en_claro: en_claro(clave, &valor),
            valor,
        });
    };
    match valor {
        Value::Object(campos) => {
            for (clave, valor) in campos {
                let nombre = nombre_visible(clave);
                let ruta = if ruta.is_empty() {
                    nombre.to_owned()
                } else {
                    format!("{ruta} · {nombre}")
                };
                recorrer(&ruta, clave, valor, filas);
            }
        }
        // Una lista vacía también es un dato: dice que no se vio ninguno.
        Value::Array(lista) if lista.is_empty() => fila("Ninguno".to_owned()),
        Value::Array(lista) => {
            for (i, valor) in lista.iter().enumerate() {
                let ruta = if lista.len() == 1 {
                    ruta.to_owned()
                } else {
                    format!("{ruta} {}", i + 1)
                };
                recorrer(&ruta, clave, valor, filas);
            }
        }
        Value::Bool(si) => fila(if *si { "Sí" } else { "No" }.to_owned()),
        Value::String(texto) => fila(texto.clone()),
        otro => fila(otro.to_string()),
    }
}
