//! Paquete compilado: JSON con una única representación posible para cada conjunto de reglas.

use aplicacion::EvaluadorReglas;
use dominio::{
    Clasificacion, Confianza, DeteccionSinActivar, Gravedad, Guia, IdRegla, IdSenal,
    ReferenciaRegla,
};
use serde::{Deserialize, Serialize};

use crate::cadena::CadenaTexto;
use crate::conjunto::{Canal, ConjuntoReglas};
use crate::error::{ErrorPaquete, ErrorRegla};
use crate::limites;
use crate::regla::{Condicion, Estado, Rebaja, Regla, Variante};

/// Versión del formato compilado.
pub const FORMATO: u64 = 4;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AlMenosTexto {
    cantidad: usize,
    de: Vec<CondicionTexto>,
}

/// Exactamente uno de los campos. Se usa igual en YAML y en JSON.
#[derive(Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub(crate) struct CondicionTexto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    senal: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    todas: Option<Vec<CondicionTexto>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    alguna: Option<Vec<CondicionTexto>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    al_menos: Option<AlMenosTexto>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SenalPrueba {
    pub(crate) senal: String,
    pub(crate) estado: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PruebaTexto {
    pub(crate) nombre: String,
    pub(crate) caso: String,
    pub(crate) senales: Vec<SenalPrueba>,
}

/// Qué debe hacer la regla ante cada app de referencia. Solo existe en los YAML.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EscenariosTexto {
    pub(crate) espia_y_troyano: String,
    pub(crate) tienda_fabricante: String,
    pub(crate) supervision_con_accesos: String,
}

/// Una manera de burlar la regla y qué pasa entonces. Solo existe en los YAML.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EvasionTexto {
    pub(crate) nombre: String,
    pub(crate) senales: Vec<SenalPrueba>,
    pub(crate) resultado: String,
    /// Otras reglas que se cumplen con las mismas señales.
    #[serde(default)]
    pub(crate) la_ve: Vec<String>,
    /// De dónde sale que Android daría esas señales.
    pub(crate) comprobada: String,
    pub(crate) nota: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RebajaTexto {
    titulo: String,
    explicacion: String,
    gravedad: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct VarianteTexto {
    senal: String,
    titulo: String,
    explicacion: String,
    gravedad: String,
    guia: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReglaTexto {
    pub(crate) id: String,
    version: u32,
    estado: String,
    titulo: String,
    clasificacion: String,
    gravedad: String,
    confianza: String,
    guia: String,
    #[serde(default)]
    tecnicas: Vec<String>,
    explicacion: String,
    falsos_positivos: Vec<String>,
    condicion: CondicionTexto,
    #[serde(default)]
    salvo: Vec<String>,
    #[serde(default)]
    sustituye: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tienda_verificada: Option<RebajaTexto>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    variante: Option<VarianteTexto>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) pruebas: Option<Vec<PruebaTexto>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) escenarios: Option<EscenariosTexto>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) evasiones: Option<Vec<EvasionTexto>>,
}

#[derive(Deserialize)]
struct Cabecera {
    formato: u64,
}

/// Regla que se dejó fuera. No incluye su condición.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SinActivarTexto {
    id: String,
    version: u32,
    titulo: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PaqueteTexto {
    formato: u64,
    version: u64,
    canal: String,
    sin_activar: Vec<SinActivarTexto>,
    reglas: Vec<ReglaTexto>,
    /// Falta si no hay ninguna.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    cadenas: Vec<CadenaTexto>,
}

impl CondicionTexto {
    fn convertir(self) -> Result<Condicion, ErrorRegla> {
        let varias = |partes: Vec<Self>| {
            partes
                .into_iter()
                .map(Self::convertir)
                .collect::<Result<Vec<_>, _>>()
        };
        match (self.senal, self.todas, self.alguna, self.al_menos) {
            (Some(nombre), None, None, None) => senal(&nombre).map(Condicion::Senal),
            (None, Some(partes), None, None) => varias(partes).map(Condicion::Todas),
            (None, None, Some(partes), None) => varias(partes).map(Condicion::Alguna),
            (None, None, None, Some(AlMenosTexto { cantidad, de })) => {
                varias(de).map(|de| Condicion::AlMenos { cantidad, de })
            }
            _ => Err(ErrorRegla::Condicion),
        }
    }
}

