//! Conjunto validado de reglas. Es el adaptador del puerto [`EvaluadorReglas`].

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use aplicacion::EvaluadorReglas;
use dominio::{
    Ambito, Hallazgo, IdRegla, Lectura, ReferenciaRegla, ReglaExcluida, ReglaSinComprobar,
    ResultadoReglas, SenalSinComprobar, Senales,
};

use crate::error::ErrorRegla;
use crate::evaluacion::{Evidencia, Ternario, evaluar_condicion, reunir};
use crate::limites;
use crate::regla::Regla;

/// Reglas validadas y ordenadas por identificador.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConjuntoReglas {
    version: u64,
    reglas: Vec<Regla>,
}

impl ConjuntoReglas {
    /// Valida cada regla y las relaciones entre ellas. El orden de entrada no influye.
    pub fn nuevo(version: u64, mut reglas: Vec<Regla>) -> Result<Self, ErrorRegla> {
        if version == 0 || reglas.len() > limites::REGLAS {
            return Err(ErrorRegla::Conjunto);
        }
        for regla in &mut reglas {
            regla.validar()?;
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
        Ok(Self { version, reglas })
    }

    /// Versión del conjunto.
    pub const fn version(&self) -> u64 {
        self.version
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
    let presentes = evidencia.presentes.into_iter().collect();
    let faltan = evidencia.faltan.into_iter().collect();
    if estado == Ternario::Desconocido {
        resultado.sin_comprobar.push(ReglaSinComprobar {
            regla: referencia,
            clasificacion: regla.clasificacion,
            guia: regla.guia,
            gravedad: regla.gravedad,
            presentes,
            faltan,
        });
        return;
    }
    resultado.hallazgos.push(Hallazgo {
        regla: referencia,
        clasificacion: regla.clasificacion,
        gravedad: regla.gravedad,
        confianza: regla.confianza,
        guia: regla.guia,
        tecnicas: regla.tecnicas.clone(),
        titulo: regla.titulo.clone(),
        explicacion: regla.explicacion.clone(),
        falsos_positivos: regla.falsos_positivos.clone(),
        causas: presentes,
        sin_comprobar: faltan,
        sustituye,
    });
}
