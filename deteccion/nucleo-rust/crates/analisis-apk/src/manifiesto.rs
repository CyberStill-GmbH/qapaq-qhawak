//! Manifiesto binario. Cada atributo se identifica por su recurso, no por su nombre, que se puede vaciar.

use std::collections::BTreeSet;

use crate::binario::{fila, u16_en, u32_en};

const NOMBRE: u32 = 0x0101_0003;
const PERMISO: u32 = 0x0101_0006;
const VERSION: u32 = 0x0101_021b;
const VERSION_ALTA: u32 = 0x0101_0576;
const TEXTO: u8 = 3;
const DECIMAL: u8 = 0x10;
const HEXADECIMAL: u8 = 0x11;

/// Permisos que solo el sistema puede usar para conectarse a un componente, y que dan un acceso sensible.
const VIGILADOS: [&str; 5] = [
    "android.permission.BIND_ACCESSIBILITY_SERVICE",
    "android.permission.BIND_NOTIFICATION_LISTENER_SERVICE",
    "android.permission.BIND_DEVICE_ADMIN",
    "android.permission.BIND_VPN_SERVICE",
    "android.permission.BIND_NFC_SERVICE",
];

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Manifiesto {
    pub(crate) paquete: Option<String>,
    pub(crate) version: Option<u64>,
    pub(crate) permisos: BTreeSet<String>,
    pub(crate) componentes: BTreeSet<(String, String)>,
    pub(crate) malformado: bool,
}

pub(crate) fn leer(bytes: &[u8]) -> Manifiesto {
    let mut m = Manifiesto::default();
    let mut textos = None;
    let mut recursos: &[u8] = &[];
    let cabecera = u16_en(bytes, 2).map_or(0, usize::from);
    if u16_en(bytes, 0) != Some(3)
        || cabecera < 8
        || u32_en(bytes, 4).is_none_or(|t| t as usize != bytes.len())
    {
        m.malformado = true;
    }
    let mut en = cabecera.max(8);
    while en < bytes.len() {
        let (Some(tipo), Some(largo_cabecera), Some(largo)) = (
            u16_en(bytes, en),
            u16_en(bytes, en + 2).map(usize::from),
            u32_en(bytes, en + 4).map(|l| l as usize),
        ) else {
            m.malformado = true;
            break;
        };
        let bloque = en.checked_add(largo).and_then(|fin| bytes.get(en..fin));
        let Some(bloque) = bloque.filter(|_| largo_cabecera >= 8 && largo >= largo_cabecera) else {
            m.malformado = true;
            break;
        };
        match tipo {
            0x0001 if textos.is_none() => textos = Textos::leer(bloque),
            0x0180 => recursos = bloque.get(largo_cabecera..).unwrap_or_default(),
            0x0102 => {
                let nodo = bloque.get(largo_cabecera..);
                let leido = textos
                    .as_ref()
                    .zip(nodo)
                    .and_then(|(t, nodo)| elemento(&mut m, nodo, t, recursos));
                m.malformado |= leido.is_none();
            }
            0x0100 | 0x0101 | 0x0103 | 0x0104 => {}
            _ => m.malformado = true,
        }
        en += largo;
    }
    m.malformado |= textos.is_none();
    completar_clases(&mut m);
    m
}

