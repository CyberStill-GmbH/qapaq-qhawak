//! Une los lectores: primero los manifiestos, después el código y al final el resto. Si algo se agota, ya está leído
//! lo más útil.

use std::collections::BTreeSet;

use aplicacion::{AnalizadorApk, Control, ErrorAnalisis, LimitesAnalisis, SolicitudAnalisis};
use dominio::{
    AnalisisApk, Anomalia, Aparicion, CausaOpaca, DiferenciaManifiesto, HuellaSha256, Incrustado,
    InformadoPorAndroid, MotivoParcial, Paquete, Pieza, Referencia, TipoIncrustado,
};
use sha2::{Digest, Sha256};

use crate::binario::EnMemoria;
use crate::contenido::{self, Formato};
use crate::dex::Buscador;
use crate::inflado::{Fin, Presupuesto};
use crate::lector::Lector;
use crate::manifiesto::{self, Manifiesto};
use crate::zip::{self, DEFLATE, Entrada, SIN_COMPRIMIR, Zip};

const MANIFIESTO: &[u8] = b"AndroidManifest.xml";
/// Bytes de una ruta interna que se conservan en la evidencia.
const RUTA_MAXIMA: usize = 256;

/// Lector propio de APK.
#[derive(Debug, Clone, Copy, Default)]
pub struct Analizador;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Clase {
    Manifiesto,
    Codigo,
    Resto,
}

impl Clase {
    fn de(nombre: &[u8]) -> Self {
        if nombre == MANIFIESTO {
            Self::Manifiesto
        } else if es_codigo(nombre) {
            Self::Codigo
        } else {
            Self::Resto
        }
    }
}

/// `classes.dex`, `classes2.dex`, `classes3.dex`…, en la raíz. Android no carga ningún otro por su cuenta.
fn es_codigo(nombre: &[u8]) -> bool {
    let numero = nombre
        .strip_prefix(b"classes")
        .and_then(|n| n.strip_suffix(b".dex"));
    match numero {
        Some([]) => true,
        Some([b'1']) | Some([b'0', ..]) | None => false,
        Some(n) => n.iter().all(u8::is_ascii_digit),
    }
}

struct Abierta<'a> {
    pieza: Pieza,
    lector: Lector<'a>,
    zip: Zip,
}

impl AnalizadorApk for Analizador {
    fn version(&self) -> u32 {
        1
    }

