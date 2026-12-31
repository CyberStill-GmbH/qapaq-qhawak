//! Control de especificaciones (ADR 0011): cada requisito hecho tiene una prueba que lo cita.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use crate::Resultado;

/// Requisito, como `("S04", 3)`.
type Id = (String, u32);

struct Requisito {
    retirado: bool,
    de_app: bool,
}

#[derive(Default)]
struct Especificaciones {
    requisitos: BTreeMap<Id, Requisito>,
    /// Estado de la tarea menos avanzada que lo contiene.
    hechos: BTreeMap<Id, bool>,
    titulos: BTreeMap<String, String>,
    pruebas: BTreeMap<Id, BTreeSet<String>>,
    fallos: Vec<String>,
}

fn nombrar((capacidad, numero): &Id) -> String {
    format!("{capacidad}-R{numero:02}")
}

/// `**S04-R03.** texto`
fn requisito(linea: &str) -> Option<(Id, &str)> {
    let (id, texto) = linea.strip_prefix("**S")?.split_once(".**")?;
    let (capacidad, numero) = id.split_once("-R")?;
    Some((
        (format!("S{capacidad}"), numero.parse().ok()?),
        texto.trim(),
    ))
}

/// `R01, R04, R07 a R10`
///
/// `None` si algo no se entiende: ignorarlo daría por hecho un requisito pendiente.
fn lista(celda: &str) -> Option<Vec<u32>> {
    if celda == "—" {
        return Some(Vec::new());
    }
    let numero = |t: &str| t.trim().strip_prefix('R')?.parse::<u32>().ok();
    let mut numeros = Vec::new();
    for tramo in celda.split(',') {
        let (desde, hasta) = tramo.split_once(" a ").unwrap_or((tramo, tramo));
        numeros.extend(numero(desde)?..=numero(hasta)?);
    }
    Some(numeros)
}

/// `Hecha`, o `Hecha.` y una nota. «Hecha en parte» no es ninguna de las dos. `None` si no se entiende.
fn hecha(estado: &str) -> Option<bool> {
    let (palabra, _) = estado.split_once(['.', ':']).unwrap_or((estado, ""));
    match palabra {
        "Hecha" => Some(true),
        "Pendiente" | "Bloqueada" | "En curso" => Some(false),
        _ => None,
    }
}

/// Pruebas de un archivo que citan un requisito. No cuentan las comentadas, las que se ignoran ni las funciones que no
/// son pruebas.
fn pruebas(texto: &str) -> Vec<(Id, String)> {
    let mut salida = Vec::new();
    let mut comentario = false;
    let (mut marcada, mut ignorada) = (false, false);
    for linea in texto.lines().map(str::trim_start) {
        if comentario || linea.starts_with("/*") {
            comentario = !linea.contains("*/");
            continue;
        }
        if linea.starts_with("#[") || linea.starts_with('@') {
            marcada |= linea.starts_with("#[test]") || linea.starts_with("@Test");
            ignorada |= linea.starts_with("#[ignore") || linea.contains("@Ignore");
            continue;
        }
        if linea.is_empty() || linea.starts_with("//") {
            continue;
        }
        if let Some(cita) = prueba(linea)
            && (linea.starts_with("espera ") || marcada && !ignorada)
        {
            salida.push(cita);
        }
        (marcada, ignorada) = (false, false);
    }
    salida
}

/// Nombre de una prueba de Rust, de Kotlin o del emulador, si cita un requisito.
fn prueba(linea: &str) -> Option<(Id, String)> {
    let linea = linea.trim_start();
    let nombre = if let Some(resto) = linea.strip_prefix("fn ") {
        resto.split('(').next()?
    } else if let Some(resto) = linea.strip_prefix("fun `") {
        resto.split('`').next()?
    } else if let Some(resto) = linea.strip_prefix("fun ") {
        resto.split('(').next()?
    } else {
        linea.strip_prefix("espera 's")?;
        linea.split('\'').nth(1)?
    };
    let (capacidad, resto) = nombre.strip_prefix('s')?.split_at_checked(2)?;
    let (numero, resto) = resto.strip_prefix("_r")?.split_at_checked(2)?;
    if !resto.starts_with(['_', ' ']) || capacidad.parse::<u32>().is_err() {
        return None;
    }
    Some((
        (format!("S{capacidad}"), numero.parse().ok()?),
        nombre.trim().to_owned(),
    ))
}