fn elemento(m: &mut Manifiesto, nodo: &[u8], textos: &Textos<'_>, recursos: &[u8]) -> Option<()> {
    let etiqueta = textos.texto(u32_en(nodo, 4)?)?;
    let primero = u32::from(u16_en(nodo, 8)?);
    let ancho = usize::from(u16_en(nodo, 10)?);
    let cuantos = u32::from(u16_en(nodo, 12)?);
    if ancho < 20 {
        return (cuantos == 0).then_some(());
    }
    let (mut nombre, mut permiso, mut alta) = (None, None, None);
    let es_raiz = etiqueta == "manifest";
    for i in 0..cuantos {
        let atributo = fila(nodo, primero, i, ancho)?;
        let en_tabla = u32_en(atributo, 4)?;
        let tipo = *atributo.get(15)?;
        let dato = u32_en(atributo, 16)?;
        let recurso = fila(recursos, 0, en_tabla, 4).and_then(|r| u32_en(r, 0));
        let texto = || match tipo {
            TEXTO => textos.texto(dato).map(Some),
            _ => Some(None),
        };
        let numero = matches!(tipo, DECIMAL | HEXADECIMAL).then_some(dato);
        match recurso {
            Some(NOMBRE) => nombre = texto()?,
            Some(PERMISO) => permiso = texto()?,
            Some(VERSION) if es_raiz => m.version = numero.map(u64::from),
            Some(VERSION_ALTA) if es_raiz => alta = numero,
            _ if es_raiz && textos.texto(en_tabla)? == "package" => m.paquete = texto()?,
            _ => {}
        }
    }
    if let Some(alta) = alta {
        m.version = m.version.map(|v| v | u64::from(alta) << 32);
    }
    match etiqueta.as_str() {
        "uses-permission" | "uses-permission-sdk-23" | "uses-permission-sdk-m" => {
            m.permisos.extend(nombre);
        }
        "service" | "receiver" | "activity" => {
            if let (Some(clase), Some(permiso)) = (nombre, permiso)
                && VIGILADOS.contains(&permiso.as_str())
            {
                m.componentes.insert((clase, permiso));
            }
        }
        _ => {}
    }
    Some(())
}

/// Android admite `.Clase` y `Clase` como abreviatura del paquete.
fn completar_clases(m: &mut Manifiesto) {
    let Some(paquete) = &m.paquete else { return };
    m.componentes = std::mem::take(&mut m.componentes)
        .into_iter()
        .map(|(clase, permiso)| {
            let completa = match clase.find('.') {
                Some(0) => format!("{paquete}{clase}"),
                None => format!("{paquete}.{clase}"),
                Some(_) => clase,
            };
            (completa, permiso)
        })
        .collect();
}

struct Textos<'a> {
    posiciones: &'a [u8],
    datos: &'a [u8],
    utf8: bool,
}

impl<'a> Textos<'a> {
    fn leer(bloque: &'a [u8]) -> Option<Self> {
        let cabecera = usize::from(u16_en(bloque, 2)?);
        let cuantos = u32_en(bloque, 8)? as usize;
        Some(Self {
            posiciones: bloque.get(cabecera..cabecera.checked_add(cuantos.checked_mul(4)?)?)?,
            datos: bloque.get(u32_en(bloque, 20)? as usize..)?,
            utf8: u32_en(bloque, 16)? & 0x100 != 0,
        })
    }

    /// Texto por su índice. Los caracteres no válidos se sustituyen.
    fn texto(&self, indice: u32) -> Option<String> {
        let en = u32_en(fila(self.posiciones, 0, indice, 4)?, 0)? as usize;
        let bytes = self.datos.get(en..)?;
        if self.utf8 {
            let (_, a) = largo(bytes, |b, n| b.get(n).map(|x| u16::from(*x)), 7)?;
            let resto = bytes.get(a..)?;
            let (largo, b) = largo(resto, |b, n| b.get(n).map(|x| u16::from(*x)), 7)?;
            let texto = resto.get(b..b.checked_add(largo)?)?;
            Some(String::from_utf8_lossy(texto).into_owned())
        } else {
            let (largo, a) = largo(bytes, |b, n| u16_en(b, 2 * n), 15)?;
            let texto = bytes.get(2 * a..)?.get(..largo.checked_mul(2)?)?;
            let (pares, _) = texto.as_chunks::<2>();
            let unidades: Vec<u16> = pares.iter().map(|p| u16::from_le_bytes(*p)).collect();
            Some(String::from_utf16_lossy(&unidades))
        }
    }
}

/// Largo de uno o dos elementos, según el bit alto. Devuelve también cuántos ocupó.
fn largo(
    bytes: &[u8],
    leer: impl Fn(&[u8], usize) -> Option<u16>,
    bits: u32,
) -> Option<(usize, usize)> {
    let primero = usize::from(leer(bytes, 0)?);
    let alto = 1 << bits;
    if primero & alto == 0 {
        return Some((primero, 1));
    }
    let segundo = usize::from(leer(bytes, 1)?);
    Some(((primero & (alto - 1)) << (bits + 1) | segundo, 2))
}
