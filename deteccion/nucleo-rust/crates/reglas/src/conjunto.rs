//! Conjunto validado de reglas. Es el adaptador del puerto [`EvaluadorReglas`].

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use aplicacion::EvaluadorReglas;
use dominio::{
    Ambito, Clasificacion, DeteccionSinActivar, Guia, Hallazgo, IdRegla, IdSenal, Lectura, Rasgo,
    ReferenciaRegla, ReglaExcluida, ReglaSinComprobar, ResultadoReglas, SenalSinComprobar, Senales,
};

use crate::error::ErrorRegla;
use crate::evaluacion::{Evidencia, Ternario, evaluar_condicion, reunir};
use crate::limites;
use crate::regla::{Estado, Regla, titulo_valido};

/// A qué compilación de la app se destina un conjunto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Canal {
    /// Laboratorio y desarrollo. Admite reglas experimentales.
    Laboratorio,
    /// Lo que reciben las personas. Solo reglas activas.
    Publicacion,
}

impl Canal {
    /// Nombre estable.
    pub const fn nombre(self) -> &'static str {
        match self {
            Self::Laboratorio => "laboratorio",
            Self::Publicacion => "publicacion",
        }
    }

    /// Busca por nombre exacto.
    pub fn desde_nombre(nombre: &str) -> Option<Self> {
        [Self::Laboratorio, Self::Publicacion]
            .into_iter()
            .find(|c| c.nombre() == nombre)
    }
}

/// Reglas validadas y ordenadas por identificador.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConjuntoReglas {
    version: u64,
    canal: Canal,
    reglas: Vec<Regla>,
    sin_activar: Vec<DeteccionSinActivar>,
}

impl ConjuntoReglas {
    /// Valida cada regla y las relaciones entre ellas. El orden de entrada no influye.
    pub fn nuevo(version: u64, canal: Canal, mut reglas: Vec<Regla>) -> Result<Self, ErrorRegla> {
        if version == 0 || reglas.len() > limites::REGLAS {
            return Err(ErrorRegla::Conjunto);
        }
        for regla in &mut reglas {
            regla.validar()?;
            if canal == Canal::Publicacion && regla.estado == Estado::Experimental {
                return Err(ErrorRegla::ExperimentalEnPublicacion);
            }
            regla.tecnicas.sort();
            regla.salvo.sort();
            regla.sustituye.sort();
        }
        reglas.sort_by(|a, b| a.id.cmp(&b.id));
        if reglas
            .windows(2)
            .any(|par| matches!(par, [a, b] if a.id == b.id))
        {
            return Err(ErrorRegla::IdRepetido);
        }
        comprobar_sustituciones(&reglas)?;
        Ok(Self {
            version,
            canal,
            reglas,
            sin_activar: Vec::new(),
        })
    }

    /// Declara las detecciones que se dejaron fuera. Solo tiene sentido en publicación y para reglas que no están.
    pub fn declarar_sin_activar(
        mut self,
        mut sin_activar: Vec<DeteccionSinActivar>,
    ) -> Result<Self, ErrorRegla> {
        sin_activar.sort();
        let repetida =
            |par: &[DeteccionSinActivar]| matches!(par, [a, b] if a.regla.id == b.regla.id);
        let invalida = |d: &DeteccionSinActivar| {
            d.regla.version == 0
                || !titulo_valido(&d.titulo)
                || self.reglas.iter().any(|r| r.id == d.regla.id)
        };
        if self.canal != Canal::Publicacion && !sin_activar.is_empty()
            || sin_activar.len() > limites::REGLAS
            || sin_activar.windows(2).any(repetida)
            || sin_activar.iter().any(invalida)
        {
            return Err(ErrorRegla::SinActivar);
        }
        self.sin_activar = sin_activar;
        Ok(self)
    }

    /// Versión del conjunto.
    pub const fn version(&self) -> u64 {
        self.version
    }