impl From<&Condicion> for CondicionTexto {
    fn from(condicion: &Condicion) -> Self {
        let varias = |partes: &[Condicion]| partes.iter().map(Self::from).collect();
        let mut texto = Self::default();
        match condicion {
            Condicion::Senal(id) => texto.senal = Some(id.nombre()),
            Condicion::Todas(partes) => texto.todas = Some(varias(partes)),
            Condicion::Alguna(partes) => texto.alguna = Some(varias(partes)),
            Condicion::AlMenos { cantidad, de } => {
                texto.al_menos = Some(AlMenosTexto {
                    cantidad: *cantidad,
                    de: varias(de),
                });
            }
        }
        texto
    }
}

fn senal(nombre: &str) -> Result<IdSenal, ErrorRegla> {
    IdSenal::desde_nombre(nombre).ok_or(ErrorRegla::SenalDesconocida)
}

fn id(texto: &str) -> Result<IdRegla, ErrorRegla> {
    IdRegla::nuevo(texto).map_err(|_| ErrorRegla::Campo("id"))
}

impl ReglaTexto {
    pub(crate) fn convertir(self) -> Result<Regla, ErrorRegla> {
        let campo = ErrorRegla::Campo;
        Ok(Regla {
            id: id(&self.id)?,
            version: self.version,
            estado: Estado::desde_nombre(&self.estado).ok_or(campo("estado"))?,
            titulo: self.titulo,
            clasificacion: Clasificacion::desde_nombre(&self.clasificacion)
                .ok_or(campo("clasificacion"))?,
            gravedad: Gravedad::desde_nombre(&self.gravedad).ok_or(campo("gravedad"))?,
            confianza: Confianza::desde_nombre(&self.confianza).ok_or(campo("confianza"))?,
            guia: Guia::desde_nombre(&self.guia).ok_or(campo("guia"))?,
            tecnicas: self.tecnicas,
            explicacion: self.explicacion,
            falsos_positivos: self.falsos_positivos,
            condicion: self.condicion.convertir()?,
            salvo: self
                .salvo
                .iter()
                .map(|nombre| senal(nombre))
                .collect::<Result<_, _>>()?,
            sustituye: self
                .sustituye
                .iter()
                .map(|texto| id(texto))
                .collect::<Result<_, _>>()?,
            tienda_verificada: self
                .tienda_verificada
                .map(|r| {
                    Ok(Rebaja {
                        gravedad: Gravedad::desde_nombre(&r.gravedad).ok_or(campo("gravedad"))?,
                        titulo: r.titulo,
                        explicacion: r.explicacion,
                    })
                })
                .transpose()?,
            variante: self
                .variante
                .map(|v| {
                    Ok(Variante {
                        senal: senal(&v.senal)?,
                        gravedad: Gravedad::desde_nombre(&v.gravedad).ok_or(campo("gravedad"))?,
                        guia: Guia::desde_nombre(&v.guia).ok_or(campo("guia"))?,
                        titulo: v.titulo,
                        explicacion: v.explicacion,
                    })
                })
                .transpose()?,
        })
    }
}

impl From<&Regla> for ReglaTexto {
    fn from(r: &Regla) -> Self {
        Self {
            id: r.id.texto().to_owned(),
            version: r.version,
            estado: r.estado.nombre().to_owned(),
            titulo: r.titulo.clone(),
            clasificacion: r.clasificacion.nombre().to_owned(),
            gravedad: r.gravedad.nombre().to_owned(),
            confianza: r.confianza.nombre().to_owned(),
            guia: r.guia.nombre().to_owned(),
            tecnicas: r.tecnicas.clone(),
            explicacion: r.explicacion.clone(),
            falsos_positivos: r.falsos_positivos.clone(),
            condicion: CondicionTexto::from(&r.condicion),
            salvo: r.salvo.iter().map(|s| s.nombre()).collect(),
            sustituye: r.sustituye.iter().map(|s| s.texto().to_owned()).collect(),
            tienda_verificada: r.tienda_verificada.as_ref().map(|t| RebajaTexto {
                titulo: t.titulo.clone(),
                explicacion: t.explicacion.clone(),
                gravedad: t.gravedad.nombre().to_owned(),
            }),
            variante: r.variante.as_ref().map(|v| VarianteTexto {
                senal: v.senal.nombre(),
                titulo: v.titulo.clone(),
                explicacion: v.explicacion.clone(),
                gravedad: v.gravedad.nombre().to_owned(),
                guia: v.guia.nombre().to_owned(),
            }),
            pruebas: None,
            escenarios: None,
            evasiones: None,
        }
    }
}

