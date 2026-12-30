//! APK sintéticos e inofensivos, construidos byte a byte. Ninguno se puede instalar ni hace nada.
#![allow(dead_code, unreachable_pub)]

use std::cell::Cell;

use aplicacion::{Continuar, Control, ErrorLectura, FuenteApk, LimitesAnalisis};

/// Límites de laboratorio. No son los de publicación, que están por medir.
pub const LIMITES: LimitesAnalisis = LimitesAnalisis {
    piezas: 8,
    entradas: 200,
    bloque: 4096,
    descomprimido: 8 << 20,
    por_entrada: 4 << 20,
    en_memoria: 1 << 20,
    filas_dex: 100_000,
    incrustados: 16,
    entropia_desde: 4096,
    entropia_minima: 7900,
};

pub struct Siempre;
impl Control for Siempre {
    fn continuar(&self) -> Continuar {
        Continuar::Si
    }
}

/// Archivo en memoria que anota la lectura más grande y cuántas hubo.
pub struct Memoria {
    pub bytes: Vec<u8>,
    pub mayor: Cell<usize>,
    pub lecturas: Cell<usize>,
    pub leidos: Cell<usize>,
}
pub fn memoria(bytes: Vec<u8>) -> Memoria {
    Memoria {
        bytes,
        mayor: Cell::new(0),
        lecturas: Cell::new(0),
        leidos: Cell::new(0),
    }
}
impl FuenteApk for Memoria {
    fn tamano(&self) -> Result<u64, ErrorLectura> {
        Ok(self.bytes.len() as u64)
    }
    fn leer(&self, desde: u64, destino: &mut [u8]) -> Result<usize, ErrorLectura> {
        self.mayor.set(self.mayor.get().max(destino.len()));
        self.lecturas.set(self.lecturas.get() + 1);
        let resto = self.bytes.get(desde as usize..).unwrap_or(&[]);
        let n = resto.len().min(destino.len());
        self.leidos.set(self.leidos.get() + n);
        destino[..n].copy_from_slice(&resto[..n]);
        Ok(n)
    }
}

pub struct Rota;
impl FuenteApk for Rota {
    fn tamano(&self) -> Result<u64, ErrorLectura> {
        Err(ErrorLectura)
    }
    fn leer(&self, _: u64, _: &mut [u8]) -> Result<usize, ErrorLectura> {
        Err(ErrorLectura)
    }
}

/// Entrada de un ZIP. Lo que sea `Some` en la cabecera local miente.
#[derive(Debug, Clone, Default)]
pub struct Entrada {
    pub nombre: String,
    pub datos: Vec<u8>,
    pub metodo: u16,
    pub indicadores: u16,
    pub tamano: Option<u32>,
    pub nombre_local: Option<String>,
    pub metodo_local: Option<u16>,
    pub descriptor: bool,
    pub antes: Vec<u8>,
    pub misma_que_la_anterior: bool,
}
pub fn entrada(nombre: &str, datos: impl Into<Vec<u8>>) -> Entrada {
    Entrada {
        nombre: nombre.into(),
        datos: datos.into(),
        ..Entrada::default()
    }
}
impl Entrada {
    pub fn comprimida(mut self) -> Self {
        self.metodo = 8;
        self
    }
}

#[derive(Default)]
pub struct Zip {
    pub entradas: Vec<Entrada>,
    pub firma: Vec<(u32, Vec<u8>)>,
    pub comentario: Vec<u8>,
}

pub fn zip(entradas: Vec<Entrada>) -> Vec<u8> {
    Zip {
        entradas,
        ..Zip::default()
    }
    .bytes()
}

fn u16s(v: &mut Vec<u8>, valores: &[u16]) {
    valores.iter().for_each(|x| v.extend(x.to_le_bytes()));
}
fn u32s(v: &mut Vec<u8>, valores: &[u32]) {
    valores.iter().for_each(|x| v.extend(x.to_le_bytes()));
}

