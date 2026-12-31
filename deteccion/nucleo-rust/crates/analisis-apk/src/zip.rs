//! Índice de un ZIP, comparado con lo que de verdad hay en el archivo.

use std::collections::BTreeSet;

use aplicacion::LimitesAnalisis;
use dominio::{Anomalia, MotivoParcial, Particularidad};
use sha2::{Digest, Sha256};

use crate::binario::{u16_en, u32_en, u64_en};
use crate::lector::Lector;

const LOCAL: u32 = 0x0403_4b50;
const CENTRAL: u32 = 0x0201_4b50;
const FINAL: &[u8] = b"PK\x05\x06";
const DESCRIPTOR: u32 = 0x0807_4b50;
const LARGO_FINAL: u64 = 22;
const LARGO_LOCAL: u64 = 30;
const LARGO_CENTRAL: usize = 46;
const MAGIA_FIRMA: &[u8] = b"APK Sig Block 42";
const RELLENO_VERITY: u32 = 0x4272_6577;
/// Contenido conocido del bloque de firma: esquemas 2, 3 y 3.1, sello de origen e información de dependencias.
const FIRMAS_CONOCIDAS: [u32; 6] = [
    0x7109_871a,
    0xf053_68c0,
    0x1b93_ad61,
    0x2b09_189e,
    0x6dff_800d,
    0x504b_4453,
];

pub(crate) const SIN_COMPRIMIR: u16 = 0;
pub(crate) const DEFLATE: u16 = 8;

/// Archivo interno, según el índice.
#[derive(Debug, Clone)]
pub(crate) struct Entrada {
    pub(crate) nombre: Vec<u8>,
    pub(crate) metodo: u16,
    pub(crate) comprimido: u64,
    pub(crate) tamano: u64,
    /// Dónde empieza el contenido. `None` si no se encontró.
    pub(crate) datos: Option<u64>,
}

#[derive(Debug, Default)]
pub(crate) struct Zip {
    pub(crate) entradas: Vec<Entrada>,
    pub(crate) anomalias: BTreeSet<Anomalia>,
    pub(crate) particularidades: BTreeSet<Particularidad>,
    pub(crate) motivos: BTreeSet<MotivoParcial>,
    /// Huella del índice: distingue una división de otra sin leerla entera.
    pub(crate) huella: [u8; 32],
}

/// `None` si no es un ZIP que se pueda abrir.
pub(crate) fn abrir(
    lector: &Lector<'_>,
    limites: &LimitesAnalisis,
) -> Result<Option<Zip>, MotivoParcial> {
    let mut zip = Zip::default();
    let cola = lector.tamano.min(LARGO_FINAL + u64::from(u16::MAX));
    let en_cola = lector.tamano - cola;
    let bytes = lector.trozo(en_cola, cola, usize::MAX)?;
    let Some((final_en, comentario)) = buscar_final(&bytes) else {
        return Ok(None);
    };
    let final_en_archivo = en_cola + final_en as u64;
    let campo = |n| bytes.get(final_en..).and_then(|b| u32_en(b, n));
    let (Some(largo), Some(desde), Some(cuantas)) = (
        campo(12).map(u64::from),
        campo(16).map(u64::from),
        bytes.get(final_en..).and_then(|b| u16_en(b, 10)),
    ) else {
        return Ok(None);
    };
    // ZIP64, o un índice que no cabe antes de su final.
    let fin_indice = desde + largo;
    if cuantas == u16::MAX || fin_indice > final_en_archivo {
        return Ok(None);
    }
    if comentario > 0 {
        zip.particularidades.insert(Particularidad::ComentarioFinal);
    }
    let fin = final_en_archivo + LARGO_FINAL + comentario as u64;
    if fin < lector.tamano {
        zip.anomalias.insert(Anomalia::BytesSinDueno);
    }
    let indice = lector.trozo(desde, largo, limites.en_memoria)?;
    zip.huella = Sha256::digest(&indice).into();

    let mut ocupado = Vec::new();
    let mut nombres = BTreeSet::new();
    let mut en = 0;
    for n in 0..cuantas {
        if usize::from(n) >= limites.entradas {
            zip.motivos.insert(MotivoParcial::Entradas);
            break;
        }
        let Some((central, siguiente)) = Central::leer(&indice, en) else {
            zip.motivos.insert(MotivoParcial::Ilegible);
            break;
        };
        en = siguiente;
        if !nombres.insert(central.nombre) {
            zip.anomalias.insert(Anomalia::EntradaDuplicada);
        }
        let entrada = leer_local(lector, &central, desde, &mut zip.anomalias, &mut ocupado)?;
        zip.entradas.push(entrada);
    }
    if zip.motivos.is_empty() {
        if en != indice.len() || !solo_relleno(lector, fin_indice, final_en_archivo)? {
            zip.anomalias.insert(Anomalia::BytesSinDueno);
        }
        revisar_huecos(lector, desde, &mut ocupado, &mut zip)?;
    }
    Ok(Some(zip))
}

