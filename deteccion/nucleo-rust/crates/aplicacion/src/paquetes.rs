//! PaqueteReglas de reglas e indicadores, y de dónde se acepta.

use std::fmt;

use dominio::{Fecha, HuellaSha256};

use crate::puertos::{CatalogoIndicadores, ErrorAlmacen, EvaluadorReglas};

/// Reglas e indicadores que viajan juntos, con una sola versión.
///
/// Que exista uno no dice de dónde viene: quien lo abre debe haber comprobado antes que es de fiar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaqueteReglas {
    /// Crece con cada paquete. Es también la versión de las reglas y de los indicadores.
    pub version: u64,
    /// Día en que se preparó.
    pub emitido: Fecha,
    /// Último día en que se considera al día.
    pub vence: Fecha,
    /// Reglas compiladas.
    pub reglas: Vec<u8>,
    /// Indicadores compilados.
    pub indicadores: Vec<u8>,
}

/// Un paquete no se acepta. No incluye su contenido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorPaquete {
    /// Supera el tamaño admitido.
    DemasiadoGrande,
    /// No tiene la forma esperada.
    Estructura,
    /// Es de un formato que esta versión no entiende.
    FormatoDesconocido(u64),
    /// No es, byte a byte, el que venía con la app.
    NoEsElIncluido,
    /// La clave no es de confianza. Sin claves configuradas, ninguna lo es.
    ClaveDesconocida,
    /// La clave dejó de valer para paquetes de esta versión.
    ClaveRetirada,
    /// La firma no corresponde.
    FirmaInvalida,
    /// La firma vale, pero las reglas o los indicadores no son válidos o son de otra versión.
    Contenido,
}

impl fmt::Display for ErrorPaquete {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DemasiadoGrande => f.write_str("el paquete es demasiado grande"),
            Self::Estructura => f.write_str("estructura del paquete no válida"),
            Self::FormatoDesconocido(v) => write!(f, "formato de paquete {v} desconocido"),
            Self::NoEsElIncluido => f.write_str("no es el paquete incluido en la app"),
            Self::ClaveDesconocida => f.write_str("la clave del paquete no es de confianza"),
            Self::ClaveRetirada => f.write_str("la clave del paquete ya no vale para esa versión"),
            Self::FirmaInvalida => f.write_str("la firma del paquete no es válida"),
            Self::Contenido => f.write_str("el contenido del paquete no es válido"),
        }
    }
}

impl std::error::Error for ErrorPaquete {}

/// PaqueteReglas cuya firma se comprobó.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaqueteFirmado {
    /// Contenido.
    pub paquete: PaqueteReglas,
    /// Huella de la clave pública que lo firmó.
    pub clave: HuellaSha256,
    /// Huella de los bytes completos.
    pub huella: HuellaSha256,
}

/// Decide de qué paquetes se fía la app.
pub trait VerificadorPaquetes {
    /// El paquete que viene con la app.
    fn incluido(&self) -> Result<PaqueteReglas, ErrorPaquete>;
    /// Comprueba la firma antes de mirar el contenido.
    fn abrir_firmado(&self, bytes: &[u8]) -> Result<PaqueteFirmado, ErrorPaquete>;
    /// ¿Se acepta todavía esta clave para esta versión?
    fn acepta(&self, clave: HuellaSha256, version: u64) -> bool;
}

/// Convierte las dos partes de un paquete en algo que se puede evaluar. Las valida como si fueran hostiles.
pub trait LectorContenido {
    /// Reglas.
    type Reglas: EvaluadorReglas;
    /// Indicadores.
    type Indicadores: CatalogoIndicadores;
    /// Lee las dos partes. Su versión debe ser la del paquete.
    fn leer(
        &self,
        paquete: &PaqueteReglas,
    ) -> Result<(Self::Reglas, Self::Indicadores), ErrorPaquete>;
}

/// El paquete más nuevo que se aceptó. Impide volver a uno anterior aunque el archivo se pierda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Marca {
    /// Versión.
    pub version: u64,
    /// Clave que lo firmó. Si deja de aceptarse, la marca pierde su valor: quien robó la clave pudo inflarla.
    pub clave: HuellaSha256,
    /// Huella de los bytes completos.
    pub huella: HuellaSha256,
}

/// Guarda el último paquete aceptado y su marca, en dos archivos privados y con reemplazo atómico.
pub trait AlmacenPaquetes {
    /// Bytes del último paquete. `None` si no hay.
    fn leer_paquete(&self) -> Result<Option<Vec<u8>>, ErrorAlmacen>;
    /// Lo reemplaza.
    fn guardar_paquete(&mut self, bytes: &[u8]) -> Result<(), ErrorAlmacen>;
    /// Marca del último aceptado.
    fn leer_marca(&self) -> Result<EstadoMarca, ErrorAlmacen>;
    /// La reemplaza.
    fn guardar_marca(&mut self, marca: Marca) -> Result<(), ErrorAlmacen>;
}