impl Zip {
    pub fn bytes(&self) -> Vec<u8> {
        let (mut salida, mut indice, mut inicio) = (Vec::new(), Vec::new(), 0);
        for e in &self.entradas {
            let datos = if e.metodo == 8 {
                miniz_oxide::deflate::compress_to_vec(&e.datos, 6)
            } else {
                e.datos.clone()
            };
            let tamano = e.tamano.unwrap_or(e.datos.len() as u32);
            let (crc, comprimido) = (0x1234_5678, datos.len() as u32);
            let indicadores = e.indicadores | if e.descriptor { 8 } else { 0 };
            if !e.misma_que_la_anterior {
                salida.extend(&e.antes);
                inicio = salida.len() as u32;
                let nombre = e.nombre_local.as_ref().unwrap_or(&e.nombre);
                u32s(&mut salida, &[0x0403_4b50]);
                u16s(
                    &mut salida,
                    &[0, indicadores, e.metodo_local.unwrap_or(e.metodo), 0, 0],
                );
                if e.descriptor {
                    u32s(&mut salida, &[0, 0, 0]);
                } else {
                    u32s(&mut salida, &[crc, comprimido, tamano]);
                }
                u16s(&mut salida, &[nombre.len() as u16, 0]);
                salida.extend(nombre.as_bytes());
                salida.extend(&datos);
                if e.descriptor {
                    u32s(&mut salida, &[0x0807_4b50, crc, comprimido, tamano]);
                }
            }
            u32s(&mut indice, &[0x0201_4b50]);
            u16s(&mut indice, &[0, 0, indicadores, e.metodo, 0, 0]);
            u32s(&mut indice, &[crc, comprimido, tamano]);
            u16s(&mut indice, &[e.nombre.len() as u16, 0, 0, 0, 0]);
            u32s(&mut indice, &[0, inicio]);
            indice.extend(e.nombre.as_bytes());
        }
        if !self.firma.is_empty() {
            let mut pares = Vec::new();
            for (id, valor) in &self.firma {
                pares.extend((valor.len() as u64 + 4).to_le_bytes());
                pares.extend(id.to_le_bytes());
                pares.extend(valor);
            }
            let tamano = (pares.len() as u64 + 24).to_le_bytes();
            salida.extend(tamano);
            salida.extend(pares);
            salida.extend(tamano);
            salida.extend(b"APK Sig Block 42");
        }
        let desde = salida.len() as u32;
        salida.extend(&indice);
        let cuantas = self.entradas.len() as u16;
        u32s(&mut salida, &[0x0605_4b50]);
        u16s(&mut salida, &[0, 0, cuantas, cuantas]);
        u32s(&mut salida, &[indice.len() as u32, desde]);
        u16s(&mut salida, &[self.comentario.len() as u16]);
        salida.extend(&self.comentario);
        salida
    }
}

/// Manifiesto binario.
#[derive(Clone)]
pub struct Manifiesto {
    pub paquete: String,
    pub version: u32,
    pub permisos: Vec<String>,
    /// Etiqueta, clase y permiso.
    pub componentes: Vec<(String, String, String)>,
}
pub fn manifiesto(paquete: &str) -> Manifiesto {
    Manifiesto {
        paquete: paquete.into(),
        version: 7,
        permisos: Vec::new(),
        componentes: Vec::new(),
    }
}
impl Manifiesto {
    pub fn bytes(&self) -> Vec<u8> {
        // Los tres primeros textos corresponden a los atributos con recurso. Sus nombres van vacíos a propósito: Android
        // los reconoce por el recurso.
        let mut textos: Vec<String> = vec![String::new(); 3];
        let mut id = |t: &str| {
            textos.push(t.into());
            textos.len() as u32 - 1
        };
        let nada = u32::MAX;
        let mut nodos = Vec::new();
        let mut elemento = |etiqueta: u32, atributos: &[(u32, u8, u32)]| {
            let largo = 36 + 20 * atributos.len() as u32;
            u16s(&mut nodos, &[0x0102, 16]);
            u32s(&mut nodos, &[largo, 1, nada, nada, etiqueta]);
            u16s(&mut nodos, &[20, 20, atributos.len() as u16, 0, 0, 0]);
            for &(nombre, tipo, dato) in atributos {
                u32s(
                    &mut nodos,
                    &[nada, nombre, if tipo == 3 { dato } else { nada }],
                );
                nodos.extend([8, 0, 0, tipo]);
                u32s(&mut nodos, &[dato]);
            }
            u16s(&mut nodos, &[0x0103, 16]);
            u32s(&mut nodos, &[24, 1, nada, nada, etiqueta]);
        };
        let (etiqueta, atributo, paquete) = (id("manifest"), id("package"), id(&self.paquete));
        elemento(etiqueta, &[(2, 0x10, self.version), (atributo, 3, paquete)]);
        for p in &self.permisos {
            let (etiqueta, permiso) = (id("uses-permission"), id(p));
            elemento(etiqueta, &[(0, 3, permiso)]);
        }
        for (e, clase, permiso) in &self.componentes {
            let (etiqueta, clase, permiso) = (id(e), id(clase), id(permiso));
            elemento(etiqueta, &[(0, 3, clase), (1, 3, permiso)]);
        }
        let (mut posiciones, mut datos) = (Vec::new(), Vec::new());
        for t in &textos {
            posiciones.push(datos.len() as u32);
            datos.extend([t.len() as u8, t.len() as u8]);
            datos.extend(t.as_bytes());
            datos.push(0);
        }
        datos.resize(datos.len().next_multiple_of(4), 0);
        let cabecera = 28 + 4 * posiciones.len() as u32;
        let mut cuerpo = Vec::new();
        u16s(&mut cuerpo, &[1, 28]);
        u32s(
            &mut cuerpo,
            &[
                cabecera + datos.len() as u32,
                textos.len() as u32,
                0,
                0x100,
                cabecera,
                0,
            ],
        );
        u32s(&mut cuerpo, &posiciones);
        cuerpo.extend(datos);
        u16s(&mut cuerpo, &[0x0180, 8]);
        u32s(&mut cuerpo, &[20, 0x0101_0003, 0x0101_0006, 0x0101_021b]);
        cuerpo.extend(nodos);
        let mut salida = Vec::new();
        u16s(&mut salida, &[3, 8]);
        u32s(&mut salida, &[cuerpo.len() as u32 + 8]);
        salida.extend(cuerpo);
        salida
    }
}

