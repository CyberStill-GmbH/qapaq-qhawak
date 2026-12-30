//! Compila reglas YAML y ejecuta las pruebas que cada una incluye. Solo para el equipo de compilación.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use aplicacion::EvaluadorReglas;
use dominio::{
    Ambito, Cadena, DeteccionSinActivar, Etapa, IdCadena, IdRegla, IdSenal, Lectura, Motivo, Pista,
    ReferenciaRegla, Senales, Valor,
};

use crate::cadena::{CadenaTexto, DocumentacionTexto};
use crate::conjunto::{Canal, ConjuntoReglas};
use crate::error::ErrorRegla;
use crate::formato::{EscenariosTexto, EvasionTexto, PruebaTexto, ReglaTexto};
use crate::limites;
use crate::regla::{Condicion, Estado, Regla};

/// Bytes de un archivo YAML.
pub const ARCHIVO_BYTES: usize = 64 * 1024;

/// Qué falló en un archivo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Causa {
    /// El archivo supera [`ARCHIVO_BYTES`].
    DemasiadoGrande,
    /// YAML no válido. Incluye el mensaje del analizador: los YAML son propios y no contienen datos privados.
    Yaml(String),
    /// El archivo no se llama como la regla.
    NombreDistinto,
    /// La regla no es válida.
    Regla(ErrorRegla),
    /// Falta un caso `detecta`, `legitimo` o `incompleto`.
    FaltaCaso(&'static str),
    /// Una prueba está mal escrita.
    PruebaInvalida(String),
    /// Una prueba no dio lo esperado.
    PruebaFallida(String),
    /// Un escenario no dio lo esperado. Incluye el resultado real.
    EscenarioFallido(&'static str, &'static str),
    /// Una evasión no dio lo declarado, u otra regla que nombra no la ve. Incluye el resultado real.
    EvasionFallida(String, &'static str),
}

/// Fallo al compilar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorCompilacion {
    /// Archivo, o vacío si el fallo es del conjunto.
    pub archivo: String,
    /// Causa.
    pub causa: Causa,
}

impl fmt::Display for ErrorCompilacion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.archivo.is_empty() {
            write!(f, "{}: ", self.archivo)?;
        }
        match &self.causa {
            Causa::DemasiadoGrande => write!(f, "supera {ARCHIVO_BYTES} bytes"),
            Causa::Yaml(mensaje) => write!(f, "YAML no válido: {mensaje}"),
            Causa::NombreDistinto => f.write_str("el archivo debe llamarse como el id de la regla"),
            Causa::Regla(error) => error.fmt(f),
            Causa::FaltaCaso(caso) => write!(f, "falta una prueba con caso «{caso}»"),
            Causa::PruebaInvalida(nombre) => write!(f, "prueba mal escrita: {nombre}"),
            Causa::PruebaFallida(nombre) => write!(f, "prueba fallida: {nombre}"),
            Causa::EvasionFallida(nombre, real) => write!(
                f,
                "la evasión «{nombre}» da «{real}», o alguna regla de `la_ve` no la ve"
            ),
            Causa::EscenarioFallido(nombre, real) => {
                write!(f, "el escenario {nombre} da «{real}»")
            }
        }
    }
}

impl std::error::Error for ErrorCompilacion {}

/// Evasión ya ejecutada, para documentarla.
struct Evasion {
    nombre: String,
    resultado: &'static str,
    la_ve: Vec<IdRegla>,
    comprobada: &'static str,
    nota: String,
}

/// Todas las reglas y cadenas, validadas y probadas, con lo que solo sirve para documentarlas.
pub struct Fuentes {
    completo: ConjuntoReglas,
    evasiones: BTreeMap<IdRegla, Vec<Evasion>>,
    documentos: BTreeMap<IdCadena, DocumentacionTexto>,
}

