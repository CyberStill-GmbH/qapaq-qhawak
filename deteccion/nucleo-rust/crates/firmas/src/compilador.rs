//! Importa los YAML de indicadores. Solo para el equipo de compilación.
//!
//! Falla ante cualquier clave desconocida, duplicado o dato con formato inválido. Las rarezas conocidas de la fuente
//! se declaran una por una en `fuente.yaml`; declarar una que ya no existe también es un error.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use dominio::{Fecha, Huella, HuellaSha1, Paquete};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::indicadores::{Familia, Indicadores, Tienda, Tipo};
use crate::limites;
use crate::publicos::es_publico;

/// Bytes de cada archivo de origen.
pub const ARCHIVO_BYTES: usize = 1024 * 1024;

/// Contenido de los archivos de origen.
#[derive(Debug, Clone, Copy)]
pub struct Fuentes<'a> {
    /// `ioc.yaml`, familias de espionaje.
    pub espionaje: &'a [u8],
    /// `watchware.yaml`, familias de supervisión.
    pub supervision: &'a [u8],
    /// `fuente.yaml`, procedencia y rarezas admitidas.
    pub fuente: &'a [u8],
    /// `reclasificacion.yaml`, las apps de doble uso que se revisaron.
    pub reclasificacion: &'a [u8],
    /// `tiendas.yaml`.
    pub tiendas: &'a [u8],
}

/// Por qué se detuvo la importación. Los archivos son públicos, así que el error puede citar su contenido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorImportacion {
    /// Archivo.
    pub archivo: &'static str,
    /// Motivo.
    pub motivo: String,
}

impl fmt::Display for ErrorImportacion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.archivo, self.motivo)
    }
}

impl std::error::Error for ErrorImportacion {}

/// Cuántas familias publican cada dato.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Totales {
    /// Familias.
    pub familias: usize,
    /// Con paquete y certificado: las únicas que pueden confirmarse.
    pub paquete_y_certificado: usize,
    /// Solo con paquetes.
    pub solo_paquete: usize,
    /// Solo con certificados.
    pub solo_certificado: usize,
    /// Sin ninguno de los dos.
    pub ninguno: usize,
}