/// Lo que encontró el almacén al buscar la marca.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoMarca {
    /// Nunca se guardó, o se borró.
    Ninguna,
    /// Válida.
    Disponible(Marca),
    /// Existe, pero su contenido no es válido.
    Danada,
}

/// De dónde salió el paquete en uso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Procedencia {
    /// Venía con la app.
    Incluido,
    /// Se recibió después, firmado.
    Firmado,
}

impl Procedencia {
    /// Nombre estable.
    pub const fn nombre(self) -> &'static str {
        match self {
            Self::Incluido => "incluido",
            Self::Firmado => "firmado",
        }
    }
}

/// Si el paquete está al día. Uno vencido se sigue usando: revisar con reglas viejas es mejor que no revisar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vigencia {
    /// Al día.
    Vigente,
    /// Pasó su fecha. La app debe decirlo.
    Vencido,
    /// La fecha del teléfono es anterior al paquete, así que no se puede saber.
    NoComprobable,
}

impl Vigencia {
    /// Nombre estable.
    pub const fn nombre(self) -> &'static str {
        match self {
            Self::Vigente => "vigente",
            Self::Vencido => "vencido",
            Self::NoComprobable => "no_comprobable",
        }
    }

    fn de(paquete: &PaqueteReglas, hoy: Fecha) -> Self {
        if hoy < paquete.emitido {
            Self::NoComprobable
        } else if hoy > paquete.vence {
            Self::Vencido
        } else {
            Self::Vigente
        }
    }
}

/// Con qué reglas se hizo una revisión.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EstadoPaquete {
    /// Versión en uso.
    pub version: u64,
    /// De dónde salió.
    pub procedencia: Procedencia,
    /// Último día en que se considera al día.
    pub vence: Fecha,
    /// Si está al día.
    pub vigencia: Vigencia,
    /// El paquete guardado no se pudo usar.
    pub guardado_descartado: bool,
    /// Versión más nueva que este teléfono llegó a tener, si ya no se puede usar.
    pub version_perdida: Option<u64>,
    /// No se pudo leer la marca: el paquete es auténtico, pero quizá no es el más nuevo que hubo.
    pub marca_sin_comprobar: bool,
}

/// Reglas e indicadores listos para revisar.
#[derive(Debug)]
pub struct PaqueteEnUso<R, I> {
    /// Reglas.
    pub reglas: R,
    /// Indicadores.
    pub indicadores: I,
    /// Estado. Va también en el informe.
    pub estado: EstadoPaquete,
}

/// No se instaló el paquete recibido. Sigue en uso el anterior.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorInstalar {
    /// No es de fiar o su contenido no es válido.
    Paquete(ErrorPaquete),
    /// Ya pasó su fecha.
    Vencido,
    /// No es más nuevo que el último aceptado.
    VersionAnterior,
    /// Falló el almacén.
    Almacen(ErrorAlmacen),
}

impl fmt::Display for ErrorInstalar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Paquete(error) => error.fmt(f),
            Self::Vencido => f.write_str("el paquete ya venció"),
            Self::VersionAnterior => {
                f.write_str("el paquete no es más nuevo que el último aceptado")
            }
            Self::Almacen(_) => f.write_str("no se pudo leer o guardar el paquete"),
        }
    }
}

impl std::error::Error for ErrorInstalar {}

impl From<ErrorPaquete> for ErrorInstalar {
    fn from(error: ErrorPaquete) -> Self {
        Self::Paquete(error)
    }
}

impl From<ErrorAlmacen> for ErrorInstalar {
    fn from(error: ErrorAlmacen) -> Self {
        Self::Almacen(error)
    }
}

