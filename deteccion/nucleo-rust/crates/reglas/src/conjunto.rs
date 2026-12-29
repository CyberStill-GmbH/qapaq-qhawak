//! Conjunto validado de reglas. Es el adaptador del puerto [`EvaluadorReglas`].

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use aplicacion::EvaluadorReglas;
use dominio::{
    Ambito, Cadena, Clasificacion, DeteccionSinActivar, Guia, Hallazgo, IdRegla, IdSenal, Lectura,
    Rasgo, ReferenciaRegla, ReglaExcluida, ReglaSinComprobar, ResultadoReglas, SenalSinComprobar,
    Senales,
};

use crate::cadena::reglas_de;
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
    cadenas: Vec<Cadena>,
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
            cadenas: Vec::new(),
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

    /// Añade las cadenas. Cada regla que nombran debe estar en el conjunto o declarada sin activar.
    pub fn con_cadenas(mut self, mut cadenas: Vec<Cadena>) -> Result<Self, ErrorRegla> {
        cadenas.sort_by(|a, b| a.id.cmp(&b.id));
        if cadenas.len() > limites::CADENAS {
            return Err(ErrorRegla::Conjunto);
        }
        if cadenas
            .windows(2)
            .any(|par| matches!(par, [a, b] if a.id == b.id))
        {
            return Err(ErrorRegla::IdRepetido);
        }
        if self.canal == Canal::Publicacion && cadenas.iter().any(|c| c.experimental) {
            return Err(ErrorRegla::ExperimentalEnPublicacion);
        }
        let existe = |id: &IdRegla| {
            self.reglas.iter().any(|r| r.id == *id)
                || self.sin_activar.iter().any(|d| d.regla.id == *id)
        };
        if !cadenas.iter().flat_map(reglas_de).all(existe) {
            return Err(ErrorRegla::CadenaDesconocida);
        }
        self.cadenas = cadenas;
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

    fn cadenas(&self) -> &[Cadena] {
        &self.cadenas
    }

    fn evaluar(&self, ambito: Ambito, senales: &Senales) -> ResultadoReglas {
        let mut resultado = ResultadoReglas {
            version_reglas: self.version,
            ..ResultadoReglas::default()
        };
        let mut debiles = BTreeSet::new();
        for regla in self.reglas.iter().filter(|r| r.ambito() == ambito) {
            resultado.reglas_evaluadas += 1;
            if evaluar_regla(regla, senales, &mut resultado) {
                debiles.insert(regla.id.clone());
            }
        }
        sustituir(&mut resultado.hallazgos, &debiles);
        resultado.hallazgos.sort_by(|a, b| {
            let clave = |h: &Hallazgo| (Reverse(h.gravedad), Reverse(h.confianza));
            clave(a).cmp(&clave(b)).then_with(|| a.regla.cmp(&b.regla))
        });
        resultado
    }
}

/// Quita los hallazgos sustituidos y pasa sus evidencias al que los sustituye. `debiles` son las reglas rebajadas o con una
/// exclusión sin comprobar: solo ocultan una simple «por revisar».
fn sustituir(hallazgos: &mut Vec<Hallazgo>, debiles: &BTreeSet<IdRegla>) {
    let por_id: BTreeMap<IdRegla, Hallazgo> = hallazgos
        .iter()
        .map(|h| (h.regla.id.clone(), h.clone()))
        .collect();
    // Se mira lo que de verdad verá la persona, que puede estar rebajado o ser una variante.
    let puede = |h: &Hallazgo, otro: &Hallazgo| {
        h.gravedad >= otro.gravedad
            && h.guia.combinar(otro.guia) == h.guia
            && (!debiles.contains(&h.regla.id)
                || otro.clasificacion == Clasificacion::Revisar && !otro.rebajado)
    };
    // Una regla que se cumple sustituye a otras aunque ella misma quede sustituida.
    let sustituye: BTreeMap<IdRegla, Vec<IdRegla>> = por_id
        .iter()
        .map(|(id, h)| {
            let destinos = h.sustituye.iter();
            let destinos = destinos.filter(|d| por_id.get(*d).is_some_and(|otro| puede(h, otro)));
            (id.clone(), destinos.cloned().collect())
        })
        .collect();
    let sustituidas: BTreeSet<&IdRegla> = sustituye.values().flatten().collect();
    hallazgos.retain(|h| !sustituidas.contains(&h.regla.id));
    for hallazgo in hallazgos {
        hallazgo.sustituye = ocultas(&hallazgo.regla.id, &sustituye);
        let detras: Vec<_> = hallazgo
            .sustituye
            .iter()
            .filter_map(|id| por_id.get(id))
            .collect();
        hallazgo.causas = unir(&hallazgo.causas, detras.iter().map(|h| &h.causas));
        hallazgo.sin_comprobar = unir(
            &hallazgo.sin_comprobar,
            detras.iter().map(|h| &h.sin_comprobar),
        );
    }
}

