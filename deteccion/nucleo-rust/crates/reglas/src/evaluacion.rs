//! Lógica de tres valores.

use std::collections::BTreeSet;

use dominio::{IdSenal, Lectura, SenalSinComprobar, Senales};

use crate::regla::Condicion;

/// Resultado de una condición.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ternario {
    Verdadero,
    Falso,
    Desconocido,
}

pub(crate) fn evaluar_condicion(condicion: &Condicion, senales: &Senales) -> Ternario {
    let (partes, minimo) = match condicion {
        Condicion::Senal(id) => {
            return match senales.valor(*id) {
                Lectura::Presente(()) => Ternario::Verdadero,
                Lectura::Ausente => Ternario::Falso,
                Lectura::NoComprobable(_) => Ternario::Desconocido,
            };
        }
        Condicion::Todas(partes) => (partes, partes.len()),
        Condicion::Alguna(partes) => (partes, 1),
        Condicion::AlMenos { cantidad, de } => (de, *cantidad),
    };
    let (mut ciertas, mut posibles) = (0, 0);
    for parte in partes {
        match evaluar_condicion(parte, senales) {
            Ternario::Verdadero => {
                ciertas += 1;
                posibles += 1;
            }
            Ternario::Desconocido => posibles += 1,
            Ternario::Falso => {}
        }
    }
    if ciertas >= minimo {
        Ternario::Verdadero
    } else if posibles >= minimo {
        Ternario::Desconocido
    } else {
        Ternario::Falso
    }
}

/// Señales presentes que sostienen la condición y señales que faltan por comprobar.
#[derive(Default)]
pub(crate) struct Evidencia {
    pub(crate) presentes: BTreeSet<IdSenal>,
    pub(crate) faltan: BTreeSet<SenalSinComprobar>,
}

/// Recoge la evidencia. Ignora las ramas falsas: no explican el resultado.
pub(crate) fn reunir(condicion: &Condicion, senales: &Senales, evidencia: &mut Evidencia) {
    if evaluar_condicion(condicion, senales) == Ternario::Falso {
        return;
    }
    match condicion {
        Condicion::Senal(id) => match senales.valor(*id) {
            Lectura::Presente(()) => {
                evidencia.presentes.insert(*id);
            }
            Lectura::NoComprobable(motivo) => {
                evidencia
                    .faltan
                    .insert(SenalSinComprobar { senal: *id, motivo });
            }
            Lectura::Ausente => {}
        },
        Condicion::Todas(partes)
        | Condicion::Alguna(partes)
        | Condicion::AlMenos { de: partes, .. } => {
            for parte in partes {
                reunir(parte, senales, evidencia);
            }
        }
    }
}