    fn analizar(
        &self,
        solicitud: &SolicitudAnalisis<'_>,
        limites: &LimitesAnalisis,
        control: &dyn Control,
    ) -> Result<AnalisisApk, ErrorAnalisis> {
        let mut analisis = AnalisisApk::default();
        let Some(piezas) = abrir_piezas(solicitud, limites, control, &mut analisis)? else {
            return Ok(analisis);
        };
        for p in &piezas {
            analisis.anomalias.extend(&p.zip.anomalias);
            analisis.particularidades.extend(&p.zip.particularidades);
            for &motivo in &p.zip.motivos {
                anotar_parcial(&mut analisis, motivo, p.pieza);
            }
        }
        let mut pasada = Pasada {
            limites,
            control,
            presupuesto: Presupuesto {
                resto: limites.descomprimido,
                por_entrada: limites.por_entrada,
            },
            buscador: Buscador::nuevo(),
            manifiestos: Vec::new(),
        };
        let mut trabajo: Vec<(Clase, u64, Pieza, &Abierta<'_>, &Entrada)> = piezas
            .iter()
            .flat_map(|p| {
                p.zip
                    .entradas
                    .iter()
                    .map(move |e| (Clase::de(&e.nombre), e.tamano, p.pieza, p, e))
            })
            .collect();
        // Orden estable: si dos entradas empatan, manda el nombre y después el del índice.
        trabajo.sort_by(|a, b| (a.0, a.1, a.2, &a.4.nombre).cmp(&(b.0, b.1, b.2, &b.4.nombre)));
        let mut pendiente = trabajo.iter();
        while let Some((clase, _, pieza, abierta, entrada)) = pendiente.next() {
            let Err(motivo) = pasada.leer(*clase, *pieza, &abierta.lector, entrada, &mut analisis)
            else {
                continue;
            };
            anotar_parcial(&mut analisis, motivo, *pieza);
            let detener = matches!(motivo, MotivoParcial::Cancelado | MotivoParcial::Tiempo)
                || (motivo == MotivoParcial::Descomprimido && pasada.presupuesto.agotado());
            if detener {
                for (_, _, pieza, _, _) in pendiente.by_ref() {
                    analisis.cobertura.piezas.insert(*pieza);
                }
            }
        }
        for p in &piezas {
            // Si ya consta por qué no se leyó, no se añade otro motivo.
            let consta = analisis.cobertura.piezas.contains(&p.pieza);
            if !consta
                && !pasada
                    .manifiestos
                    .iter()
                    .any(|(pieza, _)| *pieza == p.pieza)
            {
                anotar_parcial(&mut analisis, MotivoParcial::Ilegible, p.pieza);
            }
        }
        analisis.vistas = std::mem::take(&mut pasada.buscador.vistas);
        analisis.diferencias = comparar(&pasada.manifiestos, piezas.len(), solicitud.informado);
        for (referencia, causa) in [
            (Referencia::CargaDinamica, CausaOpaca::CargaDinamica),
            (Referencia::Reflexion, CausaOpaca::Reflexion),
        ] {
            if analisis.vistas.contains_key(&referencia) {
                analisis.opaco.insert(causa);
            }
        }
        Ok(analisis)
    }
}

fn anotar_parcial(analisis: &mut AnalisisApk, motivo: MotivoParcial, pieza: Pieza) {
    analisis.cobertura.motivos.insert(motivo);
    analisis.cobertura.piezas.insert(pieza);
}

/// Abre el base y las divisiones. `None` si se canceló o se acabó el tiempo antes de poder leer nada.
fn abrir_piezas<'a>(
    solicitud: &SolicitudAnalisis<'a>,
    limites: &LimitesAnalisis,
    control: &'a dyn Control,
    analisis: &mut AnalisisApk,
) -> Result<Option<Vec<Abierta<'a>>>, ErrorAnalisis> {
    let corte = |m: MotivoParcial| matches!(m, MotivoParcial::Cancelado | MotivoParcial::Tiempo);
    let base = Lector::nuevo(solicitud.base, control, limites.bloque)
        .map_err(|_| ErrorAnalisis::SinAcceso)?;
    let zip = match zip::abrir(&base, limites) {
        Ok(Some(zip)) => zip,
        Ok(None) => return Err(ErrorAnalisis::NoEsZip),
        Err(MotivoParcial::Ilegible) => return Err(ErrorAnalisis::SinAcceso),
        Err(motivo) => {
            anotar_parcial(analisis, motivo, Pieza::Base);
            return Ok(None);
        }
    };
    let mut piezas = vec![Abierta {
        pieza: Pieza::Base,
        lector: base,
        zip,
    }];
    let demasiadas = solicitud.divisiones.len() >= limites.piezas;
    if demasiadas {
        // Elegir cuáles leer dependería de su orden: se lee solo el base.
        for n in 1..=solicitud.divisiones.len().min(limites.piezas) {
            anotar_parcial(analisis, MotivoParcial::Piezas, division(n));
        }
        return Ok(Some(piezas));
    }
    let mut legibles = Vec::new();
    let mut fallos = Vec::new();
    for &fuente in &solicitud.divisiones {
        let abierta = Lector::nuevo(fuente, control, limites.bloque).and_then(|lector| {
            let zip = zip::abrir(&lector, limites)?.ok_or(MotivoParcial::Ilegible)?;
            Ok((lector, zip))
        });
        match abierta {
            Ok((lector, zip)) => legibles.push((zip.huella, lector.tamano, [0; 32], lector, zip)),
            Err(motivo) => fallos.push(motivo),
        }
    }
    // El índice basta para ordenarlas, salvo que dos lo compartan.
    let claves: Vec<_> = legibles.iter().map(|l| (l.0, l.1)).collect();
    for l in &mut legibles {
        if claves.iter().filter(|c| **c == (l.0, l.1)).count() > 1 {
            match huella_completa(&l.3) {
                Ok(huella) => l.2 = huella,
                Err(m) if corte(m) => fallos.push(m),
                Err(_) => {}
            }
        }
    }
    legibles.sort_by_key(|a| (a.0, a.1, a.2));
    let cuantas = legibles.len();
    for (n, (_, _, _, lector, zip)) in legibles.into_iter().enumerate() {
        piezas.push(Abierta {
            pieza: division(n + 1),
            lector,
            zip,
        });
    }
    fallos.sort_unstable();
    for (n, motivo) in fallos.into_iter().enumerate() {
        anotar_parcial(analisis, motivo, division(cuantas + n + 1));
    }
    Ok(Some(piezas))
}