/// Compila archivos `(nombre, contenido)`. El orden de los archivos no influye en el resultado. Todas las reglas se
/// validan y se prueban; las experimentales se dejan fuera del canal de publicación.
pub fn compilar<'a>(
    version: u64,
    canal: Canal,
    archivos: impl IntoIterator<Item = (&'a str, &'a [u8])>,
) -> Result<ConjuntoReglas, ErrorCompilacion> {
    Fuentes::nuevas(version, archivos)?.para(canal)
}

fn del_conjunto(error: ErrorRegla) -> ErrorCompilacion {
    ErrorCompilacion {
        archivo: String::new(),
        causa: Causa::Regla(error),
    }
}

impl Fuentes {
    /// Lee, valida y prueba los YAML. Los que empiezan por `CAD-` son cadenas.
    pub fn nuevas<'a>(
        version: u64,
        archivos: impl IntoIterator<Item = (&'a str, &'a [u8])>,
    ) -> Result<Self, ErrorCompilacion> {
        let mut reglas = Vec::new();
        let mut cadenas = Vec::new();
        let mut escritas = Vec::new();
        let mut documentos = BTreeMap::new();
        for (archivo, bytes) in archivos {
            let falla = |causa| ErrorCompilacion {
                archivo: archivo.to_owned(),
                causa,
            };
            if archivo.starts_with("CAD-") {
                let (cadena, documento) = compilar_cadena(archivo, bytes).map_err(falla)?;
                documentos.insert(cadena.id.clone(), documento);
                cadenas.push(cadena);
            } else {
                let (regla, evasiones) = compilar_archivo(archivo, bytes).map_err(falla)?;
                escritas.push((archivo, regla.id.clone(), regla.ambito(), evasiones));
                reglas.push(regla);
            }
        }
        let completo = ConjuntoReglas::nuevo(version, Canal::Laboratorio, reglas)
            .and_then(|c| c.con_cadenas(cadenas))
            .map_err(del_conjunto)?;
        let mut evasiones = BTreeMap::new();
        for (archivo, id, ambito, textos) in escritas {
            let probadas = probar_evasiones(&completo, &id, ambito, textos).map_err(|causa| {
                ErrorCompilacion {
                    archivo: archivo.to_owned(),
                    causa,
                }
            })?;
            evasiones.insert(id, probadas);
        }
        Ok(Self {
            completo,
            evasiones,
            documentos,
        })
    }

    /// Conjunto para un canal.
    pub fn para(&self, canal: Canal) -> Result<ConjuntoReglas, ErrorCompilacion> {
        let completo = &self.completo;
        let entra = |r: &Regla| match r.estado {
            Estado::Activa => true,
            Estado::Experimental => canal == Canal::Laboratorio,
            Estado::Inactiva => false,
        };
        let (dentro, fuera): (Vec<_>, Vec<_>) =
            (completo.reglas().iter().cloned()).partition(entra);
        // Lo que se deja fuera se declara, para que el informe no parezca más completo de lo que es.
        let sin_activar = fuera.into_iter().map(|r| DeteccionSinActivar {
            regla: ReferenciaRegla {
                id: r.id,
                version: r.version,
            },
            titulo: r.titulo,
        });
        // Una cadena no detecta nada: apagada no deja nada sin comprobar.
        let cadenas = completo
            .cadenas()
            .iter()
            .filter(|c| canal == Canal::Laboratorio || !c.experimental);
        ConjuntoReglas::nuevo(completo.version(), canal, dentro)
            .and_then(|c| c.declarar_sin_activar(sin_activar.collect()))
            .and_then(|c| c.con_cadenas(cadenas.cloned().collect()))
            .map_err(del_conjunto)
    }
}

