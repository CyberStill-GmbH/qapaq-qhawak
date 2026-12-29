//! Parecido entre nombres visibles.

use std::collections::BTreeSet;

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;
use unicode_security::skeleton;

/// Caracteres de una etiqueta que se miran. El contrato ya la recorta a 200.
const CARACTERES: usize = 200;

/// Con menos caracteres, solo vale la igualdad: en un nombre corto, una letra distinta es otro nombre.
const CORTO: usize = 6;

/// Parecido mínimo entre dos nombres largos, en centésimas. Sale de la medición de `docs/rendimiento.md`.
pub(crate) const UMBRAL: usize = 80;

/// Palabras que usan muchas apps. No distinguen a una entidad.
const COMUNES: [&str; 27] = [
    "app",
    "apps",
    "banca",
    "banco",
    "bank",
    "billetera",
    "caja",
    "clientes",
    "cuenta",
    "de",
    "del",
    "digital",
    "el",
    "empresas",
    "financiera",
    "la",
    "mi",
    "mobile",
    "movil",
    "negocios",
    "nueva",
    "nuevo",
    "online",
    "peru",
    "pe",
    "tu",
    "y",
];

/// Cómo se une lo que se confunde. «I» y «l» solo se confunden en mayúscula, y «0» se parece a la «O»: según se pase a
/// minúsculas antes o después, se ven unas confusiones u otras. Se comparan las dos.
#[derive(Clone, Copy)]
enum Orden {
    MinusculasAntes,
    MinusculasDespues,
}

/// Un nombre visto de una de las dos maneras.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Forma {
    entero: Vec<char>,
    propias: BTreeSet<String>,
}

/// Un nombre, listo para comparar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nombre {
    /// Letras y números que se ven, antes de unir los que se confunden: «m» se vuelve «rn» y contaría doble.
    largo: usize,
    formas: [Forma; 2],
}

/// Lo que se ve, sin las diferencias que no se ven: letras de otro alfabeto, tildes, mayúsculas, espacios y caracteres
/// invisibles.
fn palabras(texto: &str, orden: Orden) -> Vec<String> {
    let recortado: String = texto.nfkc().take(CARACTERES).collect();
    let visible: String = match orden {
        Orden::MinusculasAntes => skeleton(&recortado.to_lowercase()).collect(),
        Orden::MinusculasDespues => skeleton(&recortado).collect(),
    };
    let llano: String = (visible.nfd().filter(|c| !is_combining_mark(*c)))
        .flat_map(char::to_lowercase)
        .collect();
    // El esqueleto parte la «m» en «rn», y solo la minúscula. Se vuelve a juntar: si no, contaría como dos letras.
    let llano = llano.replace("rn", "m");
    (llano.split(|c: char| c.is_whitespace() || c.is_ascii_punctuation() || "·–—•".contains(c)))
        .map(|p| {
            p.chars()
                .filter(|c| c.is_alphanumeric())
                .collect::<String>()
        })
        .filter(|p| !p.is_empty())
        .collect()
}

impl Forma {
    fn nueva(texto: &str, orden: Orden) -> Self {
        let palabras = palabras(texto, orden);
        let comunes: BTreeSet<String> = (COMUNES.iter())
            .flat_map(|c| self::palabras(c, orden))
            .collect();
        Self {
            entero: palabras.iter().flat_map(|p| p.chars()).collect(),
            propias: (palabras.into_iter())
                .filter(|p| !comunes.contains(p))
                .collect(),
        }
    }

    /// De 0 a 100.
    fn parecido(&self, otra: &Self) -> usize {
        if self.entero == otra.entero {
            return 100;
        }
        let (corto, largo) = (
            self.entero.len().min(otra.entero.len()),
            self.entero.len().max(otra.entero.len()),
        );
        // La diferencia de longitud ya es distancia: así no se calcula para casi ninguna pareja.
        if corto * 100 < largo * UMBRAL {
            return 0;
        }
        100 - distancia(&self.entero, &otra.entero) * 100 / largo
    }
}

impl Nombre {
    /// `None` si no queda ninguna letra ni número.
    pub fn nuevo(texto: &str) -> Option<Self> {
        let formas = [Orden::MinusculasAntes, Orden::MinusculasDespues];
        let formas = formas.map(|orden| Forma::nueva(texto, orden));
        let largo = (texto.nfkc().take(CARACTERES))
            .filter(|c| c.is_alphanumeric())
            .count();
        (formas.iter().all(|f| !f.entero.is_empty())).then_some(Self { largo, formas })
    }

    /// Parecido de 0 a 100. Dos nombres cortos distintos dan 0.
    pub fn parecido(&self, otro: &Self) -> usize {
        let parecidos = self.formas.iter().zip(&otro.formas);
        let mayor = parecidos.map(|(a, b)| a.parecido(b)).max().unwrap_or(0);
        if mayor == 100 || self.largo.min(otro.largo) >= CORTO {
            mayor
        } else {
            0
        }
    }

    /// ¿Se parece a este nombre protegido? También si lleva todas sus palabras propias y añade otras.
    pub fn imita(&self, protegido: &Self) -> bool {
        let parecido = self.parecido(protegido);
        let formas = self.formas.iter().zip(&protegido.formas);
        let por_palabras = |(a, b): (&Forma, &Forma)| {
            let esta = |p: &String| a.propias.iter().any(|q| cerca(q, p));
            let contiene = !b.propias.is_empty() && b.propias.iter().all(esta);
            // Si lo único que se parece son palabras comunes, no es una imitación.
            contiene || parecido >= UMBRAL && b.propias.iter().any(esta)
        };
        parecido == 100 || formas.into_iter().any(por_palabras)
    }
}

/// Dos palabras casi iguales. Las cortas, solo si son la misma.
fn cerca(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let largo = a.len().max(b.len());
    a.len().min(b.len()) >= CORTO && distancia(&a, &b) * 100 <= largo * (100 - UMBRAL)
}

/// Cambios de una letra para pasar de uno a otro. Intercambiar dos seguidas cuenta como uno.
fn distancia(a: &[char], b: &[char]) -> usize {
    let mut anterior: Vec<usize> = Vec::new();
    let mut fila: Vec<usize> = (0..=b.len()).collect();
    let en = |f: &[usize], i: usize| f.get(i).copied().unwrap_or(usize::MAX / 2);
    for (i, x) in a.iter().enumerate() {
        let mut nueva = Vec::with_capacity(fila.len());
        nueva.push(i + 1);
        for (j, y) in b.iter().enumerate() {
            let cambio = en(&fila, j) + usize::from(x != y);
            let mut menor = cambio.min(en(&fila, j + 1) + 1).min(en(&nueva, j) + 1);
            if i > 0 && j > 0 && a.get(i - 1) == Some(y) && b.get(j - 1) == Some(x) {
                menor = menor.min(en(&anterior, j - 1) + 1);
            }
            nueva.push(menor);
        }
        anterior = std::mem::replace(&mut fila, nueva);
    }
    fila.last().copied().unwrap_or_default()
}