impl Especificaciones {
    fn leer(raiz: &Path) -> Resultado<Self> {
        let mut e = Self::default();
        let mut carpetas: Vec<_> = std::fs::read_dir(raiz.join("specs"))?
            .collect::<Result<Vec<_>, _>>()?
            .iter()
            .map(std::fs::DirEntry::path)
            .filter(|r| r.is_dir())
            .collect();
        carpetas.sort();
        for carpeta in carpetas {
            let nombre = carpeta.file_name().and_then(|n| n.to_str()).unwrap_or("");
            let capacidad = nombre.split('-').next().unwrap_or("").to_owned();
            e.especificacion(
                &capacidad,
                &std::fs::read_to_string(carpeta.join("spec.md"))?,
            );
            e.tareas(
                &capacidad,
                &std::fs::read_to_string(carpeta.join("tareas.md"))?,
            );
        }
        // Las dos últimas son de la app: ahí se prueba la integración.
        for carpeta in [
            "nucleo-rust/crates",
            "recolector-android",
            "../nucleo/crates",
            "../android",
        ] {
            e.recorrer(&raiz.join(carpeta))?;
        }
        e.comprobar();
        Ok(e)
    }

    fn especificacion(&mut self, capacidad: &str, texto: &str) {
        for linea in texto.lines() {
            if let Some(titulo) = linea.strip_prefix("# ") {
                self.titulos
                    .entry(capacidad.to_owned())
                    .or_insert_with(|| titulo.to_owned());
            }
            let Some((id, texto)) = requisito(linea) else {
                if linea.contains(&format!("**{capacidad}-R")) {
                    (self.fallos).push(format!("{capacidad}: requisito mal escrito: {linea}"));
                }
                continue;
            };
            if id.0 != capacidad {
                self.fallos.push(format!(
                    "{} está en la carpeta de {capacidad}",
                    nombrar(&id)
                ));
            }
            let nuevo = Requisito {
                retirado: texto.contains("**Retirado"),
                de_app: texto.contains("**[app]**"),
            };
            if self.requisitos.insert(id.clone(), nuevo).is_some() {
                self.fallos.push(format!("{} está repetido", nombrar(&id)));
            }
        }
    }

    fn tareas(&mut self, capacidad: &str, texto: &str) {
        for linea in texto.lines().filter(|l| l.starts_with("| ")) {
            let celdas: Vec<&str> = linea.split('|').map(str::trim).collect();
            let [_, _, _, requisitos, estado, ..] = celdas.as_slice() else {
                continue;
            };
            if *requisitos == "Requisitos" || requisitos.starts_with("---") {
                continue;
            }
            let (Some(numeros), Some(hecha)) = (lista(requisitos), hecha(estado)) else {
                (self.fallos).push(format!("{capacidad}: no se entiende la tarea {linea}"));
                continue;
            };
            for numero in numeros {
                let id = (capacidad.to_owned(), numero);
                if !self.requisitos.contains_key(&id) {
                    self.fallos
                        .push(format!("Una tarea cita {}, que no existe", nombrar(&id)));
                }
                // Repartido entre varias tareas, está hecho cuando lo están todas.
                *self.hechos.entry(id).or_insert(true) &= hecha;
            }
        }
    }

    fn recorrer(&mut self, carpeta: &Path) -> Resultado<()> {
        for entrada in std::fs::read_dir(carpeta)? {
            let ruta = entrada?.path();
            let nombre = ruta.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if ruta.is_dir() {
                if !matches!(
                    nombre,
                    "target" | "build" | ".gradle" | "salida" | "resultados"
                ) {
                    self.recorrer(&ruta)?;
                }
            } else if [".rs", ".kt", ".sh"].iter().any(|e| nombre.ends_with(e)) {
                for (id, prueba) in pruebas(&std::fs::read_to_string(&ruta)?) {
                    self.pruebas.entry(id).or_default().insert(prueba);
                }
            }
        }
        Ok(())
    }

    fn comprobar(&mut self) {
        for (id, pruebas) in &self.pruebas {
            let nombre = pruebas.first().map_or("", String::as_str);
            match self.requisitos.get(id) {
                None => (self.fallos).push(format!("{nombre} cita {}, que no existe", nombrar(id))),
                Some(r) if r.retirado => {
                    (self.fallos).push(format!("{nombre} cita {}, que está retirado", nombrar(id)));
                }
                Some(_) => {}
            }
        }
        for (id, r) in &self.requisitos {
            if r.retirado {
                continue;
            }
            match self.hechos.get(id) {
                None => (self.fallos).push(format!("Ninguna tarea contiene {}", nombrar(id))),
                Some(true) if !r.de_app && !self.pruebas.contains_key(id) => {
                    (self.fallos).push(format!("{} figura hecho y no tiene prueba", nombrar(id)));
                }
                Some(_) => {}
            }
        }
    }