fn compilar_cadena(archivo: &str, bytes: &[u8]) -> Result<(Cadena, DocumentacionTexto), Causa> {
    if bytes.len() > ARCHIVO_BYTES {
        return Err(Causa::DemasiadoGrande);
    }
    let mut texto: CadenaTexto =
        serde_saphyr::from_slice(bytes).map_err(|e| Causa::Yaml(e.to_string()))?;
    if archivo != format!("{}.yaml", texto.id) {
        return Err(Causa::NombreDistinto);
    }
    let documento = (texto.documentacion.take()).ok_or(Causa::FaltaCaso("documentacion"))?;
    Ok((texto.convertir().map_err(Causa::Regla)?, documento))
}

fn compilar_archivo(archivo: &str, bytes: &[u8]) -> Result<(Regla, Vec<EvasionTexto>), Causa> {
    if bytes.len() > ARCHIVO_BYTES {
        return Err(Causa::DemasiadoGrande);
    }
    let mut texto: ReglaTexto =
        serde_saphyr::from_slice(bytes).map_err(|e| Causa::Yaml(e.to_string()))?;
    if archivo != format!("{}.yaml", texto.id) {
        return Err(Causa::NombreDistinto);
    }
    let pruebas = texto.pruebas.take().unwrap_or_default();
    let escenarios = texto.escenarios.take();
    let evasiones = texto.evasiones.take().unwrap_or_default();
    let regla = texto.convertir().map_err(Causa::Regla)?;
    regla.validar().map_err(Causa::Regla)?;
    probar(&regla, &pruebas)?;
    probar_escenarios(&regla, escenarios)?;
    Ok((regla, evasiones))
}