/// Posición del registro final y largo de su comentario. Android toma el último y exige que llegue al final del
/// archivo. Si ninguno lo cumple, vale el último.
fn buscar_final(cola: &[u8]) -> Option<(usize, usize)> {
    let candidatos = || {
        cola.windows(FINAL.len())
            .enumerate()
            .rev()
            .filter(|(_, v)| *v == FINAL)
            .filter_map(|(i, _)| {
                let comentario = usize::from(u16_en(cola, i + 20)?);
                (i + 22 + comentario <= cola.len()).then_some((i, comentario))
            })
    };
    candidatos()
        .find(|(i, comentario)| i + 22 + comentario == cola.len())
        .or_else(|| candidatos().next())
}

struct Central<'a> {
    nombre: &'a [u8],
    indicadores: u16,
    metodo: u16,
    /// CRC, comprimido y descomprimido.
    medidas: [u32; 3],
    local: u64,
}

impl<'a> Central<'a> {
    fn leer(indice: &'a [u8], en: usize) -> Option<(Self, usize)> {
        let b = indice.get(en..)?;
        if u32_en(b, 0)? != CENTRAL {
            return None;
        }
        let nombre = usize::from(u16_en(b, 28)?);
        let extra = usize::from(u16_en(b, 30)?) + usize::from(u16_en(b, 32)?);
        let central = Self {
            nombre: b.get(LARGO_CENTRAL..LARGO_CENTRAL + nombre)?,
            indicadores: u16_en(b, 8)?,
            metodo: u16_en(b, 10)?,
            medidas: [u32_en(b, 16)?, u32_en(b, 20)?, u32_en(b, 24)?],
            local: u64::from(u32_en(b, 42)?),
        };
        let siguiente = en + LARGO_CENTRAL + nombre + extra;
        (siguiente <= indice.len()).then_some((central, siguiente))
    }
}

/// Compara una entrada del índice con su cabecera local y anota los bytes que ocupa.
fn leer_local(
    lector: &Lector<'_>,
    central: &Central<'_>,
    inicio_indice: u64,
    anomalias: &mut BTreeSet<Anomalia>,
    ocupado: &mut Vec<(u64, u64)>,
) -> Result<Entrada, MotivoParcial> {
    let [_, comprimido, tamano] = central.medidas.map(u64::from);
    let mut entrada = Entrada {
        nombre: central.nombre.to_vec(),
        metodo: central.metodo,
        comprimido,
        tamano,
        datos: None,
    };
    if !matches!(central.metodo, SIN_COMPRIMIR | DEFLATE) {
        anomalias.insert(Anomalia::MetodoDesconocido);
    }
    let cabecera = match lector.trozo(central.local, LARGO_LOCAL, usize::MAX) {
        Ok(c) if u32_en(&c, 0) == Some(LOCAL) => c,
        Ok(_) | Err(MotivoParcial::Ilegible) => {
            anomalias.insert(Anomalia::CabecerasDistintas);
            return Ok(entrada);
        }
        Err(motivo) => return Err(motivo),
    };
    let corto = |n| u16_en(&cabecera, n).unwrap_or_default();
    let nombre = lector
        .trozo(
            central.local + LARGO_LOCAL,
            u64::from(corto(26)),
            usize::MAX,
        )
        .or_else(|m| {
            if m == MotivoParcial::Ilegible {
                Ok(Vec::new())
            } else {
                Err(m)
            }
        })?;
    let indicadores = corto(6);
    if (indicadores | central.indicadores) & 1 != 0 {
        anomalias.insert(Anomalia::CifradoFalso);
    }
    let medidas = [14, 18, 22].map(|n| u32_en(&cabecera, n).unwrap_or_default());
    let con_descriptor = indicadores & 8 != 0;
    if nombre != central.nombre
        || corto(8) != central.metodo
        || (!con_descriptor && medidas != central.medidas)
    {
        anomalias.insert(Anomalia::CabecerasDistintas);
    }
    let datos = central.local + LARGO_LOCAL + u64::from(corto(26)) + u64::from(corto(28));
    let mut fin = datos + comprimido;
    if fin > inicio_indice {
        anomalias.insert(Anomalia::TamanoFalso);
        return Ok(entrada);
    }
    if con_descriptor {
        fin += largo_descriptor(lector, fin, central.medidas)?;
    }
    ocupado.push((central.local, fin));
    entrada.datos = Some(datos);
    Ok(entrada)
}

/// El descriptor puede llevar o no su marca. Si no coincide con el índice, no se da por explicado.
fn largo_descriptor(lector: &Lector<'_>, en: u64, medidas: [u32; 3]) -> Result<u64, MotivoParcial> {
    let disponible = lector.tamano.saturating_sub(en).min(16);
    let bytes = lector.trozo(en, disponible, usize::MAX)?;
    let coincide = |desde: usize| {
        medidas
            .iter()
            .zip(0..)
            .all(|(&m, i)| u32_en(&bytes, desde + 4 * i) == Some(m))
    };
    Ok(match u32_en(&bytes, 0) {
        Some(DESCRIPTOR) if coincide(4) => 16,
        _ if coincide(0) => 12,
        _ => 0,
    })
}