/// Escribe el paquete. El mismo conjunto produce siempre los mismos bytes.
pub fn escribir_paquete(conjunto: &ConjuntoReglas) -> Result<Vec<u8>, ErrorPaquete> {
    let paquete = PaqueteTexto {
        formato: FORMATO,
        version: conjunto.version(),
        canal: conjunto.canal().nombre().to_owned(),
        sin_activar: conjunto
            .sin_activar()
            .iter()
            .map(|d| SinActivarTexto {
                id: d.regla.id.texto().to_owned(),
                version: d.regla.version,
                titulo: d.titulo.clone(),
            })
            .collect(),
        reglas: conjunto.reglas().iter().map(ReglaTexto::from).collect(),
        cadenas: conjunto.cadenas().iter().map(CadenaTexto::from).collect(),
    };
    let mut bytes = serde_json::to_vec(&paquete).map_err(|_| ErrorPaquete::Escritura)?;
    bytes.push(b'\n');
    if bytes.len() > limites::PAQUETE_BYTES {
        return Err(ErrorPaquete::DemasiadoGrande);
    }
    Ok(bytes)
}

/// Lee un paquete sin confiar en que lo produjo el compilador: repite todas las validaciones. `canal` es el de la
/// app que lo carga: un paquete de laboratorio no entra en una publicada.
///
/// Comprueba la forma, no el origen: la app debe usar `motor::abrir`.
pub fn leer_paquete(bytes: &[u8], canal: Canal) -> Result<ConjuntoReglas, ErrorPaquete> {
    if bytes.len() > limites::PAQUETE_BYTES {
        return Err(ErrorPaquete::DemasiadoGrande);
    }
    let cabecera: Cabecera = serde_json::from_slice(bytes).map_err(|_| ErrorPaquete::Estructura)?;
    if cabecera.formato != FORMATO {
        return Err(ErrorPaquete::FormatoDesconocido(cabecera.formato));
    }
    let paquete: PaqueteTexto =
        serde_json::from_slice(bytes).map_err(|_| ErrorPaquete::Estructura)?;
    if paquete.canal != canal.nombre() {
        return Err(ErrorPaquete::CanalDistinto);
    }
    if paquete.reglas.len().max(paquete.sin_activar.len()) > limites::REGLAS {
        return Err(ErrorRegla::Conjunto.into());
    }
    if paquete
        .reglas
        .iter()
        .any(|r| r.pruebas.is_some() || r.escenarios.is_some() || r.evasiones.is_some())
        || paquete.cadenas.iter().any(|c| c.documentacion.is_some())
    {
        return Err(ErrorPaquete::ConPruebas);
    }
    let reglas = paquete
        .reglas
        .into_iter()
        .map(ReglaTexto::convertir)
        .collect::<Result<Vec<_>, _>>()?;
    let sin_activar = paquete
        .sin_activar
        .into_iter()
        .map(|d| {
            Ok(DeteccionSinActivar {
                regla: ReferenciaRegla {
                    id: id(&d.id)?,
                    version: d.version,
                },
                titulo: d.titulo,
            })
        })
        .collect::<Result<Vec<_>, ErrorRegla>>()?;
    if paquete.cadenas.len() > limites::CADENAS {
        return Err(ErrorRegla::Conjunto.into());
    }
    let cadenas = (paquete.cadenas.into_iter())
        .map(CadenaTexto::convertir)
        .collect::<Result<Vec<_>, _>>()?;
    let conjunto = ConjuntoReglas::nuevo(paquete.version, canal, reglas)?
        .declarar_sin_activar(sin_activar)?
        .con_cadenas(cadenas)?;
    if escribir_paquete(&conjunto)? != bytes {
        return Err(ErrorPaquete::NoCanonico);
    }
    Ok(conjunto)
}