/// Ejecuta cada evasión con todas las reglas a la vez: si otra la ve, tiene que verla de verdad.
fn probar_evasiones(
    completo: &ConjuntoReglas,
    id: &IdRegla,
    ambito: Ambito,
    textos: Vec<EvasionTexto>,
) -> Result<Vec<Evasion>, Causa> {
    let invalida = |t: &EvasionTexto| Causa::PruebaInvalida(t.nombre.clone());
    let elegir =
        |opciones: &[&'static str], texto: &str| opciones.iter().copied().find(|o| *o == texto);
    let mut probadas = Vec::new();
    for texto in textos {
        let resultado = elegir(&["detecta", "incompleto", "no_detecta"], &texto.resultado);
        let comprobada = elegir(
            &["emulador", "documentacion", "razonada"],
            &texto.comprobada,
        );
        let (Some(resultado), Some(comprobada)) = (resultado, comprobada) else {
            return Err(invalida(&texto));
        };
        if texto.nota.trim().is_empty() {
            return Err(invalida(&texto));
        }
        let mut senales = Senales::default();
        for prueba in &texto.senales {
            let senal = IdSenal::desde_nombre(&prueba.senal).filter(|s| s.ambito() == ambito);
            let (Some(senal), Some(valor)) = (senal, estado_de_prueba(&prueba.estado)) else {
                return Err(invalida(&texto));
            };
            if !senales.agregar(senal, valor) {
                return Err(invalida(&texto));
            }
        }
        for senal in IdSenal::todas().filter(|s| s.ambito() == ambito) {
            // Devuelve `false`, sin cambiar nada, si la evasión ya la fijó.
            let _ = senales.agregar(senal, Lectura::Ausente);
        }
        let evaluado = completo.evaluar(ambito, &senales);
        let cumple = |id: &IdRegla| {
            (evaluado.hallazgos.iter()).any(|h| h.regla.id == *id || h.sustituye.contains(id))
        };
        let real = if cumple(id) {
            "detecta"
        } else if evaluado.sin_comprobar.iter().any(|r| r.regla.id == *id) {
            "incompleto"
        } else {
            "no_detecta"
        };
        let la_ve = (texto.la_ve.iter())
            .map(|t| {
                IdRegla::nuevo(t)
                    .ok()
                    .filter(|otra| otra != id && cumple(otra))
            })
            .collect::<Option<Vec<_>>>();
        let Some(la_ve) = la_ve.filter(|_| real == resultado) else {
            return Err(Causa::EvasionFallida(texto.nombre, real));
        };
        probadas.push(Evasion {
            nombre: texto.nombre,
            resultado,
            la_ve,
            comprobada,
            nota: texto.nota.trim().to_owned(),
        });
    }
    let burla = |e: &Evasion| e.resultado != "detecta";
    if ambito == Ambito::App
        && (probadas.len() < 2 || probadas.len() > limites::LISTA || !probadas.iter().any(burla))
    {
        return Err(Causa::FaltaCaso("evasiones"));
    }
    Ok(probadas)
}

fn estado_de_prueba(texto: &str) -> Option<Valor> {
    Some(match texto {
        "presente" => Lectura::Presente(()),
        "ausente" => Lectura::Ausente,
        "no_comprobable" => Lectura::NoComprobable(Motivo::ErrorLectura),
        _ => return None,
    })
}

fn probar(regla: &Regla, pruebas: &[PruebaTexto]) -> Result<(), Causa> {
    for caso in ["detecta", "legitimo", "incompleto"] {
        if !pruebas.iter().any(|p| p.caso == caso) {
            return Err(Causa::FaltaCaso(caso));
        }
    }
    if pruebas.len() > limites::LISTA {
        return Err(Causa::PruebaInvalida("demasiadas pruebas".to_owned()));
    }
    let conjunto = sola(regla)?;
    for prueba in pruebas {
        let invalida = || Causa::PruebaInvalida(prueba.nombre.clone());
        let senales = senales_de_prueba(regla, prueba).ok_or_else(invalida)?;
        let resultado = conjunto.evaluar(regla.ambito(), &senales);
        let detecta = !resultado.hallazgos.is_empty();
        let incompleta = !resultado.sin_comprobar.is_empty();
        let esperado = match prueba.caso.as_str() {
            "detecta" => detecta,
            "legitimo" => !detecta && !incompleta,
            "incompleto" => incompleta,
            _ => return Err(invalida()),
        };
        if !esperado {
            return Err(Causa::PruebaFallida(prueba.nombre.clone()));
        }
    }
    Ok(())
}

/// La regla sin sus sustituciones, que dependen de otras.
fn sola(regla: &Regla) -> Result<ConjuntoReglas, Causa> {
    let mut regla = regla.clone();
    regla.sustituye.clear();
    ConjuntoReglas::nuevo(1, Canal::Laboratorio, vec![regla]).map_err(Causa::Regla)
}

/// App oculta e instalada fuera de Play que cumple a la vez ESP-02 y TRO-01.
const ESPIA_Y_TROYANO: [&str; 6] = [
    "accesibilidad.activo",
    "superposicion.declarado",
    "notificaciones.activo",
    "sms.concedido",
    "app.sin_icono_visible",
    "app.instalador_fuera_de_play",
];

/// Cada regla de apps declara qué hace ante tres apps de referencia, iguales para todas.
fn probar_escenarios(regla: &Regla, declarados: Option<EscenariosTexto>) -> Result<(), Causa> {
    let declarados = match (regla.ambito(), declarados) {
        (Ambito::App, Some(declarados)) => declarados,
        (Ambito::App, None) => return Err(Causa::FaltaCaso("escenarios")),
        (Ambito::Dispositivo, None) => return Ok(()),
        (Ambito::Dispositivo, Some(_)) => {
            return Err(Causa::PruebaInvalida("escenarios".to_owned()));
        }
    };
    let conjunto = sola(regla)?;
    for (nombre, esperado, extra) in [
        ("espia_y_troyano", declarados.espia_y_troyano, None),
        (
            "tienda_fabricante",
            declarados.tienda_fabricante,
            Some("app.tienda_verificada"),
        ),
        (
            "supervision_con_accesos",
            declarados.supervision_con_accesos,
            Some("identidad.supervision_confirmada"),
        ),
    ] {
        let mut senales = Senales::default();
        for id in IdSenal::todas() {
            let texto = id.nombre();
            let presente = ESPIA_Y_TROYANO.iter().chain(&extra).any(|n| *n == texto);
            let valor = if presente {
                Lectura::Presente(())
            } else {
                Lectura::Ausente
            };
            senales.fijar(id, valor);
        }
        let resultado = conjunto.evaluar(Ambito::App, &senales);
        let real = match resultado.hallazgos.first() {
            Some(h) if h.rebajado => "rebajada",
            Some(_) => "detecta",
            None => "no_aplica",
        };
        if esperado != real {
            return Err(Causa::EscenarioFallido(nombre, real));
        }
    }
    Ok(())
}

/// Las señales de la regla que la prueba no menciona cuentan como ausentes.
fn senales_de_prueba(regla: &Regla, prueba: &PruebaTexto) -> Option<Senales> {
    let propias = regla.condicion.senales();
    let mut senales = Senales::default();
    for texto in &prueba.senales {
        let id = IdSenal::desde_nombre(&texto.senal)?;
        // Una señal ajena a la regla no probaría nada.
        if !propias.contains(&id) && !regla.salvo.contains(&id) {
            return None;
        }
        let valor = estado_de_prueba(&texto.estado)?;
        if !senales.agregar(id, valor) {
            return None;
        }
    }
    for &id in propias.iter().chain(&regla.salvo) {
        // Devuelve `false`, sin cambiar nada, si la prueba ya la fijó.
        let _ = senales.agregar(id, Lectura::Ausente);
    }
    Some(senales)
}

impl Fuentes {
    /// Documentación de las reglas en Markdown.
    pub fn catalogo(&self) -> String {
        let mut texto = String::from(
            "# Catálogo de reglas\n\n<!-- Generado con `qhawak-lab catalogo`. No editar a mano. -->\n",
        );
        if self.completo.reglas().is_empty() {
            texto.push_str("\nTodavía no hay reglas de detección aprobadas.\n");
        }
        for regla in self.completo.reglas() {
            describir_regla(regla, &mut texto);
            let evasiones = self.evasiones.get(&regla.id).into_iter().flatten();
            // Las del teléfono no tienen: solo describen un ajuste.
            if regla.ambito() == Ambito::App {
                self.describir_evasiones(evasiones, &mut texto);
            }
        }
        texto
    }

    fn describir_evasiones<'a>(
        &self,
        evasiones: impl Iterator<Item = &'a Evasion>,
        texto: &mut String,
    ) {
        texto.push_str(
            "\nCómo se puede burlar. El compilador ejecuta cada caso:\n\n| Manera | Qué ocurre | Otra regla que la ve | De dónde sale | Nota |\n| --- | --- | --- | --- | --- |\n",
        );
        for e in evasiones {
            let resultado = match e.resultado {
                "detecta" => "Se detecta igual",
                "incompleto" => "Queda sin comprobar, y se dice",
                _ => "**No se detecta**",
            };
            let origen = match e.comprobada {
                "emulador" => "Emulador",
                "documentacion" => "Documentación de Android",
                _ => "Razonamiento, sin comprobar",
            };
            let nombrar = |id: &IdRegla| {
                let experimental = (self.completo.reglas().iter())
                    .any(|r| r.id == *id && r.estado == Estado::Experimental);
                if experimental {
                    format!("{id}, solo en laboratorio")
                } else {
                    id.to_string()
                }
            };
            let otras: Vec<_> = e.la_ve.iter().map(nombrar).collect();
            let otras = if otras.is_empty() {
                "Ninguna".to_owned()
            } else {
                otras.join("; ")
            };
            texto.push_str(&format!(
                "| {} | {resultado} | {otras} | {origen} | {} |\n",
                e.nombre, e.nota
            ));
        }
    }

    /// Documentación de las cadenas en Markdown, con un diagrama por cadena.
    pub fn cadenas(&self) -> String {
        let mut texto = String::from(
            "# Cadenas de ataque\n\n<!-- Generado con `qhawak-lab cadenas`. No editar a mano. -->\n\n\
             **En breve.** Una cadena cuenta como una sola historia varios avisos de la misma app, o de la app y de quien \
             la trajo. No detecta nada por sí sola: solo explica reglas que ya se cumplieron. Todas son experimentales y \
             están apagadas en publicación.\n\nEn los diagramas, «●» marca lo que tiene que verse para reconocer la \
             cadena. Lo demás se cuenta si se ve, y si no, se dice que falta. Citar una técnica de MITRE ATT&CK significa \
             «compatible con», no que haya ocurrido. Las flechas \
             ordenan las etapas para leerlas: no indican qué pasó antes.\n",
        );
        for cadena in self.completo.cadenas() {
            if let Some(documento) = self.documentos.get(&cadena.id) {
                describir_cadena(cadena, documento, &mut texto);
            }
        }
        texto
    }
}