    /// Canal del conjunto.
    pub const fn canal(&self) -> Canal {
        self.canal
    }

    /// Reglas ordenadas por identificador.
    pub fn reglas(&self) -> &[Regla] {
        &self.reglas
    }
}

fn comprobar_sustituciones(reglas: &[Regla]) -> Result<(), ErrorRegla> {
    let por_id: BTreeMap<&IdRegla, &Regla> = reglas.iter().map(|r| (&r.id, r)).collect();
    let mut entrantes: BTreeMap<&IdRegla, usize> = por_id.keys().map(|&id| (id, 0)).collect();
    for regla in reglas {
        for destino in &regla.sustituye {
            let mismo_ambito = por_id
                .get(destino)
                .is_some_and(|d| d.ambito() == regla.ambito());
            match entrantes.get_mut(destino) {
                Some(cuenta) if mismo_ambito => *cuenta += 1,
                _ => return Err(ErrorRegla::SustituyeDesconocida),
            }
            if por_id
                .get(destino)
                .is_some_and(|d| !regla.puede_sustituir(d))
            {
                return Err(ErrorRegla::SustitucionInsegura);
            }
        }
    }
    // Orden topológico: si queda alguna regla sin visitar, hay un ciclo.
    let mut libres: Vec<&IdRegla> = entrantes
        .iter()
        .filter(|(_, cuenta)| **cuenta == 0)
        .map(|(&id, _)| id)
        .collect();
    let mut visitadas = 0;
    while let Some(id) = libres.pop() {
        visitadas += 1;
        let Some(regla) = por_id.get(id) else {
            continue;
        };
        for destino in &regla.sustituye {
            if let Some(cuenta) = entrantes.get_mut(destino) {
                *cuenta -= 1;
                if *cuenta == 0 {
                    libres.push(destino);
                }
            }
        }
    }
    if visitadas == reglas.len() {
        Ok(())
    } else {
        Err(ErrorRegla::SustitucionCiclica)
    }
}

impl EvaluadorReglas for ConjuntoReglas {
    fn sin_activar(&self) -> &[DeteccionSinActivar] {
        &self.sin_activar
    }

    fn evaluar(&self, ambito: Ambito, senales: &Senales) -> ResultadoReglas {
        let mut resultado = ResultadoReglas {
            version_reglas: self.version,
            ..ResultadoReglas::default()
        };
        for regla in self.reglas.iter().filter(|r| r.ambito() == ambito) {
            resultado.reglas_evaluadas += 1;
            evaluar_regla(regla, senales, &mut resultado);
        }
        // Una regla que se cumple sustituye a otras aunque ella misma quede sustituida.
        let sustituye: BTreeMap<IdRegla, Vec<IdRegla>> = resultado
            .hallazgos
            .iter()
            .map(|h| (h.regla.id.clone(), h.sustituye.clone()))
            .collect();
        let sustituidas: BTreeSet<&IdRegla> = sustituye.values().flatten().collect();
        resultado
            .hallazgos
            .retain(|h| !sustituidas.contains(&h.regla.id));
        for hallazgo in &mut resultado.hallazgos {
            hallazgo.sustituye = ocultas(&hallazgo.regla.id, &sustituye);
        }
        resultado.hallazgos.sort_by(|a, b| {
            let clave = |h: &Hallazgo| (Reverse(h.gravedad), Reverse(h.confianza));
            clave(a).cmp(&clave(b)).then_with(|| a.regla.cmp(&b.regla))
        });
        resultado
    }
}

/// Reglas cumplidas que quedan detrás de `id`, siguiendo la cadena de sustituciones.
fn ocultas(id: &IdRegla, sustituye: &BTreeMap<IdRegla, Vec<IdRegla>>) -> Vec<IdRegla> {
    let mut vistas = BTreeSet::new();
    let mut pendientes = vec![id];
    while let Some(actual) = pendientes.pop() {
        for destino in sustituye.get(actual).into_iter().flatten() {
            if sustituye.contains_key(destino) && vistas.insert(destino.clone()) {
                pendientes.push(destino);
            }
        }
    }
    vistas.into_iter().collect()
}