/// Abre el paquete válido más nuevo: el guardado o el incluido. Que falle uno no impide usar el otro.
///
/// Solo falla si no hay ninguno, y eso es un error de la compilación de la app. Si el guardado no tiene marca, o la tiene
/// de una versión anterior, la escribe: así acaba lo que un corte dejó a medias.
pub fn abrir_paquete<L: LectorContenido>(
    verificador: &impl VerificadorPaquetes,
    lector: &L,
    almacen: &mut impl AlmacenPaquetes,
    hoy: Fecha,
) -> Result<PaqueteEnUso<L::Reglas, L::Indicadores>, ErrorPaquete> {
    let con_contenido =
        |paquete: PaqueteReglas| lector.leer(&paquete).map(|partes| (paquete, partes));
    let incluido = verificador.incluido().and_then(con_contenido);
    let leida = almacen.leer_marca();
    let marca_sin_comprobar = matches!(leida, Err(_) | Ok(EstadoMarca::Danada));
    let marca = match leida {
        Ok(EstadoMarca::Disponible(m)) if verificador.acepta(m.clave, m.version) => Some(m),
        _ => None,
    };
    // El paquete se guarda antes que su marca: uno anterior a ella solo puede estar ahí porque alguien lo cambió.
    let retrocede = |f: &PaqueteFirmado| {
        marca.is_some_and(|m| {
            f.paquete.version < m.version || f.paquete.version == m.version && f.huella != m.huella
        })
    };
    let guardado = match almacen.leer_paquete() {
        Ok(None) => None,
        Ok(Some(bytes)) => Some(
            verificador
                .abrir_firmado(&bytes)
                .ok()
                .filter(|f| !retrocede(f))
                .and_then(|f| {
                    let suya = Marca {
                        version: f.paquete.version,
                        clave: f.clave,
                        huella: f.huella,
                    };
                    con_contenido(f.paquete).ok().map(|c| (suya, c))
                }),
        ),
        Err(_) => Some(None),
    };
    let guardado_descartado = matches!(guardado, Some(None));
    let guardado = guardado.flatten().map(|(suya, contenido)| {
        // Sobre una dañada no se escribe: taparía el aviso. La repara la siguiente instalación.
        if !marca_sin_comprobar && marca != Some(suya) {
            // Si falla, se intentará la próxima vez.
            let _ = almacen.guardar_marca(suya);
        }
        contenido
    });
    let (procedencia, (paquete, (reglas, indicadores))) = match (incluido, guardado) {
        (Ok(i), Some(g)) if g.0.version > i.0.version => (Procedencia::Firmado, g),
        (Ok(i), _) => (Procedencia::Incluido, i),
        (Err(_), Some(g)) => (Procedencia::Firmado, g),
        (Err(error), None) => return Err(error),
    };
    let version_perdida = marca
        .filter(|m| m.version > paquete.version)
        .map(|m| m.version);
    Ok(PaqueteEnUso {
        reglas,
        indicadores,
        estado: EstadoPaquete {
            version: paquete.version,
            procedencia,
            vence: paquete.vence,
            vigencia: Vigencia::de(&paquete, hoy),
            guardado_descartado,
            version_perdida,
            marca_sin_comprobar,
        },
    })
}

/// Comprueba un paquete recibido y lo guarda. Si algo falla, no cambia nada. Para usarlo hay que volver a llamar a
/// [`abrir_paquete`].
pub fn instalar_paquete<L: LectorContenido>(
    verificador: &impl VerificadorPaquetes,
    lector: &L,
    almacen: &mut impl AlmacenPaquetes,
    bytes: &[u8],
    hoy: Fecha,
) -> Result<u64, ErrorInstalar> {
    let recibido = verificador.abrir_firmado(bytes)?;
    let version = recibido.paquete.version;
    // Una marca dañada no puede impedir para siempre las actualizaciones. Una que no se pudo leer, sí: es pasajero.
    let marca = match almacen.leer_marca()? {
        EstadoMarca::Disponible(m) if verificador.acepta(m.clave, m.version) => Some(m),
        _ => None,
    };
    // El mismo paquete se admite otra vez, aunque haya vencido, por si el archivo guardado se dañó.
    let el_mismo = marca.is_some_and(|m| m.huella == recibido.huella);
    if hoy > recibido.paquete.vence && !el_mismo {
        return Err(ErrorInstalar::Vencido);
    }
    let guardado = almacen
        .leer_paquete()?
        .and_then(|b| verificador.abrir_firmado(&b).ok())
        .filter(|g| g.huella != recibido.huella)
        .map(|g| g.paquete.version);
    let incluido = verificador.incluido().ok().map(|p| p.version);
    let piso = marca.filter(|_| !el_mismo).map(|m| m.version);
    if [guardado, incluido, piso]
        .into_iter()
        .flatten()
        .any(|v| version <= v)
    {
        return Err(ErrorInstalar::VersionAnterior);
    }
    lector.leer(&recibido.paquete)?;
    // Primero el paquete: si se corta entre los dos, su versión ya cuenta aunque falte la marca.
    almacen.guardar_paquete(bytes)?;
    almacen.guardar_marca(Marca {
        version,
        clave: recibido.clave,
        huella: recibido.huella,
    })?;
    Ok(version)
}