fn describir_cadena(cadena: &Cadena, d: &DocumentacionTexto, texto: &mut String) {
    // La primera frase de la casilla lleva mayúscula; las demás la continúan.
    let frase = |p: &Pista, primera: bool| match p {
        Pista::Regla(id) => id.to_string(),
        otra if primera => otra.si().to_owned(),
        otra => {
            let mut letras = otra.si().chars();
            let inicial = letras.next().into_iter().flat_map(char::to_lowercase);
            inicial.chain(letras).collect()
        }
    };
    let unir = |grupos: &[Vec<Pista>], entre: &str| {
        let textos: Vec<_> = (grupos.iter().enumerate())
            .map(|(i, g)| {
                let frases: Vec<_> = (g.iter().enumerate())
                    .map(|(j, p)| frase(p, i == 0 && j == 0))
                    .collect();
                frases.join(", o ")
            })
            .collect();
        textos.join(entre)
    };
    texto.push_str(&format!(
        "\n## {} · {}\n\n{}\n\n```mermaid\nflowchart LR\n    accTitle: {}\n    accDescr: {}\n",
        cadena.id,
        d.nombre,
        d.resumen.trim(),
        d.nombre,
        d.resumen.trim()
    ));
    for (i, etapa) in cadena.etapas.iter().enumerate() {
        let marca = if etapa.obligatoria { "● " } else { "" };
        let detalle = if etapa.exige.is_empty() {
            "Android no permite verlo".to_owned()
        } else {
            unir(&etapa.exige, "<br/>y ")
        };
        let titulo = titulo_de_etapa(etapa.etapa);
        texto.push_str(&format!("    E{i}[\"{marca}{titulo}<br/>{detalle}\"]\n"));
    }
    let nodos: Vec<_> = (0..cadena.etapas.len()).map(|i| format!("E{i}")).collect();
    texto.push_str(&format!(
        "    {}\n```\n\n*Qué mirar: las cajas con «●» son las únicas que deciden.*\n\n| Etapa | Hace falta | Qué mira | Técnicas |\n| --- | --- | --- | --- |\n",
        nodos.join(" --> ")
    ));
    for etapa in &cadena.etapas {
        let tecnicas: BTreeSet<_> = etapa.citas.iter().map(|(_, t)| t.as_str()).collect();
        let tecnicas: Vec<_> = tecnicas.into_iter().collect();
        texto.push_str(&format!(
            "| {} | {} | {} | {} |\n",
            titulo_de_etapa(etapa.etapa),
            if etapa.obligatoria { "Sí" } else { "No" },
            if etapa.exige.is_empty() {
                "Android no permite verlo".to_owned()
            } else {
                unir(&etapa.exige, "; y además ")
            },
            if tecnicas.is_empty() {
                "—".to_owned()
            } else {
                tecnicas.join(", ")
            }
        ));
    }
    for (antes, despues) in &cadena.orden {
        texto.push_str(&format!(
            "\n**Orden esperado:** primero {}, después {}. Si se sabe que fue al revés, no se reconoce la cadena.\n",
            antes.descripcion(),
            despues.descripcion()
        ));
    }
    texto.push_str(&format!(
        "\n**Se corta así:** {}\n\n**No ve:**\n\n",
        d.se_corta.trim()
    ));
    for limite in &d.no_ve {
        texto.push_str(&format!("- {limite}\n"));
    }
}

