//! Parecido entre nombres visibles.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;
use unicode_security::skeleton;

/// Caracteres de una etiqueta que se miran, ya sin los invisibles. El contrato la recorta a 200.
const CARACTERES: usize = 200;

/// Con menos caracteres, solo vale la igualdad: en un nombre corto, una letra distinta es otro nombre.
const CORTO: usize = 6;

/// Parecido mínimo entre dos nombres largos, en centésimas. Sale de la medición de `docs/rendimiento.md`.
pub(crate) const UMBRAL: usize = 80;

/// Palabras que usan muchas apps. No distinguen a una entidad.
const COMUNES: &str = "app apps banca banco bank billetera caja clientes cuenta de del digital el empresas financiera la \
    mi mobile movil negocios nueva nuevo online peru pe tu y";

/// Lo que una imitación añade al nombre de una entidad. Con otra palabra detrás, como en «Taxi Cusco» o «BBVA México», lo
/// normal es que sea otra cosa.
const RECLAMOS: &str = "actualizacion actualizada actualizar asistencia ayuda clave claves codigo credito creditos en \
    linea oficial original pago pagos para persona personal personas plus premium prestamo prestamos pro protege proteccion \
    segura seguridad seguro soporte tarjeta tarjetas token update verificacion verificar virtual web 0 1 2 3 4 5 6 7 8 9";

/// Cómo se une lo que se confunde: según se pase a minúsculas antes o después, se ven unas confusiones u otras.
#[derive(Clone, Copy)]
enum Orden {
    MinusculasAntes,
    MinusculasDespues,
}

const ORDENES: [Orden; 2] = [Orden::MinusculasAntes, Orden::MinusculasDespues];

/// Las listas, vistas de las dos maneras.
struct Lista {
    comunes: BTreeSet<String>,
    /// Las comunes y los reclamos.
    accesorias: BTreeSet<String>,
}

static LISTAS: LazyLock<[Lista; 2]> = LazyLock::new(|| {
    ORDENES.map(|orden| {
        // De una en una: juntas pasarían del recorte.
        let vistas = |lista: &str| -> BTreeSet<String> {
            (lista.split_whitespace())
                .flat_map(|p| palabras(p, orden))
                .collect()
        };
        let comunes = vistas(COMUNES);
        let mut accesorias = comunes.clone();
        accesorias.extend(vistas(RECLAMOS));
        Lista {
            comunes,
            accesorias,
        }
    })
});

/// Un nombre visto de una de las dos maneras.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Forma {
    palabras: Vec<String>,
    entero: Vec<char>,
    /// Sin las comunes.
    propias: Vec<String>,
}

/// Un nombre, listo para comparar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nombre([Forma; 2]);

/// No se ve, o es un adorno que se escribe pequeño junto al nombre.
fn sobra(c: char) -> bool {
    matches!(c,
        '\u{AD}' | '\u{34F}' | '\u{61C}' | '\u{115F}' | '\u{1160}' | '\u{17B4}' | '\u{17B5}' | '\u{180B}'..='\u{180F}'
        | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{206F}' | '\u{3164}'
        | '\u{FE00}'..='\u{FE0F}' | '\u{FEFF}' | '\u{FFA0}' | '\u{E0000}'..='\u{E0FFF}'
        | '²' | '³' | '¹' | '\u{2070}'..='\u{209F}' | '™' | '℠' | '®' | '©')
}

/// Las letras que solo existen como dibujo, dentro de un cuadro, un círculo o una bandera.
fn letra_dibujada(c: char) -> char {
    for primera in [0x1F1E6u32, 0x1F130, 0x1F150, 0x1F170] {
        if let Some(n) = u32::from(c).checked_sub(primera).filter(|n| *n < 26) {
            return char::from_u32(u32::from('A') + n).unwrap_or(c);
        }
    }
    c
}

/// Una cifra en medio de letras, y las letras que se dibujan con un palo.
fn plegar(palabra: &str) -> String {
    let con_letras = palabra.chars().any(char::is_alphabetic);
    let uno = |c| match c {
        'i' => 'l',
        '1' if con_letras => 'l',
        '0' if con_letras => 'o',
        '3' if con_letras => 'e',
        '4' if con_letras => 'a',
        '5' if con_letras => 's',
        '7' if con_letras => 't',
        otra => otra,
    };
    palabra.chars().map(uno).collect()
}

/// Lo que se ve, sin las diferencias que no se ven: letras de otro alfabeto, tildes, mayúsculas, espacios y caracteres
/// invisibles.
fn palabras(texto: &str, orden: Orden) -> Vec<String> {
    let recortado: String = (texto.chars().filter(|c| !sobra(*c)))
        .map(letra_dibujada)
        .nfkc()
        .take(CARACTERES)
        .collect();
    let visible: String = match orden {
        Orden::MinusculasAntes => skeleton(&recortado.to_lowercase()).collect(),
        Orden::MinusculasDespues => skeleton(&recortado).collect(),
    };
    let llano: String = (visible.nfd().filter(|c| !is_combining_mark(*c)))
        .flat_map(char::to_lowercase)
        .collect();
    // El esqueleto parte la «m» en «rn», y solo la minúscula. Se vuelve a juntar: si no, contaría como dos letras.
    let llano = llano.replace("rn", "m");
    (llano.split(|c: char| !c.is_alphanumeric()))
        .filter(|p| !p.is_empty())
        .map(plegar)
        .collect()
}