    fn documento(&self) -> String {
        let mut salida = String::from(
            "# Trazabilidad\n\n**En breve.** Qué prueba comprueba cada requisito. Lo genera `qhawak-lab trazabilidad`; no se edita a mano. Que exista una prueba con ese nombre no demuestra que pruebe lo correcto: eso se revisa aparte.\n",
        );
        for (capacidad, titulo) in &self.titulos {
            let suyos: Vec<_> = self
                .requisitos
                .iter()
                .filter(|(id, _)| id.0 == *capacidad)
                .collect();
            let con_prueba = suyos
                .iter()
                .filter(|(id, _)| self.pruebas.contains_key(id))
                .count();
            let _ = write!(
                salida,
                "\n## {titulo}\n\n{con_prueba} de {} requisitos con prueba.\n\n| Requisito | Estado | Pruebas |\n| --- | --- | --- |\n",
                suyos.len()
            );
            for (id, r) in suyos {
                let estado = if r.retirado {
                    "Retirado"
                } else if r.de_app {
                    "Pendiente: se prueba en la app"
                } else if self.hechos.get(id) == Some(&true) {
                    "Hecho"
                } else {
                    "Pendiente"
                };
                let pruebas: Vec<_> = (self.pruebas.get(id).into_iter().flatten())
                    .map(|p| format!("`{p}`"))
                    .collect();
                let pruebas = if pruebas.is_empty() {
                    "—".to_owned()
                } else {
                    pruebas.join("<br>")
                };
                let _ = writeln!(salida, "| {} | {estado} | {pruebas} |", nombrar(id));
            }
        }
        salida
    }
}

/// `| `ruta` | S01 |`
fn rutas(texto: &str) -> Vec<(String, String)> {
    let filas = texto.lines().filter_map(|linea| {
        let mut celdas = linea.strip_prefix("| `")?.split('|');
        let ruta = celdas.next()?.trim().trim_end_matches('`').to_owned();
        Some((ruta, celdas.next()?.trim().to_owned()))
    });
    filas.collect()
}

/// `git log --format='%x01%h %s%n%b%x02' --name-only`. Un commit que cambia el código de una capacidad cambia también su
/// especificación, o dice por qué no hace falta.
fn commits(registro: &str, rutas: &[(String, String)]) -> Vec<String> {
    const EXENCION: &str = "Sin cambio de comportamiento:";
    let mut fallos = Vec::new();
    for commit in registro.split('\u{1}').skip(1) {
        let (mensaje, archivos) = commit.split_once('\u{2}').unwrap_or((commit, ""));
        let exento = mensaje.lines().any(|l| {
            l.strip_prefix(EXENCION)
                .is_some_and(|motivo| motivo.trim().chars().count() >= 10)
        });
        if exento {
            continue;
        }
        let archivos: Vec<_> = archivos
            .lines()
            // Como en la tabla: relativas a `deteccion/`.
            .map(|a| match a.strip_prefix("deteccion/") {
                Some(dentro) => dentro.to_owned(),
                None => format!("../{a}"),
            })
            .collect();
        let tocadas: BTreeSet<_> = rutas
            .iter()
            .filter(|(ruta, _)| archivos.iter().any(|a| a.starts_with(ruta.as_str())))
            .map(|(_, capacidad)| capacidad)
            .collect();
        for capacidad in tocadas {
            let suya = format!("specs/{capacidad}-");
            if !archivos.iter().any(|a| a.starts_with(&suya)) {
                let cual = mensaje.lines().next().unwrap_or("");
                fallos.push(format!(
                    "El commit {cual} cambia el código de {capacidad} y no su especificación. Cámbiala o añade «{EXENCION} motivo»"
                ));
            }
        }
    }
    fallos
}

fn terminar(fallos: &[String]) -> Resultado<()> {
    if fallos.is_empty() {
        return Ok(());
    }
    Err(fallos.join("\n").into())
}

/// Comprueba las especificaciones y escribe el documento.
pub(crate) fn trazabilidad(raiz: &Path) -> Resultado<()> {
    let e = Especificaciones::leer(raiz)?;
    terminar(&e.fallos)?;
    print!("{}", e.documento());
    Ok(())
}