fn revisar_huecos(
    lector: &Lector<'_>,
    inicio_indice: u64,
    ocupado: &mut Vec<(u64, u64)>,
    zip: &mut Zip,
) -> Result<(), MotivoParcial> {
    if let Some(inicio) = bloque_de_firma(lector, inicio_indice, zip)? {
        ocupado.push((inicio, inicio_indice));
    }
    ocupado.sort_unstable();
    ocupado.push((inicio_indice, inicio_indice));
    let mut libre_desde = 0;
    for &(inicio, fin) in ocupado.iter() {
        if inicio < libre_desde {
            zip.anomalias.insert(Anomalia::EntradasSolapadas);
        } else if !solo_relleno(lector, libre_desde, inicio)? {
            zip.anomalias.insert(Anomalia::BytesSinDueno);
        }
        libre_desde = libre_desde.max(fin);
    }
    Ok(())
}

/// Ceros, o cabeceras locales sin nombre ni contenido y con el extra a cero, que es como rellena zipflinger.
fn solo_relleno(lector: &Lector<'_>, desde: u64, hasta: u64) -> Result<bool, MotivoParcial> {
    let mut en = desde;
    while en < hasta {
        en = saltar_ceros(lector, en, hasta)?;
        if en == hasta {
            return Ok(true);
        }
        if hasta - en < LARGO_LOCAL {
            return Ok(false);
        }
        let cabecera = lector.trozo(en, LARGO_LOCAL, usize::MAX)?;
        let sin_contenido = [14, 18, 22]
            .iter()
            .all(|&n| u32_en(&cabecera, n) == Some(0))
            && u16_en(&cabecera, 26) == Some(0);
        let fin = en + LARGO_LOCAL + u64::from(u16_en(&cabecera, 28).unwrap_or_default());
        if u32_en(&cabecera, 0) != Some(LOCAL) || !sin_contenido || fin > hasta {
            return Ok(false);
        }
        if !todo_ceros(lector, en + LARGO_LOCAL, fin)? {
            return Ok(false);
        }
        en = fin;
    }
    Ok(true)
}

/// Primera posición con un byte distinto de cero. Empieza con trozos pequeños y los dobla: muchos rellenos cortos
/// seguidos no obligan a leer un bloque entero por cada uno.
fn saltar_ceros(lector: &Lector<'_>, desde: u64, hasta: u64) -> Result<u64, MotivoParcial> {
    let (mut en, mut largo) = (desde, 64);
    while en < hasta {
        let bytes = lector.trozo(en, largo.min(hasta - en), usize::MAX)?;
        let ceros = bytes.iter().take_while(|b| **b == 0).count();
        en += ceros as u64;
        if ceros < bytes.len() {
            break;
        }
        largo = (largo * 2).min(lector.bloque as u64);
    }
    Ok(en)
}

fn todo_ceros(lector: &Lector<'_>, desde: u64, hasta: u64) -> Result<bool, MotivoParcial> {
    lector.recorrer(desde, hasta, &mut |b| Ok(b.iter().all(|x| *x == 0)))
}

/// Comienzo del bloque de firma, si lo hay. Anota lo que lleve y no se conozca.
fn bloque_de_firma(
    lector: &Lector<'_>,
    inicio_indice: u64,
    zip: &mut Zip,
) -> Result<Option<u64>, MotivoParcial> {
    let Some(cola) = inicio_indice.checked_sub(24) else {
        return Ok(None);
    };
    let bytes = lector.trozo(cola, 24, usize::MAX)?;
    if bytes.get(8..) != Some(MAGIA_FIRMA) {
        return Ok(None);
    }
    let inicio = u64_en(&bytes, 0)
        .filter(|largo| *largo >= 24)
        .and_then(|largo| inicio_indice.checked_sub(largo.checked_add(8)?));
    let Some(inicio) = inicio else {
        return Ok(None);
    };
    let mut en = inicio + 8;
    while en < cola {
        let par = match cola - en {
            0..12 => None,
            _ => {
                let b = lector.trozo(en, 12, usize::MAX)?;
                u64_en(&b, 0)
                    .filter(|largo| *largo >= 4 && *largo <= cola - en - 8)
                    .zip(u32_en(&b, 8))
            }
        };
        let conocido = match par {
            Some((largo, RELLENO_VERITY)) => todo_ceros(lector, en + 12, en + 8 + largo)?,
            Some((_, id)) => FIRMAS_CONOCIDAS.contains(&id),
            None => false,
        };
        if !conocido {
            zip.particularidades
                .insert(Particularidad::BloqueDeFirmaDesconocido);
        }
        let Some((largo, _)) = par else { break };
        en += 8 + largo;
    }
    Ok(Some(inicio))
}