/// Las divisiones se numeran desde cero; la pieza cero es el base.
fn division(orden: usize) -> Pieza {
    Pieza::Division(u16::try_from(orden.saturating_sub(1)).unwrap_or(u16::MAX))
}

fn huella_completa(lector: &Lector<'_>) -> Result<[u8; 32], MotivoParcial> {
    let mut huella = Sha256::new();
    lector.recorrer(0, lector.tamano, &mut |b| {
        huella.update(b);
        Ok(true)
    })?;
    Ok(huella.finalize().into())
}

struct Pasada<'a> {
    limites: &'a LimitesAnalisis,
    control: &'a dyn Control,
    presupuesto: Presupuesto,
    buscador: Buscador,
    manifiestos: Vec<(Pieza, Manifiesto)>,
}

impl Pasada<'_> {
    fn leer(
        &mut self,
        clase: Clase,
        pieza: Pieza,
        lector: &Lector<'_>,
        entrada: &Entrada,
        analisis: &mut AnalisisApk,
    ) -> Result<(), MotivoParcial> {
        let tope = self.limites.en_memoria;
        match clase {
            Clase::Manifiesto => {
                let (bytes, fin) = contenido::entero(lector, entrada, &mut self.presupuesto, tope)?;
                medir(entrada, fin, analisis);
                let leido = manifiesto::leer(&bytes);
                if leido.malformado {
                    analisis.anomalias.insert(Anomalia::ManifiestoMalformado);
                }
                self.manifiestos.push((pieza, leido));
                Ok(())
            }
            Clase::Codigo => {
                // Android no puede abrir un DEX con otra compresión: leerlo daría por bueno un señuelo.
                if !matches!(entrada.metodo, SIN_COMPRIMIR | DEFLATE) {
                    return Err(MotivoParcial::Ilegible);
                }
                let (bytes, fin) = contenido::entero(lector, entrada, &mut self.presupuesto, tope)?;
                medir(entrada, fin, analisis);
                let rarezas = self.buscador.leer(&bytes, self.limites.filas_dex)?;
                if rarezas.malformado {
                    analisis.anomalias.insert(Anomalia::DexMalformado);
                }
                if rarezas.sobra {
                    analisis.anomalias.insert(Anomalia::TamanoFalso);
                }
                Ok(())
            }
            Clase::Resto => self.resto(pieza, lector, entrada, analisis),
        }
    }

    fn resto(
        &mut self,
        pieza: Pieza,
        lector: &Lector<'_>,
        entrada: &Entrada,
        analisis: &mut AnalisisApk,
    ) -> Result<(), MotivoParcial> {
        let entropia = (self.limites.entropia_desde, self.limites.entropia_minima);
        let c = contenido::mirar(
            lector,
            entrada,
            &mut self.presupuesto,
            self.limites.en_memoria,
            entropia,
        )?;
        medir(entrada, c.fin, analisis);
        analisis.datos_cifrados |= c.parece_cifrado;
        let mut parcial = None;
        let tipo = match c.formato {
            Formato::Otro => return Ok(()),
            Formato::Elf => {
                analisis.opaco.insert(CausaOpaca::CodigoNativo);
                if entrada.nombre.starts_with(b"lib/") {
                    return Ok(());
                }
                TipoIncrustado::Elf
            }
            Formato::Dex => TipoIncrustado::Dex,
            Formato::Zip => match c.zip.map(|z| self.abrir_incrustado(&z)) {
                Some(Ok(None)) => return Ok(()),
                Some(Ok(Some(TipoIncrustado::Apk(None)))) => {
                    parcial = Some(MotivoParcial::Ilegible);
                    TipoIncrustado::Apk(None)
                }
                Some(Ok(Some(tipo))) => tipo,
                Some(Err(motivo)) => {
                    parcial = Some(motivo);
                    TipoIncrustado::ZipSinAbrir
                }
                None => {
                    parcial = Some(MotivoParcial::Memoria);
                    TipoIncrustado::ZipSinAbrir
                }
            },
        };
        if tipo == TipoIncrustado::Dex {
            analisis.opaco.insert(CausaOpaca::DexIncrustado);
        }
        if analisis.incrustados.len() >= self.limites.incrustados {
            return Err(MotivoParcial::Memoria);
        }
        let ruta = entrada.nombre.get(..RUTA_MAXIMA).unwrap_or(&entrada.nombre);
        analisis.incrustados.insert(Incrustado {
            pieza,
            ruta: String::from_utf8_lossy(ruta).into_owned(),
            tipo,
            tamano: c.fin.largo,
            sha256: HuellaSha256::desde_bytes(c.sha256),
        });
        parcial.map_or(Ok(()), Err)
    }

    /// Qué es un ZIP: otra app, código suelto o nada que interese. No entra en lo que lleve dentro.
    fn abrir_incrustado(&mut self, bytes: &[u8]) -> Result<Option<TipoIncrustado>, MotivoParcial> {
        let fuente = EnMemoria(bytes);
        let lector = Lector::nuevo(&fuente, self.control, self.limites.bloque)?;
        let zip = zip::abrir(&lector, self.limites)?.ok_or(MotivoParcial::Ilegible)?;
        if let Some(entrada) = zip.entradas.iter().find(|e| e.nombre == MANIFIESTO) {
            let tope = self.limites.en_memoria;
            let paquete = match contenido::entero(&lector, entrada, &mut self.presupuesto, tope) {
                Ok((bytes, _)) => manifiesto::leer(&bytes)
                    .paquete
                    .and_then(|p| Paquete::nuevo(&p).ok()),
                Err(MotivoParcial::Ilegible) => None,
                Err(motivo) => return Err(motivo),
            };
            return Ok(Some(TipoIncrustado::Apk(paquete)));
        }
        if zip.entradas.iter().any(|e| es_codigo(&e.nombre)) {
            return Ok(Some(TipoIncrustado::Dex));
        }
        match zip.motivos.first() {
            Some(motivo) => Err(*motivo),
            None => Ok(None),
        }
    }
}