fn evaluar_regla(regla: &Regla, senales: &Senales, resultado: &mut ResultadoReglas) {
    let estado = evaluar_condicion(&regla.condicion, senales);
    if estado == Ternario::Falso {
        return;
    }
    let referencia = ReferenciaRegla {
        id: regla.id.clone(),
        version: regla.version,
    };
    let exclusiones: Vec<_> = regla
        .salvo
        .iter()
        .copied()
        .filter(|&id| senales.valor(id) == Lectura::Presente(()))
        .collect();
    if !exclusiones.is_empty() {
        resultado.excluidas.push(ReglaExcluida {
            regla: referencia,
            por: exclusiones,
        });
        return;
    }
    let mut evidencia = Evidencia::default();
    reunir(&regla.condicion, senales, &mut evidencia);
    // Una exclusión sin comprobar no descarta la regla, pero se informa y le impide sustituir a otras: si no,
    // un dato que falta podría ocultar un hallazgo más grave.
    let mut sustituye = regla.sustituye.clone();
    for &id in &regla.salvo {
        if let Lectura::NoComprobable(motivo) = senales.valor(id) {
            sustituye.clear();
            evidencia
                .faltan
                .insert(SenalSinComprobar { senal: id, motivo });
        }
    }
    // Solo una tienda comprobada rebaja la regla, y nunca la descarta. La regla rebajada no oculta a otras.
    const TIENDA: IdSenal = IdSenal::Rasgo(Rasgo::TiendaVerificada);
    let mut guia_sin_rebaja = regla.guia;
    let rebaja = regla
        .tienda_verificada
        .as_ref()
        .filter(|_| match senales.valor(TIENDA) {
            Lectura::Presente(()) => {
                sustituye.clear();
                evidencia.presentes.insert(TIENDA);
                true
            }
            Lectura::NoComprobable(motivo) => {
                evidencia.faltan.insert(SenalSinComprobar {
                    senal: TIENDA,
                    motivo,
                });
                // Con la tienda comprobada, la guía sería la prudente: no saberlo no puede dar una menos prudente.
                guia_sin_rebaja = guia_sin_rebaja.combinar(Guia::Prudente);
                false
            }
            Lectura::Ausente => false,
        });
    let (clasificacion, guia) = match rebaja {
        Some(_) => (Clasificacion::Revisar, Guia::Prudente),
        None => (regla.clasificacion, guia_sin_rebaja),
    };
    let gravedad = rebaja.map_or(regla.gravedad, |r| r.gravedad);
    let experimental = regla.estado == Estado::Experimental;
    let presentes = evidencia.presentes.into_iter().collect();
    let faltan = evidencia.faltan.into_iter().collect();
    if estado == Ternario::Desconocido {
        resultado.sin_comprobar.push(ReglaSinComprobar {
            regla: referencia,
            clasificacion,
            guia,
            gravedad,
            presentes,
            faltan,
            experimental,
            rebajado: rebaja.is_some(),
        });
        return;
    }
    resultado.hallazgos.push(Hallazgo {
        regla: referencia,
        clasificacion,
        gravedad,
        confianza: regla.confianza,
        guia,
        tecnicas: regla.tecnicas.clone(),
        titulo: rebaja.map_or(&regla.titulo, |r| &r.titulo).clone(),
        explicacion: rebaja
            .map_or(&regla.explicacion, |r| &r.explicacion)
            .clone(),
        falsos_positivos: regla.falsos_positivos.clone(),
        causas: presentes,
        sin_comprobar: faltan,
        sustituye,
        experimental,
        rebajado: rebaja.is_some(),
    });
}