/// Comprueba los commits que llegan por la entrada estándar.
pub(crate) fn revisar_commits(raiz: &Path) -> Resultado<()> {
    let tabla = rutas(&std::fs::read_to_string(raiz.join("specs/rutas.md"))?);
    if tabla.is_empty() {
        return Err("specs/rutas.md no tiene ninguna ruta".into());
    }
    let registro = std::io::read_to_string(std::io::stdin())?;
    terminar(&commits(&registro, &tabla))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn con(spec: &str, tareas: &str, codigo: &str) -> Vec<String> {
        let mut e = Especificaciones::default();
        e.especificacion("S01", spec);
        e.tareas("S01", tareas);
        for (id, prueba) in pruebas(codigo) {
            e.pruebas.entry(id).or_default().insert(prueba);
        }
        e.comprobar();
        e.fallos
    }

    const HECHA: &str = "| 1 | Algo | R01 | Hecha |";

    #[test]
    fn un_requisito_hecho_exige_prueba() {
        let spec = "**S01-R01.** DEBE algo.";
        assert_eq!(con(spec, HECHA, "#[test]\nfn s01_r01_algo() {").len(), 0);
        for no_vale in [
            "fn s01_r01_algo() {",
            "#[test]\n#[ignore]\nfn s01_r01_algo() {",
            "/*\n#[test]\nfn s01_r01_algo() {\n*/",
        ] {
            assert_eq!(con(spec, HECHA, no_vale).len(), 1, "{no_vale}");
        }
        assert_eq!(
            con(spec, HECHA, "    @Test\n    fun `s01_r01 algo`() {").len(),
            0
        );
        assert_eq!(
            con(spec, HECHA, "    @Test\n    fun s01_r01_algo() {").len(),
            0
        );
        assert_eq!(con(spec, HECHA, "espera 's01_r01 algo' \"$x\" 1").len(), 0);
        assert_eq!(con(spec, HECHA, "// s01_r01_algo").len(), 1);
        assert_eq!(con(spec, "| 1 | Algo | R01 | Pendiente |", "").len(), 0);
        assert_eq!(con("**S01-R01.** **[app]** DEBE algo.", HECHA, "").len(), 0);
    }

    #[test]
    fn repartido_esta_hecho_cuando_lo_estan_todas() {
        let tareas = format!("{HECHA}\n| 2 | Más | R01 a R01 | Pendiente |");
        assert_eq!(con("**S01-R01.** DEBE algo.", &tareas, "").len(), 0);
    }

    #[test]
    fn citas_y_repetidos() {
        let spec = "**S01-R01.** DEBE algo.";
        let prueba = "#[test]\nfn s01_r01_a() {";
        assert_eq!(
            con(
                spec,
                HECHA,
                &format!("{prueba}\n#[test]\nfn s01_r09_b() {{")
            )
            .len(),
            1
        );
        assert_eq!(
            con("**S01-R01.** **Retirado:** motivo.", HECHA, prueba).len(),
            1
        );
        assert_eq!(con(&format!("{spec}\n{spec}"), HECHA, prueba).len(), 1);
        assert_eq!(
            con(spec, "", prueba).len(),
            1,
            "sin tarea no se sabe si está hecho"
        );
        assert_eq!(lista("R01, R04, R07 a R09"), Some(vec![1, 4, 7, 8, 9]));
    }

    #[test]
    fn lo_que_no_se_entiende_falla() {
        let spec = "**S01-R01.** DEBE algo.";
        let prueba = "#[test]\nfn s01_r01_a() {";
        for tarea in [
            "| 2 | Algo | R01 y R02 | Pendiente |",
            "| 2 | Algo | R01 | Hecha en parte. Falta Kotlin |",
            "| 2 | Algo | R01 | Casi |",
        ] {
            assert_eq!(con(spec, &format!("{HECHA}\n{tarea}"), prueba).len(), 1);
        }
        assert_eq!(
            con(&format!("{spec}\n- **S01-R02.** Otro."), HECHA, prueba).len(),
            1
        );
    }

    #[test]
    fn el_codigo_cambia_con_su_especificacion() {
        let tabla = rutas("| Ruta | Capacidad |\n| --- | --- |\n| `nucleo-rust/crates/x/` | S01 |");
        let commit = |mensaje: &str, archivos: &str| {
            commits(&format!("\u{1}abc\n{mensaje}\u{2}\n\n{archivos}\n"), &tabla).len()
        };
        let codigo = "deteccion/nucleo-rust/crates/x/src/a.rs";
        assert_eq!(commit("Cambia", codigo), 1);
        assert_eq!(
            commit(
                "Cambia",
                &format!("{codigo}\ndeteccion/specs/S01-x/spec.md")
            ),
            0
        );
        assert_eq!(
            commit(
                "Ordena\n\nSin cambio de comportamiento: solo mueve archivos",
                codigo
            ),
            0
        );
        assert_eq!(commit("Ordena\n\nSin cambio de comportamiento:", codigo), 1);
        assert_eq!(commit("Otro", "deteccion/docs/a.md"), 0);
    }
}