impl Forma {
    fn nueva(texto: &str, orden: Orden) -> Self {
        let palabras = palabras(texto, orden);
        Self {
            entero: palabras.iter().flat_map(|p| p.chars()).collect(),
            propias: Vec::new(),
            palabras,
        }
    }

    /// De 0 a 100. Dos nombres cortos distintos dan 0.
    fn parecido(&self, otra: &Self) -> usize {
        if self.entero == otra.entero {
            return 100;
        }
        let (corto, largo) = (
            self.entero.len().min(otra.entero.len()),
            self.entero.len().max(otra.entero.len()),
        );
        // La diferencia de longitud ya es distancia: así no se calcula para casi ninguna pareja.
        if corto < CORTO || corto * 100 < largo * UMBRAL {
            return 0;
        }
        100 - distancia(&self.entero, &otra.entero) * 100 / largo
    }

    /// ¿Lleva todas las palabras propias de la protegida, y lo demás son palabras comunes o reclamos?
    fn la_nombra(&self, protegida: &Self, lista: &Lista) -> bool {
        if protegida.propias.is_empty() {
            return false;
        }
        let accesoria = |p: &String| es_accesoria(p, lista);
        let suya = |p: &String| protegida.propias.iter().any(|q| cerca(p, q));
        let todas = protegida
            .propias
            .iter()
            .all(|q| self.palabras.iter().any(|p| cerca(p, q)));
        if todas && self.palabras.iter().all(|p| suya(p) || accesoria(p)) {
            return true;
        }
        // Pegadas a otra o partidas en trozos: «EjemplarToken», «E j e m p l a r».
        let entero: String = self.entero.iter().collect();
        let junto = protegida.propias.concat();
        let partes: Vec<_> = entero
            .match_indices(&junto)
            .map(|(i, p)| (i, i + p.len()))
            .collect();
        partes.into_iter().any(|(desde, hasta)| {
            let trozos = [entero.get(..desde), entero.get(hasta..)];
            trozos.iter().all(|t| t.is_some_and(|t| se_parte(t, lista)))
        })
    }
}

fn es_accesoria(palabra: &str, lista: &Lista) -> bool {
    lista.accesorias.contains(palabra) || palabra.chars().all(char::is_numeric)
}

/// ¿Se puede partir entero en palabras accesorias?
fn se_parte(texto: &str, lista: &Lista) -> bool {
    let mut llega = vec![0];
    for (i, c) in texto.char_indices() {
        let fin = i + c.len_utf8();
        let cabe = |desde: &usize| {
            texto
                .get(*desde..fin)
                .is_some_and(|p| es_accesoria(p, lista))
        };
        if llega.iter().any(cabe) {
            llega.push(fin);
        }
    }
    llega.last() == Some(&texto.len())
}

impl Nombre {
    /// `None` si no queda ninguna letra ni número.
    pub fn nuevo(texto: &str) -> Option<Self> {
        let mut formas = ORDENES.map(|orden| Forma::nueva(texto, orden));
        for (forma, lista) in formas.iter_mut().zip(LISTAS.iter()) {
            let propias = forma
                .palabras
                .iter()
                .filter(|p| !lista.comunes.contains(*p));
            forma.propias = propias.cloned().collect();
        }
        (formas.iter().all(|f| !f.entero.is_empty())).then_some(Self(formas))
    }

    /// Con todo o parte del texto escrito al revés, y dado la vuelta con un carácter invisible, se lee otra cosa.
    pub fn leidos(texto: &str) -> Vec<Self> {
        let mut leidos: Vec<_> = Self::nuevo(texto).into_iter().collect();
        if texto.contains(['\u{202E}', '\u{2067}', '\u{202B}']) {
            let al_reves: String = texto.chars().rev().collect();
            leidos.extend(Self::nuevo(&al_reves));
        }
        leidos
    }

    /// Parecido de 0 a 100. Dos nombres cortos distintos dan 0.
    pub fn parecido(&self, otro: &Self) -> usize {
        let formas = self.0.iter().zip(&otro.0);
        formas.map(|(a, b)| a.parecido(b)).max().unwrap_or(0)
    }

    /// ¿Se parece a este nombre protegido? También si lo lleva entero con palabras comunes o reclamos.
    pub fn imita(&self, protegido: &Self) -> bool {
        let parecido = self.parecido(protegido);
        let mut formas = self.0.iter().zip(&protegido.0).zip(LISTAS.iter());
        parecido == 100
            || formas.any(|((a, b), lista)| {
                // Si lo único que se parece son palabras comunes, no es una imitación.
                let comparten = || {
                    b.propias
                        .iter()
                        .any(|p| a.propias.iter().any(|q| cerca(q, p)))
                };
                parecido >= UMBRAL && comparten() || a.la_nombra(b, lista)
            })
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