const IOC: &str = "ioc.yaml";
const WATCHWARE: &str = "watchware.yaml";
const FUENTE: &str = "fuente.yaml";
const RECLASIFICACION: &str = "reclasificacion.yaml";
const TIENDAS: &str = "tiendas.yaml";

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct C2Yaml {
    ip: Vec<String>,
    ips: Vec<String>,
    domains: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FamiliaYaml {
    name: String,
    #[serde(rename = "type")]
    tipo: String,
    #[serde(default)]
    names: Vec<String>,
    #[serde(default)]
    packages: Vec<String>,
    #[serde(default)]
    certificates: Vec<String>,
    #[serde(default)]
    certificate_cname_re: Vec<String>,
    #[serde(default)]
    certificate_organizations: Vec<String>,
    #[serde(default)]
    ios_bundles: Vec<String>,
    #[serde(default)]
    websites: Vec<String>,
    #[serde(default)]
    distribution: Vec<String>,
    #[serde(default)]
    c2: C2Yaml,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FuenteYaml {
    repositorio: String,
    commit: String,
    importado: String,
    licencia: String,
    atribucion: String,
    en_las_dos_listas: Vec<String>,
    paquetes_en_varias_familias: Vec<String>,
    certificados_en_varias_familias: Vec<String>,
    sitios_en_las_dos_listas: Vec<String>,
    nombres_en_las_dos_listas: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TiendaYaml {
    paquete: String,
    #[serde(default)]
    certificados_sha256: Vec<String>,
    #[serde(default)]
    admite_app_del_sistema: bool,
    fuente: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TiendasYaml {
    tiendas: Vec<TiendaYaml>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReclasificacionesYaml {
    reclasificaciones: Vec<ReclasificacionYaml>,
}

/// La decisión es por paquete y certificado: una familia puede tener una variante oculta o una recompilación ajena.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReclasificacionYaml {
    familia: String,
    categoria: String,
    paquetes: Vec<String>,
    certificados: Vec<String>,
    motivo: String,
    fuentes: Vec<String>,
    fecha: String,
    commit: String,
}

struct FamiliaLeida {
    nombre: String,
    /// Todos sus nombres, normalizados.
    nombres: BTreeSet<String>,
    sitios: BTreeSet<String>,
    paquetes: BTreeSet<Paquete>,
    certificados: BTreeSet<HuellaSha1>,
}

impl FamiliaLeida {
    fn con_tipo(self, tipo: Tipo) -> Familia {
        Familia {
            tipo,
            paquetes: self.paquetes,
            certificados: self.certificados,
        }
    }

    fn clave(&self) -> String {
        normalizar(&self.nombre)
    }
}

/// Solo letras y números, en minúsculas: «WiseMo», «Wisemo» y «Wise-Mo» son el mismo nombre.
fn normalizar(nombre: &str) -> String {
    let letras = nombre.chars().filter(|c| c.is_alphanumeric());
    letras.flat_map(char::to_lowercase).collect()
}

/// Importa las fuentes y las valida.
pub fn importar(version: u64, fuentes: Fuentes<'_>) -> Result<Indicadores, ErrorImportacion> {
    let espionaje = leer_familias(IOC, "stalkerware", fuentes.espionaje)?;
    let mut supervision = leer_familias(WATCHWARE, "watchware", fuentes.supervision)?;
    let fuente: FuenteYaml = leer_yaml(FUENTE, fuentes.fuente)?;
    validar_procedencia(&fuente)?;

    let de_supervision: BTreeSet<String> = supervision.iter().map(FamiliaLeida::clave).collect();
    let compartidos = validar_rarezas(&espionaje, &supervision, &de_supervision, &fuente)?;
    let (mut de_doble_uso, de_quien_supervisa) = leer_reclasificaciones(
        fuentes.reclasificacion,
        &espionaje,
        &supervision,
        &fuente.commit,
    )?;

    let mut familias = Vec::new();
    for mut familia in espionaje {
        // La misma familia en las dos listas: todos sus datos valen para reconocerla como supervisión.
        if let Some(misma) = supervision
            .iter_mut()
            .find(|s| s.clave() == familia.clave())
        {
            misma.paquetes.extend(familia.paquetes.iter().cloned());
            misma.certificados.append(&mut familia.certificados);
            if de_doble_uso.contains_key(&familia.nombre) {
                let motivo = format!("{}: ya cuenta como supervisión", familia.nombre);
                return Err(fallo(RECLASIFICACION, motivo));
            }
            continue;
        }
        familia
            .certificados
            .retain(|c| !compartidos.contains(c) && !es_publico(c));
        // La familia de espionaje queda entera: la parte revisada solo la anula con su paquete y su certificado.
        if let Some(revisada) = de_doble_uso.remove(&familia.nombre) {
            if !revisada.certificados.is_subset(&familia.certificados) {
                let motivo = format!("{}: el certificado no es solo suyo", familia.nombre);
                return Err(fallo(RECLASIFICACION, motivo));
            }
            familias.push(revisada);
        }
        familias.push(familia.con_tipo(Tipo::Espionaje));
    }
    // En supervisión el paquete ya distingue a la familia y no se abre P11: solo se excluyen los públicos.
    familias.extend(supervision.into_iter().map(|mut familia| {
        familia.certificados.retain(|c| !es_publico(c));
        familia.con_tipo(Tipo::Supervision)
    }));
    familias.retain(|f| !f.paquetes.is_empty() || !f.certificados.is_empty());
    familias.extend(de_quien_supervisa.into_values());
    let tiendas = leer_tiendas(fuentes.tiendas)?;
    Indicadores::nuevo(version, fuente.atribucion, familias, tiendas)
        .map_err(|error| fallo(FUENTE, error.to_string()))
}

/// Cuenta los datos de `ioc.yaml` y de `watchware.yaml`, en ese orden.
pub fn contar(fuentes: Fuentes<'_>) -> Result<[Totales; 2], ErrorImportacion> {
    let contar = |familias: Vec<FamiliaLeida>| {
        let mut totales = Totales::default();
        for f in &familias {
            totales.familias += 1;
            *match (f.paquetes.is_empty(), f.certificados.is_empty()) {
                (false, false) => &mut totales.paquete_y_certificado,
                (false, true) => &mut totales.solo_paquete,
                (true, false) => &mut totales.solo_certificado,
                (true, true) => &mut totales.ninguno,
            } += 1;
        }
        totales
    };
    Ok([
        contar(leer_familias(IOC, "stalkerware", fuentes.espionaje)?),
        contar(leer_familias(WATCHWARE, "watchware", fuentes.supervision)?),
    ])
}

fn fallo(archivo: &'static str, motivo: impl Into<String>) -> ErrorImportacion {
    ErrorImportacion {
        archivo,
        motivo: motivo.into(),
    }
}

/// El analizador rechaza claves desconocidas, claves repetidas y tipos inesperados.
fn leer_yaml<T: DeserializeOwned>(
    archivo: &'static str,
    bytes: &[u8],
) -> Result<T, ErrorImportacion> {
    if bytes.len() > ARCHIVO_BYTES {
        return Err(fallo(archivo, format!("supera {ARCHIVO_BYTES} bytes")));
    }
    serde_saphyr::from_slice(bytes).map_err(|e| fallo(archivo, e.to_string()))
}

fn leer_familias(
    archivo: &'static str,
    tipo: &str,
    bytes: &[u8],
) -> Result<Vec<FamiliaLeida>, ErrorImportacion> {
    let familias: Vec<FamiliaYaml> = leer_yaml(archivo, bytes)?;
    if familias.is_empty() || familias.len() > limites::FAMILIAS {
        return Err(fallo(archivo, "lista vacía o demasiado larga"));
    }
    let mut nombres = BTreeSet::new();
    familias
        .into_iter()
        .map(|familia| {
            let nombre = familia.name.clone();
            if !nombres.insert(nombre.to_lowercase()) {
                return Err(fallo(archivo, format!("familia repetida: {nombre}")));
            }
            validar_familia(familia, tipo)
                .map_err(|motivo| fallo(archivo, format!("{nombre}: {motivo}")))
        })
        .collect()
}

fn validar_familia(familia: FamiliaYaml, tipo: &str) -> Result<FamiliaLeida, String> {
    if !texto_valido(&familia.name) {
        return Err("nombre inválido".to_owned());
    }
    if familia.tipo != tipo {
        return Err(format!("tipo inesperado: {}", familia.tipo));
    }
    // No se usan, pero un dato mal formado indica que la fuente cambió o que se leyó mal.
    let texto: fn(&str) -> bool = texto_valido;
    for (campo, lista, valido) in [
        ("names", &familia.names, texto),
        ("certificate_cname_re", &familia.certificate_cname_re, texto),
        (
            "certificate_organizations",
            &familia.certificate_organizations,
            texto,
        ),
        ("ios_bundles", &familia.ios_bundles, segmentos_validos),
        ("websites", &familia.websites, sitio_valido),
        ("distribution", &familia.distribution, enlace_o_sitio),
        ("c2.domains", &familia.c2.domains, sitio_valido),
        ("c2.ip", &familia.c2.ip, ip_valida),
        ("c2.ips", &familia.c2.ips, ip_valida),
    ] {
        sin_repetir(campo, lista)?;
        if let Some(malo) = lista.iter().find(|t| !valido(t)) {
            return Err(format!("{campo} con formato inválido: {malo}"));
        }
    }
    sin_repetir("packages", &familia.packages)?;
    sin_repetir("certificates", &familia.certificates)?;
    let paquetes = familia
        .packages
        .iter()
        .map(|t| Paquete::de_catalogo(t).map_err(|_| format!("paquete inválido: {t}")))
        .collect::<Result<_, _>>()?;
    let certificados = familia
        .certificates
        .iter()
        .map(|t| certificado(t).ok_or_else(|| format!("certificado inválido: {t}")))
        .collect::<Result<_, _>>()?;
    Ok(FamiliaLeida {
        nombres: familia
            .names
            .iter()
            .chain([&familia.name])
            .map(|n| normalizar(n))
            .collect(),
        nombre: familia.name,
        sitios: familia
            .websites
            .iter()
            .map(|s| s.to_lowercase().trim_start_matches("www.").to_owned())
            .collect(),
        paquetes,
        certificados,
    })
}

/// La fuente publica las huellas SHA-1 en mayúsculas.
fn certificado(texto: &str) -> Option<HuellaSha1> {
    if texto.bytes().any(|b| b.is_ascii_lowercase()) {
        return None;
    }
    Huella::desde_hex(&texto.to_ascii_lowercase()).ok()
}

fn sin_repetir(campo: &str, lista: &[String]) -> Result<(), String> {
    let mut vistos = BTreeSet::new();
    match lista.iter().find(|t| !vistos.insert(t.as_str())) {
        Some(repetido) => Err(format!("{campo} repetido: {repetido}")),
        None => Ok(()),
    }
}

fn texto_valido(texto: &str) -> bool {
    !texto.is_empty()
        && texto.trim() == texto
        && texto.chars().count() <= 200
        && !texto.chars().any(char::is_control)
}

fn ip_valida(texto: &str) -> bool {
    texto.parse::<std::net::IpAddr>().is_ok()
}

fn segmentos_validos(texto: &str) -> bool {
    let valido = |parte: &str| {
        !parte.is_empty()
            && parte
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    };
    texto.len() <= 253 && texto.contains('.') && texto.split('.').all(valido)
}

/// Dominio o dirección IP, sin protocolo ni ruta.
fn sitio_valido(texto: &str) -> bool {
    segmentos_validos(texto) || ip_valida(texto)
}

/// Un sitio, o un enlace http(s) a uno.
fn enlace_o_sitio(texto: &str) -> bool {
    let resto = texto
        .strip_prefix("https://")
        .or_else(|| texto.strip_prefix("http://"));
    match resto {
        Some(resto) => {
            let servidor = resto.split('/').next().unwrap_or_default();
            sitio_valido(servidor) && resto.bytes().all(|b| b.is_ascii_graphic())
        }
        None => sitio_valido(texto),
    }
}

/// Compara las rarezas encontradas con las declaradas y devuelve los certificados compartidos. Una familia que figura
/// en las dos listas con el mismo nombre es una sola.
fn validar_rarezas(
    espionaje: &[FamiliaLeida],
    supervision: &[FamiliaLeida],
    de_supervision: &BTreeSet<String>,
    fuente: &FuenteYaml,
) -> Result<BTreeSet<HuellaSha1>, ErrorImportacion> {
    let mut por_paquete: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    let mut por_certificado: BTreeMap<HuellaSha1, BTreeSet<String>> = BTreeMap::new();
    for familia in espionaje.iter().chain(supervision) {
        for paquete in &familia.paquetes {
            let familias = por_paquete.entry(paquete.texto()).or_default();
            familias.insert(familia.clave());
        }
        for &certificado in &familia.certificados {
            let familias = por_certificado.entry(certificado).or_default();
            familias.insert(familia.clave());
        }
    }
    let en_las_dos = espionaje
        .iter()
        .filter(|f| de_supervision.contains(&f.clave()))
        .map(|f| f.nombre.clone());
    // Dos familias con el mismo sitio o algún nombre en común pueden ser la misma.
    let en_comun = |datos: fn(&FamiliaLeida) -> &BTreeSet<String>| -> BTreeSet<String> {
        let de_otra = |e| supervision.iter().filter(move |s| s.clave() != e);
        espionaje
            .iter()
            .flat_map(|e| de_otra(e.clave()).flat_map(move |s| datos(s).intersection(datos(e))))
            .cloned()
            .collect()
    };
    let paquetes = por_paquete
        .iter()
        .filter(|(_, familias)| familias.len() > 1)
        .map(|(paquete, _)| (*paquete).to_owned());
    let compartidos: BTreeSet<HuellaSha1> = por_certificado
        .iter()
        .filter(|(_, familias)| familias.len() > 1)
        .map(|(certificado, _)| *certificado)
        .collect();
    comparar_rarezas(
        "en_las_dos_listas",
        en_las_dos.collect(),
        &fuente.en_las_dos_listas,
    )?;
    comparar_rarezas(
        "sitios_en_las_dos_listas",
        en_comun(|f| &f.sitios),
        &fuente.sitios_en_las_dos_listas,
    )?;
    comparar_rarezas(
        "nombres_en_las_dos_listas",
        en_comun(|f| &f.nombres),
        &fuente.nombres_en_las_dos_listas,
    )?;
    comparar_rarezas(
        "paquetes_en_varias_familias",
        paquetes.collect(),
        &fuente.paquetes_en_varias_familias,
    )?;
    comparar_rarezas(
        "certificados_en_varias_familias",
        compartidos
            .iter()
            .map(|c| c.to_string().to_uppercase())
            .collect(),
        &fuente.certificados_en_varias_familias,
    )?;
    Ok(compartidos)
}

/// Lo encontrado debe ser exactamente lo declarado.
fn comparar_rarezas(
    campo: &str,
    encontradas: BTreeSet<String>,
    declaradas: &[String],
) -> Result<(), ErrorImportacion> {
    sin_repetir(campo, declaradas).map_err(|motivo| fallo(FUENTE, motivo))?;
    let declaradas: BTreeSet<String> = declaradas.iter().cloned().collect();
    if let Some(nueva) = encontradas.difference(&declaradas).next() {
        return Err(fallo(FUENTE, format!("{campo}: sin declarar {nueva}")));
    }
    if let Some(sobra) = declaradas.difference(&encontradas).next() {
        return Err(fallo(FUENTE, format!("{campo}: ya no existe {sobra}")));
    }
    Ok(())
}

fn validar_procedencia(fuente: &FuenteYaml) -> Result<(), ErrorImportacion> {
    let campos = [
        ("repositorio", fuente.repositorio.starts_with("https://")),
        ("commit", Huella::<20>::desde_hex(&fuente.commit).is_ok()),
        ("importado", Fecha::desde_texto(&fuente.importado).is_ok()),
        ("licencia", fuente.licencia == "CC-BY-4.0"),
    ];
    match campos.iter().find(|(_, valido)| !valido) {
        Some((campo, _)) => Err(fallo(FUENTE, format!("{campo} inválido"))),
        None => Ok(()),
    }
}

/// Lo revisado de cada familia, por su nombre.
type Revisadas = BTreeMap<String, Familia>;

/// Parte de doble uso, y parte de quien supervisa, de cada familia. Cada decisión debe explicarse, citar su fuente y decir contra qué commit se
/// revisó: si la fuente se actualiza, hay que revisarla otra vez.
fn leer_reclasificaciones(
    bytes: &[u8],
    espionaje: &[FamiliaLeida],
    supervision: &[FamiliaLeida],
    commit: &str,
) -> Result<(Revisadas, Revisadas), ErrorImportacion> {
    let yaml: ReclasificacionesYaml = leer_yaml(RECLASIFICACION, bytes)?;
    let (mut de_doble_uso, mut de_quien_supervisa) = (Revisadas::new(), Revisadas::new());
    for r in yaml.reclasificaciones {
        let mal = |motivo: &str| fallo(RECLASIFICACION, format!("{}: {motivo}", r.familia));
        let (tipo, lista, revisadas) = match Tipo::desde_nombre(&r.categoria) {
            Some(tipo @ Tipo::DobleUso) => (tipo, espionaje, &mut de_doble_uso),
            Some(tipo @ Tipo::DeQuienSupervisa) => (tipo, supervision, &mut de_quien_supervisa),
            _ => return Err(mal("categoría desconocida")),
        };
        let familia = lista
            .iter()
            .find(|f| f.nombre == r.familia)
            .ok_or_else(|| mal("no figura en la lista de su categoría"))?;
        if r.motivo.trim() != r.motivo || r.motivo.split_whitespace().count() < 5 {
            return Err(mal("falta el motivo"));
        }
        if r.fuentes.is_empty() || !r.fuentes.iter().all(|f| enlace_seguro(f)) {
            return Err(mal("falta la fuente"));
        }
        if Fecha::desde_texto(&r.fecha).is_err() {
            return Err(mal("fecha inválida"));
        }
        if r.commit != commit {
            return Err(mal("se revisó contra otro commit de la fuente"));
        }
        sin_repetir("paquetes", &r.paquetes).map_err(|m| mal(&m))?;
        let paquetes = r
            .paquetes
            .iter()
            .map(|t| Paquete::de_catalogo(t).map_err(|_| mal("paquete inválido")))
            .collect::<Result<BTreeSet<_>, _>>()?;
        if paquetes.is_empty() || !paquetes.is_subset(&familia.paquetes) {
            return Err(mal("los paquetes deben ser de esa familia"));
        }
        sin_repetir("certificados", &r.certificados).map_err(|m| mal(&m))?;
        let certificados = r
            .certificados
            .iter()
            .map(|t| certificado(t).ok_or_else(|| mal("certificado inválido")))
            .collect::<Result<BTreeSet<_>, _>>()?;
        if certificados.is_empty() || !certificados.is_subset(&familia.certificados) {
            return Err(mal("los certificados deben ser de esa familia"));
        }
        let revisada = Familia {
            tipo,
            paquetes,
            certificados,
        };
        if revisadas.insert(r.familia.clone(), revisada).is_some() {
            return Err(mal("familia repetida"));
        }
    }
    Ok((de_doble_uso, de_quien_supervisa))
}

/// Enlace https a un dominio, no a una dirección IP.
fn enlace_seguro(texto: &str) -> bool {
    let servidor = texto
        .strip_prefix("https://")
        .and_then(|resto| resto.split('/').next());
    enlace_o_sitio(texto) && servidor.is_some_and(|s| segmentos_validos(s) && !ip_valida(s))
}

fn leer_tiendas(bytes: &[u8]) -> Result<Vec<Tienda>, ErrorImportacion> {
    let yaml: TiendasYaml = leer_yaml(TIENDAS, bytes)?;
    yaml.tiendas.iter().map(leer_tienda).collect()
}

fn leer_tienda(tienda: &TiendaYaml) -> Result<Tienda, ErrorImportacion> {
    let mal = |motivo: &str| fallo(TIENDAS, format!("{}: {motivo}", tienda.paquete));
    if !enlace_seguro(&tienda.fuente) {
        return Err(mal("falta la fuente oficial"));
    }
    sin_repetir("certificados_sha256", &tienda.certificados_sha256).map_err(|m| mal(&m))?;
    let certificados = tienda
        .certificados_sha256
        .iter()
        .map(|t| Huella::desde_hex(t).map_err(|_| mal("certificado inválido")))
        .collect::<Result<_, _>>()?;
    Ok(Tienda {
        paquete: Paquete::de_catalogo(&tienda.paquete).map_err(|_| mal("paquete inválido"))?,
        certificados,
        admite_app_del_sistema: tienda.admite_app_del_sistema,
    })
}