const fn titulo_de_etapa(etapa: Etapa) -> &'static str {
    match etapa {
        Etapa::Entrada => "Entrada",
        Etapa::Engano => "Engaño",
        Etapa::InstalacionDeOtra => "Instalación de otra app",
        Etapa::Accesos => "Accesos",
        Etapa::Control => "Control",
        Etapa::Ocultamiento => "Ocultamiento",
        Etapa::RoboDeCodigos => "Robo de códigos",
    }
}

fn describir_regla(regla: &Regla, texto: &mut String) {
    let lista = |elementos: Vec<String>| {
        if elementos.is_empty() {
            "ninguna".to_owned()
        } else {
            elementos.join(", ")
        }
    };
    let filas = [
        ("Versión", regla.version.to_string()),
        ("Estado", regla.estado.nombre().to_owned()),
        (
            "Clasificación",
            regla.clasificacion.descripcion().to_owned(),
        ),
        ("Gravedad", regla.gravedad.descripcion().to_owned()),
        ("Confianza", regla.confianza.descripcion().to_owned()),
        ("Primer paso", regla.guia.descripcion().to_owned()),
        ("MITRE ATT&CK Mobile", lista(regla.tecnicas.clone())),
        ("Condición", describir_condicion(&regla.condicion)),
        (
            "Salvo",
            lista(
                regla
                    .salvo
                    .iter()
                    .map(|s| format!("`{}`", s.nombre()))
                    .collect(),
            ),
        ),
        (
            "Sustituye a",
            lista(regla.sustituye.iter().map(ToString::to_string).collect()),
        ),
    ];
    texto.push_str(&format!(
        "\n## {} · {}\n\n{}\n\n| Campo | Valor |\n| --- | --- |\n",
        regla.id, regla.titulo, regla.explicacion
    ));
    for (campo, valor) in filas {
        texto.push_str(&format!("| {campo} | {valor} |\n"));
    }
    if let Some(rebaja) = &regla.tienda_verificada {
        texto.push_str(&format!(
            "\nDesde una tienda del fabricante verificada pasa a «{}», gravedad {} y guía prudente: {}\n",
            rebaja.titulo,
            rebaja.gravedad.nombre(),
            rebaja.explicacion
        ));
    }
    if let Some(variante) = &regla.variante {
        texto.push_str(&format!(
            "\nSi solo se cumple `{}` pasa a «{}», gravedad {} y primer paso «{}»: {}\n",
            variante.senal.nombre(),
            variante.titulo,
            variante.gravedad.nombre(),
            variante.guia.descripcion(),
            variante.explicacion
        ));
    }
    texto.push_str("\nFalsos positivos conocidos:\n\n");
    for causa in &regla.falsos_positivos {
        texto.push_str(&format!("- {causa}\n"));
    }
}

fn describir_condicion(condicion: &Condicion) -> String {
    let unir = |partes: &[Condicion], union: &str| {
        let textos: Vec<_> = partes.iter().map(describir_condicion).collect();
        format!("({})", textos.join(union))
    };
    match condicion {
        Condicion::Senal(id) => format!("`{}`", id.nombre()),
        Condicion::Todas(partes) => unir(partes, " y "),
        Condicion::Alguna(partes) => unir(partes, " o "),
        Condicion::AlMenos { cantidad, de } => format!("al menos {cantidad} de {}", unir(de, ", ")),
    }
}