fn medir(entrada: &Entrada, fin: Fin, analisis: &mut AnalisisApk) {
    if fin.largo != entrada.tamano {
        analisis.anomalias.insert(Anomalia::TamanoFalso);
    }
    if fin.sobrantes {
        analisis.anomalias.insert(Anomalia::BytesSinDueno);
    }
}

/// Compara los manifiestos con lo que informa Android. Permisos y componentes se unen, como hace Android, y solo se
/// comparan si se leyeron todos.
fn comparar(
    manifiestos: &[(Pieza, Manifiesto)],
    piezas: usize,
    informado: &InformadoPorAndroid,
) -> BTreeSet<DiferenciaManifiesto> {
    let mut diferencias = BTreeSet::new();
    let base = manifiestos.iter().find(|(p, _)| *p == Pieza::Base);
    if let Some((_, base)) = base {
        if base
            .paquete
            .as_ref()
            .is_some_and(|p| p != informado.paquete.texto())
        {
            diferencias.insert(DiferenciaManifiesto::Paquete);
        }
        if let (Some(archivo), Some(android)) = (base.version, informado.version.dato())
            && archivo != *android
        {
            diferencias.insert(DiferenciaManifiesto::Version);
        }
    }
    let todos = manifiestos.len() == piezas && manifiestos.iter().all(|(_, m)| !m.malformado);
    if todos {
        let unir = |permisos: bool| -> BTreeSet<(&str, &str)> {
            manifiestos
                .iter()
                .flat_map(|(_, m)| {
                    let p = m.permisos.iter().map(|p| (p.as_str(), ""));
                    let c = m.componentes.iter().map(|(c, p)| (c.as_str(), p.as_str()));
                    p.filter(move |_| permisos)
                        .chain(c.filter(move |_| !permisos))
                })
                .collect()
        };
        if let Some(android) = informado.permisos.dato()
            && android
                .iter()
                .map(|p| (p.as_str(), ""))
                .collect::<BTreeSet<_>>()
                != unir(true)
        {
            diferencias.insert(DiferenciaManifiesto::Permisos);
        }
        if let Some(android) = informado.componentes.dato()
            && android
                .iter()
                .map(|(c, p)| (c.as_str(), p.as_str()))
                .collect::<BTreeSet<_>>()
                != unir(false)
        {
            diferencias.insert(DiferenciaManifiesto::Componentes);
        }
    }
    diferencias
}

const _: () = assert!(Aparicion::Metodo as u8 == 0 && Aparicion::Texto as u8 == 1);
