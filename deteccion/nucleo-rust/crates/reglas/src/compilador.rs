//! Compila reglas YAML y ejecuta las pruebas que cada una incluye. Solo para el equipo de compilación.

use std::fmt;

use aplicacion::EvaluadorReglas;
use dominio::{Ambito, DeteccionSinActivar, IdSenal, Lectura, Motivo, ReferenciaRegla, Senales};

use crate::conjunto::{Canal, ConjuntoReglas};
use crate::error::ErrorRegla;
use crate::formato::{EscenariosTexto, PruebaTexto, ReglaTexto};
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
            Causa::EscenarioFallido(nombre, real) => {
                write!(f, "el escenario {nombre} da «{real}»")
            }
        }
    }
}

impl std::error::Error for ErrorCompilacion {}

/// Compila archivos `(nombre, contenido)`. El orden de los archivos no influye en el resultado. Todas las reglas se
/// validan y se prueban; las experimentales se dejan fuera del canal de publicación.
pub fn compilar<'a>(
    version: u64,
    canal: Canal,
    archivos: impl IntoIterator<Item = (&'a str, &'a [u8])>,
) -> Result<ConjuntoReglas, ErrorCompilacion> {
    let mut reglas = Vec::new();
    for (archivo, bytes) in archivos {
        let regla = compilar_archivo(archivo, bytes).map_err(|causa| ErrorCompilacion {
            archivo: archivo.to_owned(),
            causa,
        })?;
        reglas.push(regla);
    }
    let del_conjunto = |error| ErrorCompilacion {
        archivo: String::new(),
        causa: Causa::Regla(error),
    };
    let completo =
        ConjuntoReglas::nuevo(version, Canal::Laboratorio, reglas).map_err(del_conjunto)?;
    if canal == Canal::Laboratorio {
        return Ok(completo);
    }
    let (activas, experimentales): (Vec<_>, Vec<_>) = completo
        .reglas()
        .iter()
        .cloned()
        .partition(|r| r.estado == Estado::Activa);
    // Lo que se deja fuera se declara, para que el informe no parezca más completo de lo que es.
    let sin_activar = experimentales.into_iter().map(|r| DeteccionSinActivar {
        regla: ReferenciaRegla {
            id: r.id,
            version: r.version,
        },
        titulo: r.titulo,
    });
    ConjuntoReglas::nuevo(version, canal, activas)
        .and_then(|c| c.declarar_sin_activar(sin_activar.collect()))
        .map_err(del_conjunto)
}

fn compilar_archivo(archivo: &str, bytes: &[u8]) -> Result<Regla, Causa> {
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
    let regla = texto.convertir().map_err(Causa::Regla)?;
    regla.validar().map_err(Causa::Regla)?;
    probar(&regla, &pruebas)?;
    probar_escenarios(&regla, escenarios)?;
    Ok(regla)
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
        let valor = match texto.estado.as_str() {
            "presente" => Lectura::Presente(()),
            "ausente" => Lectura::Ausente,
            "no_comprobable" => Lectura::NoComprobable(Motivo::ErrorLectura),
            _ => return None,
        };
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

/// Genera la documentación de las reglas en Markdown.
pub fn catalogo(conjunto: &ConjuntoReglas) -> String {
    let mut texto = String::from(
        "# Catálogo de reglas\n\n<!-- Generado con `qhawak-lab catalogo`. No editar a mano. -->\n",
    );
    if conjunto.reglas().is_empty() {
        texto.push_str("\nTodavía no hay reglas de detección aprobadas.\n");
    }
    for regla in conjunto.reglas() {
        describir_regla(regla, &mut texto);
    }
    texto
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