fn unir<'a, T: Ord + Copy + 'a>(
    propias: &'a [T],
    otras: impl Iterator<Item = &'a Vec<T>>,
) -> Vec<T> {
    let todas: BTreeSet<T> = propias.iter().chain(otras.flatten()).copied().collect();
    todas.into_iter().collect()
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

/// Devuelve si la regla quedó rebajada o con una exclusión sin comprobar.
fn evaluar_regla(regla: &Regla, senales: &Senales, resultado: &mut ResultadoReglas) -> bool {
    let estado = evaluar_condicion(&regla.condicion, senales);
    if estado == Ternario::Falso {
        return false;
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
        return false;
    }
    let mut evidencia = Evidencia::default();
    reunir(&regla.condicion, senales, &mut evidencia);
    // Una exclusión sin comprobar no descarta la regla, pero se informa y le quita fuerza para sustituir a otras: si no,
    // un dato que falta podría ocultar un hallazgo más grave.
    let mut debil = false;
    for &id in &regla.salvo {
        if let Lectura::NoComprobable(motivo) = senales.valor(id) {
            debil = true;
            evidencia
                .faltan
                .insert(SenalSinComprobar { senal: id, motivo });
        }
    }
    // Solo una tienda comprobada rebaja la regla, y nunca la descarta. La regla rebajada solo oculta las «por revisar».
    const TIENDA: IdSenal = IdSenal::Rasgo(Rasgo::TiendaVerificada);
    let rebaja = regla
        .tienda_verificada
        .as_ref()
        .filter(|_| match senales.valor(TIENDA) {
            Lectura::Presente(()) => {
                debil = true;
                evidencia.presentes.insert(TIENDA);
                true
            }
            Lectura::NoComprobable(motivo) => {
                evidencia.faltan.insert(SenalSinComprobar {
                    senal: TIENDA,
                    motivo,
                });
                // Cuenta como si no hubiera tienda: la duda no baja la gravedad ni quita el consejo de cortar la
                // conexión. Es el caso de Android 10 y anteriores.
                false
            }
            Lectura::Ausente => false,
        });
    let (clasificacion, guia) = match rebaja {
        Some(_) => (Clasificacion::Revisar, Guia::Prudente),
        None => (regla.clasificacion, regla.guia),
    };
    let gravedad = rebaja.map_or(regla.gravedad, |r| r.gravedad);
    // Solo si no se cumple ni podría cumplirse nada más.
    let variante = regla.variante.as_ref().filter(|v| {
        evidencia.faltan.is_empty() && evidencia.presentes.iter().eq(std::iter::once(&v.senal))
    });
    let guia = variante.map_or(guia, |v| v.guia);
    let gravedad = variante.map_or(gravedad, |v| v.gravedad);
    let (titulo, explicacion) = match (rebaja, variante) {
        (Some(r), _) => (&r.titulo, &r.explicacion),
        (None, Some(v)) => (&v.titulo, &v.explicacion),
        (None, None) => (&regla.titulo, &regla.explicacion),
    };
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
        return debil;
    }
    resultado.hallazgos.push(Hallazgo {
        regla: referencia,
        clasificacion,
        gravedad,
        confianza: regla.confianza,
        guia,
        tecnicas: regla.tecnicas.clone(),
        titulo: titulo.clone(),
        explicacion: explicacion.clone(),
        falsos_positivos: regla.falsos_positivos.clone(),
        causas: presentes,
        sin_comprobar: faltan,
        sustituye: regla.sustituye.clone(),
        experimental,
        rebajado: rebaja.is_some(),
    });
    debil
}