/// Código que solo menciona métodos y textos. No contiene instrucciones.
pub fn dex(metodos: &[(&str, &str, &str)], textos: &[&str]) -> Vec<u8> {
    dex_con_version(b"035", 0x70, 0, metodos, textos)
}

/// Dos archivos lógicos en un contenedor 041.
pub fn dex_041(a: &[(&str, &str, &str)], b: &[(&str, &str, &str)]) -> Vec<u8> {
    let mut primero = dex_con_version(b"041", 0x78, 0, a, &[]);
    let segundo = dex_con_version(b"041", 0x78, primero.len(), b, &[]);
    primero.extend(segundo);
    primero
}

fn dex_con_version(
    version: &[u8; 3],
    cabecera: usize,
    desplazamiento: usize,
    metodos: &[(&str, &str, &str)],
    textos: &[&str],
) -> Vec<u8> {
    let mut cadenas: Vec<&str> = textos.to_vec();
    let mut tipos: Vec<&str> = Vec::new();
    for (clase, nombre, firma) in metodos {
        cadenas.extend([*clase, *nombre, *firma]);
        tipos.push(clase);
    }
    cadenas.sort_unstable();
    cadenas.dedup();
    tipos.sort_unstable();
    tipos.dedup();
    let cadena = |t: &str| cadenas.binary_search(&t).unwrap() as u32;
    let en_textos = cabecera + desplazamiento;
    let en_tipos = en_textos + 4 * cadenas.len();
    let en_firmas = en_tipos + 4 * tipos.len();
    let en_metodos = en_firmas + 12 * metodos.len();
    let en_datos = en_metodos + 8 * metodos.len();
    let mut tablas = Vec::new();
    let mut datos = Vec::new();
    for c in &cadenas {
        u32s(&mut tablas, &[(en_datos + datos.len()) as u32]);
        datos.push(c.len() as u8);
        datos.extend(c.as_bytes());
        datos.push(0);
    }
    tipos.iter().for_each(|t| u32s(&mut tablas, &[cadena(t)]));
    for (_, _, firma) in metodos {
        u32s(&mut tablas, &[cadena(firma), 0, 0]);
    }
    for (i, (clase, nombre, _)) in metodos.iter().enumerate() {
        u16s(
            &mut tablas,
            &[tipos.binary_search(clase).unwrap() as u16, i as u16],
        );
        u32s(&mut tablas, &[cadena(nombre)]);
    }
    let largo = cabecera + tablas.len() + datos.len();
    let mut salida = b"dex\n".to_vec();
    salida.extend(version);
    salida.push(0);
    salida.extend([0; 24]);
    u32s(
        &mut salida,
        &[largo as u32, cabecera as u32, 0x1234_5678, 0, 0, 0],
    );
    for (cuantos, donde) in [
        (cadenas.len(), en_textos),
        (tipos.len(), en_tipos),
        (metodos.len(), en_firmas),
        (0, 0),
        (metodos.len(), en_metodos),
        (0, 0),
        (0, 0),
    ] {
        u32s(&mut salida, &[cuantos as u32, donde as u32]);
    }
    salida.resize(cabecera, 0);
    salida.extend(tablas);
    salida.extend(datos);
    salida
}

/// Bytes sin patrón, siempre los mismos.
pub fn al_azar(cuantos: usize) -> Vec<u8> {
    let mut x = 0x2545_f491_4f6c_dd1d_u64;
    (0..cuantos)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x >> 32) as u8
        })
        .collect()
}
