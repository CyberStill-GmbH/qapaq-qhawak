//! Cadenas: lectura, escritura y validación. Se repite en el teléfono, como la de las reglas.

use std::collections::BTreeSet;

use dominio::{Cadena, Etapa, EtapaCadena, Hecho, IdCadena, IdRegla, Pista};
use serde::{Deserialize, Serialize};

use crate::error::ErrorRegla;
use crate::limites;
use crate::regla::Estado;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CitaTexto {
    pista: String,
    tecnica: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EtapaTexto {
    etapa: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    obligatoria: bool,
    /// Hace falta al menos una pista de cada lista.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    exige: Vec<Vec<String>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    citas: Vec<CitaTexto>,
}

/// Textos para el equipo. Solo existen en los YAML.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DocumentacionTexto {
    pub(crate) nombre: String,
    pub(crate) resumen: String,
    pub(crate) se_corta: String,
    pub(crate) no_ve: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CadenaTexto {
    pub(crate) id: String,
    version: u32,
    estado: String,
    etapas: Vec<EtapaTexto>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    orden: Vec<[String; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) documentacion: Option<DocumentacionTexto>,
}

impl CadenaTexto {
    pub(crate) fn convertir(self) -> Result<Cadena, ErrorRegla> {
        let campo = ErrorRegla::Campo;
        let pista = |t: &String| Pista::desde_nombre(t).ok_or(ErrorRegla::SenalDesconocida);
        let hecho = |t: &String| Hecho::desde_nombre(t).ok_or(campo("orden"));
        let etapa = |e: EtapaTexto| {
            Ok(EtapaCadena {
                etapa: Etapa::desde_nombre(&e.etapa).ok_or(campo("etapa"))?,
                obligatoria: e.obligatoria,
                exige: (e.exige.iter())
                    .map(|grupo| grupo.iter().map(pista).collect())
                    .collect::<Result<_, ErrorRegla>>()?,
                citas: (e.citas.into_iter())
                    .map(|c| Ok((pista(&c.pista)?, c.tecnica)))
                    .collect::<Result<_, ErrorRegla>>()?,
            })
        };
        let cadena = Cadena {
            id: IdCadena::nuevo(&self.id).map_err(|_| campo("id"))?,
            version: self.version,
            experimental: Estado::desde_nombre(&self.estado).ok_or(campo("estado"))?
                == Estado::Experimental,
            etapas: (self.etapas.into_iter())
                .map(etapa)
                .collect::<Result<_, ErrorRegla>>()?,
            orden: (self.orden.iter())
                .map(|[a, b]| Ok((hecho(a)?, hecho(b)?)))
                .collect::<Result<_, ErrorRegla>>()?,
        };
        validar(&cadena)?;
        Ok(cadena)
    }
}

impl From<&Cadena> for CadenaTexto {
    fn from(c: &Cadena) -> Self {
        let estado = if c.experimental {
            Estado::Experimental
        } else {
            Estado::Activa
        };
        Self {
            id: c.id.texto().to_owned(),
            version: c.version,
            estado: estado.nombre().to_owned(),
            etapas: (c.etapas.iter())
                .map(|e| EtapaTexto {
                    etapa: e.etapa.nombre().to_owned(),
                    obligatoria: e.obligatoria,
                    exige: (e.exige.iter())
                        .map(|g| g.iter().map(Pista::nombre).collect())
                        .collect(),
                    citas: (e.citas.iter())
                        .map(|(p, t)| CitaTexto {
                            pista: p.nombre(),
                            tecnica: t.clone(),
                        })
                        .collect(),
                })
                .collect(),
            orden: (c.orden.iter())
                .map(|(a, b)| [a.nombre().to_owned(), b.nombre().to_owned()])
                .collect(),
            documentacion: None,
        }
    }
}

/// Reglas que nombra una cadena.
pub(crate) fn reglas_de(cadena: &Cadena) -> impl Iterator<Item = &IdRegla> {
    let pistas = cadena.etapas.iter().flat_map(|e| e.exige.iter().flatten());
    pistas.filter_map(|p| match p {
        Pista::Regla(id) => Some(id),
        _ => None,
    })
}

fn validar(cadena: &Cadena) -> Result<(), ErrorRegla> {
    if cadena.version == 0 {
        return Err(ErrorRegla::Campo("version"));
    }
    // En el orden de `Etapa`, sin repetir: así hay una sola forma de escribirla.
    let en_orden = |par: &[EtapaCadena]| matches!(par, [a, b] if a.etapa < b.etapa);
    if cadena.etapas.is_empty() || !cadena.etapas.windows(2).all(en_orden) {
        return Err(ErrorRegla::Campo("etapa"));
    }
    if cadena.orden.len() > limites::LISTA || cadena.orden.iter().any(|(a, b)| a == b) {
        return Err(ErrorRegla::Campo("orden"));
    }
    for etapa in &cadena.etapas {
        let sin_ver = etapa.exige.is_empty();
        // El engaño no se puede ver; todo lo demás dice qué mira.
        if sin_ver != (etapa.etapa == Etapa::Engano) || sin_ver && etapa.obligatoria {
            return Err(ErrorRegla::Campo("exige"));
        }
        let pistas: Vec<_> = etapa.exige.iter().flatten().collect();
        let distintas: BTreeSet<_> = pistas.iter().collect();
        if pistas.len() > limites::LISTA
            || etapa.exige.iter().any(Vec::is_empty)
            || distintas.len() != pistas.len()
        {
            return Err(ErrorRegla::Campo("exige"));
        }
        let figura = |(p, t): &(Pista, String)| p.tecnicas().contains(&t.as_str());
        let distintas: BTreeSet<_> = etapa.citas.iter().collect();
        if sin_ver && !etapa.citas.is_empty()
            || distintas.len() != etapa.citas.len()
            || !etapa.citas.iter().all(figura)
        {
            return Err(ErrorRegla::Campo("citas"));
        }
    }
    // Una cadena explica reglas: sin una obligatoria, sería otra forma de regla sin medir.
    let de_reglas = |g: &Vec<Pista>| g.iter().all(|p| matches!(p, Pista::Regla(_)));
    if !(cadena.etapas.iter()).any(|e| e.obligatoria && e.exige.iter().any(de_reglas)) {
        return Err(ErrorRegla::CadenaSinRegla);
    }
    Ok(())
}
