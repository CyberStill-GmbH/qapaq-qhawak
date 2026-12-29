//! Fichas de familias, para el equipo y el SOC. No llegan al teléfono: solo existen al compilar.

use std::collections::BTreeSet;
use std::fmt::Write;

use aplicacion::EvaluadorReglas;
use dominio::{Ambito, Etapa, Fecha, IdSenal, Lectura, Senales};
use serde::Deserialize;

use crate::conjunto::ConjuntoReglas;

const NO_CONSTA: &str = "no_consta";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fuente {
    id: String,
    titulo: String,
    editor: String,
    fecha: String,
    leida: String,
    url: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TextoConFuente {
    texto: String,
    fuentes: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EtapaDescrita {
    etapa: String,
    texto: String,
    fuentes: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Comportamiento {
    nombre: String,
    senales: Vec<String>,
    avisa: Vec<String>,
}

/// Una ficha, tal como se escribe.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Familia {
    id: String,
    nombre: String,
    resumen: String,
    consultado: String,
    fuentes: Vec<Fuente>,
    etapas: Vec<EtapaDescrita>,
    visible: Vec<String>,
    no_visible: Vec<String>,
    estable: Vec<String>,
    caduca: Vec<String>,
    contradicciones: Vec<String>,
    peru: TextoConFuente,
    tecnicas: Vec<String>,
    comportamientos: Vec<Comportamiento>,
}

/// Quién publica los informes. Un enlace a otro sitio podría ser el del propio programa dañino.
const EDITORES: [&str; 12] = [
    "attack.mitre.org",
    "cleafy.com",
    "dti.domaintools.com",
    "labs.k7computing.com",
    "securelist.com",
    "www.cleafy.com",
    "www.eset.com",
    "www.f-secure.com",
    "www.group-ib.com",
    "www.kaspersky.com",
    "www.threatfabric.com",
    "zimperium.com",
];

/// Lleva una huella, un dominio, una dirección o un nombre de paquete: caducan, y no hay una fuente aprobada para ellos.
fn lleva_indicador(texto: &str) -> bool {
    // Maneras de escribirlos para que no se abran al pulsarlos.
    let texto = texto
        .replace(['[', ']', '(', ')', '{', '}'], "")
        .replace(" punto ", ".");
    let hexadecimal = |p: &str| p.bytes().all(|b| b.is_ascii_hexdigit());
    let huella = |p: &str| {
        let junto = p.replace([':', '-', '_', '.'], "");
        let junto = junto.trim_start_matches("0x");
        junto.len() >= 32 && hexadecimal(junto)
    };
    let con_puntos = |p: &str| {
        let partes: Vec<_> = p.trim_matches(['.', '-', '_', ':']).split('.').collect();
        let numeros = partes.iter().all(|t| t.bytes().all(|b| b.is_ascii_digit()));
        // «13.2» es una versión. «10.20.30.40», una dirección.
        partes.len() > 1 && partes.iter().all(|t| !t.is_empty()) && (!numeros || partes.len() > 3)
    };
    let ipv6 = |p: &str| p.matches(':').count() > 1 && hexadecimal(&p.replace(':', ""));
    (texto.split(|c: char| !(c.is_alphanumeric() || ".-_:".contains(c))))
        .any(|p| huella(p) || con_puntos(p) || ipv6(p))
}

fn enlace_de_un_editor(url: &str) -> bool {
    let sin_esquema = url.strip_prefix("https://").unwrap_or_default();
    let sitio = sin_esquema.split('/').next().unwrap_or_default();
    EDITORES.contains(&sitio) && !url.to_lowercase().ends_with(".apk")
}

impl Familia {
    /// Lee una ficha y la valida. `archivo` debe llamarse como su `id`.
    pub fn leer(archivo: &str, bytes: &[u8]) -> Result<Self, String> {
        let ficha: Self = serde_saphyr::from_slice(bytes).map_err(|e| format!("{archivo}: {e}"))?;
        ficha
            .validar(archivo)
            .map_err(|e| format!("{archivo}: {e}"))?;
        Ok(ficha)
    }

    /// Nombre de la familia.
    pub fn nombre(&self) -> &str {
        &self.nombre
    }

    /// Técnicas de MITRE ATT&CK que cita.
    pub fn tecnicas(&self) -> &[String] {
        &self.tecnicas
    }

    fn validar(&self, archivo: &str) -> Result<(), String> {
        if archivo != format!("{}.yaml", self.id) {
            return Err("el archivo debe llamarse como su id".to_owned());
        }
        let vacias = [
            ("fuentes", self.fuentes.is_empty()),
            ("etapas", self.etapas.is_empty()),
            ("visible", self.visible.is_empty()),
            ("no_visible", self.no_visible.is_empty()),
            ("estable", self.estable.is_empty()),
            ("caduca", self.caduca.is_empty()),
            ("comportamientos", self.comportamientos.is_empty()),
            ("peru", self.peru.texto.trim().is_empty()),
            ("resumen", self.resumen.trim().is_empty()),
        ];
        if let Some((falta, _)) = vacias.iter().find(|(_, vacia)| *vacia) {
            return Err(format!("falta {falta}"));
        }
        let consultado =
            Fecha::desde_texto(&self.consultado).map_err(|_| "consultado no es una fecha")?;
        if self.textos().any(|t| t.trim().is_empty()) {
            return Err("hay un texto vacío".to_owned());
        }
        for f in &self.fuentes {
            let con_fecha =
                f.fecha == NO_CONSTA || Fecha::desde_texto(&f.fecha).is_ok_and(|f| f <= consultado);
            let bien = con_fecha
                && enlace_de_un_editor(&f.url)
                && ["completa", "resumen"].contains(&f.leida.as_str())
                && ![&f.id, &f.titulo, &f.editor]
                    .iter()
                    .any(|t| t.trim().is_empty());
            if !bien {
                return Err(format!("la fuente {} está incompleta", f.id));
            }
        }
        let ids: BTreeSet<&str> = self.fuentes.iter().map(|f| f.id.as_str()).collect();
        if ids.len() != self.fuentes.len() {
            return Err("hay fuentes repetidas".to_owned());
        }
        let citas = (self.etapas.iter().map(|e| &e.fuentes)).chain([&self.peru.fuentes]);
        let mut usadas = BTreeSet::new();
        for cita in citas {
            if cita.is_empty() || !cita.iter().all(|f| ids.contains(f.as_str())) {
                return Err("una afirmación no cita una fuente de la ficha".to_owned());
            }
            usadas.extend(cita.iter().map(String::as_str));
        }
        if let Some(sobra) = ids.difference(&usadas).next() {
            return Err(format!("la fuente {sobra} no se cita"));
        }
        if let Some(mala) = (self.etapas.iter()).find(|e| Etapa::desde_nombre(&e.etapa).is_none()) {
            return Err(format!("etapa desconocida: {}", mala.etapa));
        }
        let de_senales = self.comportamientos.iter().flat_map(|c| &c.senales);
        for s in self.visible.iter().chain(de_senales) {
            IdSenal::desde_nombre(s)
                .filter(|s| s.ambito() == Ambito::App)
                .ok_or_else(|| format!("señal desconocida: {s}"))?;
        }
        let de_fuentes = self
            .fuentes
            .iter()
            .flat_map(|f| [f.titulo.as_str(), &f.editor]);
        if let Some(texto) = self.textos().chain(de_fuentes).find(|t| lleva_indicador(t)) {
            return Err(format!("lleva un indicador que caduca: {texto}"));
        }
        Ok(())
    }

    /// Todo lo escrito, menos las fuentes y las señales.
    fn textos(&self) -> impl Iterator<Item = &str> {
        let listas = [
            &self.no_visible,
            &self.estable,
            &self.caduca,
            &self.contradicciones,
        ];
        (self.etapas.iter().map(|e| e.texto.as_str()))
            .chain(listas.into_iter().flatten().map(String::as_str))
            .chain(self.comportamientos.iter().map(|c| c.nombre.as_str()))
            .chain([self.nombre.as_str(), &self.resumen, &self.peru.texto])
    }

    /// Ejecuta sus comportamientos contra las reglas. Error si alguno no da los avisos declarados.
    pub fn comprobar(&self, reglas: &ConjuntoReglas) -> Result<(), String> {
        for c in &self.comportamientos {
            let mut senales = Senales::default();
            for id in IdSenal::todas().filter(|s| s.ambito() == Ambito::App) {
                let presente = c.senales.contains(&id.nombre());
                let valor = if presente {
                    Lectura::Presente(())
                } else {
                    Lectura::Ausente
                };
                senales.fijar(id, valor);
            }
            let resultado = reglas.evaluar(Ambito::App, &senales);
            let da: BTreeSet<_> = (resultado.hallazgos.iter())
                .map(|h| h.regla.id.texto())
                .collect();
            let espera: BTreeSet<_> = c.avisa.iter().map(String::as_str).collect();
            if da != espera {
                return Err(format!(
                    "{}: «{}» da {da:?} y se esperaba {espera:?}",
                    self.id, c.nombre
                ));
            }
        }
        Ok(())
    }
}

const INICIO: &str = "# Familias de la región

<!-- Generado con `qhawak-lab familias`. No editar a mano. -->

**En breve.** Qué publican sus fuentes de cada familia, qué puede ver Qhawak y qué no. Es para el equipo y el SOC: la persona nunca ve estos nombres. **Un aviso no prueba que sea una de ellas:** solo que el comportamiento es compatible con el que describen, y muchas apps legítimas comparten rasgos.

**Con cuidado.** Las fuentes se leyeron con una herramienta que las resume, no enteras. Antes de citarlas hacia fuera hay que releerlas. Los comportamientos se prueban con señales inventadas y con todas las reglas, también las experimentales: **en la app publicada, casi ninguna de estas avisaría todavía.**

";

/// Escribe el documento de todas las fichas, ya comprobadas.
pub fn documento(fichas: &[Familia]) -> String {
    let mut t = INICIO.to_owned();
    t.push_str(
        "## Qué avisaría\n\n| Familia | Comportamiento simulado | Avisa |\n| --- | --- | --- |\n",
    );
    for f in fichas {
        for c in &f.comportamientos {
            let avisa = if c.avisa.is_empty() {
                "**Nada. Es un hueco**".to_owned()
            } else {
                c.avisa.join(", ")
            };
            let _ = writeln!(t, "| {} | {} | {avisa} |", f.nombre, c.nombre);
        }
    }
    for f in fichas {
        let _ = write!(
            t,
            "\n## {}\n\n{} Consultado el {}.\n\n",
            f.nombre, f.resumen, f.consultado
        );
        t.push_str("| Etapa | Qué dicen las fuentes | Fuentes |\n| --- | --- | --- |\n");
        for e in &f.etapas {
            let nombre =
                Etapa::desde_nombre(&e.etapa).map_or(e.etapa.as_str(), |e| e.descripcion());
            let _ = writeln!(t, "| {nombre} | {} | {} |", e.texto, e.fuentes.join(", "));
        }
        let visibles: Vec<_> = f.visible.iter().map(|s| format!("`{s}`")).collect();
        let _ = write!(
            t,
            "\n**Qhawak puede ver:** {}.\n\n**No puede ver:**\n\n",
            visibles.join(", ")
        );
        lista(&mut t, &f.no_visible);
        t.push_str("\n**Dura entre versiones:**\n\n");
        lista(&mut t, &f.estable);
        t.push_str("\n**Caduca:**\n\n");
        lista(&mut t, &f.caduca);
        if !f.contradicciones.is_empty() {
            t.push_str("\n**No coinciden:**\n\n");
            lista(&mut t, &f.contradicciones);
        }
        let _ = write!(
            t,
            "\n**En el Perú:** {} ({})\n",
            f.peru.texto,
            f.peru.fuentes.join(", ")
        );
        let _ = write!(
            t,
            "\n**MITRE ATT&CK:** {}. Compatible con, no confirmado.\n\n",
            f.tecnicas.join(", ")
        );
        t.push_str("| Fuente | Título | Fecha |\n| --- | --- | --- |\n");
        for s in &f.fuentes {
            let fecha = if s.fecha == NO_CONSTA {
                "No consta"
            } else {
                &s.fecha
            };
            let _ = writeln!(
                t,
                "| {} | [{}]({}), {} | {fecha} |",
                s.id, s.titulo, s.url, s.editor
            );
        }
    }
    t
}

fn lista(t: &mut String, lineas: &[String]) {
    for linea in lineas {
        let _ = writeln!(t, "- {linea}");
    }
}
