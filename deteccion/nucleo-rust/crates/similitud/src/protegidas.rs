//! La lista de apps protegidas y la comparación con ella.

use std::collections::BTreeSet;
use std::fmt;

use aplicacion::CatalogoIndicadores;
use dominio::{
    Apariencia, Coincidencias, HuellaSha256, Lectura, Motivo, ObservacionApp, Paquete, Valor,
};

use crate::{HuellaDeIcono, Nombre};

/// Máximo de entidades en la lista.
pub const MAXIMO_PROTEGIDAS: usize = 100;

/// Valores de cada clase por entidad.
const MAXIMO_VALORES: usize = 16;

/// Una entidad con todas sus apps. Van juntas para que dos apps del mismo banco no se señalen entre sí.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Protegida {
    /// Nombre de la entidad, para decir a qué se parece.
    pub entidad: String,
    /// Paquetes de sus apps.
    pub paquetes: BTreeSet<Paquete>,
    /// Certificados con los que las firma.
    pub certificados: BTreeSet<HuellaSha256>,
    /// Nombres con los que se ven en el teléfono.
    pub nombres: Vec<Nombre>,
    /// Huellas de sus iconos.
    pub iconos: Vec<HuellaDeIcono>,
}

/// La lista no es válida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorProtegida {
    /// Más de [`MAXIMO_PROTEGIDAS`], o demasiados valores en una.
    Demasiadas,
    /// Falta la entidad, un paquete, un certificado o un nombre.
    Incompleta,
    /// Un paquete está en dos entidades.
    Repetida,
}

impl fmt::Display for ErrorProtegida {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Demasiadas => "la lista de apps protegidas es demasiado grande",
            Self::Incompleta => "a una app protegida le falta un dato",
            Self::Repetida => "un paquete está en dos entidades protegidas",
        })
    }
}

impl std::error::Error for ErrorProtegida {}

/// Lista validada. Vacía mientras no se apruebe ninguna.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Protegidas(Vec<Protegida>);

impl Protegidas {
    /// Valida la lista.
    pub fn nuevas(lista: Vec<Protegida>) -> Result<Self, ErrorProtegida> {
        let mut vistos = BTreeSet::new();
        if lista.len() > MAXIMO_PROTEGIDAS {
            return Err(ErrorProtegida::Demasiadas);
        }
        for p in &lista {
            let cuantos = [p.paquetes.len(), p.certificados.len(), p.nombres.len()];
            // Sin certificado no se podría reconocer a la original.
            if p.entidad.trim().is_empty() || cuantos.contains(&0) {
                return Err(ErrorProtegida::Incompleta);
            }
            if cuantos
                .iter()
                .chain([&p.iconos.len()])
                .any(|n| *n > MAXIMO_VALORES)
            {
                return Err(ErrorProtegida::Demasiadas);
            }
            if !p.paquetes.iter().all(|paquete| vistos.insert(paquete)) {
                return Err(ErrorProtegida::Repetida);
            }
        }
        Ok(Self(lista))
    }

    /// No hay con qué comparar.
    pub fn vacia(&self) -> bool {
        self.0.is_empty()
    }

    /// La firma alguna entidad de la lista. Cualquiera de sus apps queda fuera frente a toda la lista, esté o no en ella.
    fn es_de_la_lista(&self, app: &ObservacionApp) -> Valor {
        match &app.certificados_sha256 {
            Lectura::Presente(suyos) => {
                let conocido = |p: &Protegida| !p.certificados.is_disjoint(suyos);
                if self.0.iter().any(conocido) {
                    Lectura::Presente(())
                } else {
                    Lectura::Ausente
                }
            }
            Lectura::Ausente => Lectura::NoComprobable(Motivo::NoInformada),
            Lectura::NoComprobable(motivo) => Lectura::NoComprobable(*motivo),
        }
    }

    fn comparar(&self, app: &ObservacionApp) -> Apariencia {
        const NADA: Apariencia = Apariencia {
            nombre: Lectura::Ausente,
            icono: Lectura::Ausente,
            paquete: Lectura::Ausente,
        };
        if self.vacia() {
            return Apariencia::SIN_LISTA;
        }
        let firma = self.es_de_la_lista(app);
        if firma == Lectura::Presente(()) {
            return NADA;
        }
        // Con la firma ilegible puede ser la original: lo que coincida queda en duda.
        let si_coincide = |coincide: bool| match (coincide, firma) {
            (false, _) => Lectura::Ausente,
            (true, Lectura::NoComprobable(motivo)) => Lectura::NoComprobable(motivo),
            (true, _) => Lectura::Presente(()),
        };
        let nombres = Nombres::de(app);
        let icono = &app.visible.icono;
        let huella = icono.dato().and_then(HuellaDeIcono::nueva);
        Apariencia {
            nombre: match nombres.falta {
                Some(motivo) if !self.0.iter().any(|p| nombres.imitan(p)) => {
                    Lectura::NoComprobable(motivo)
                }
                _ => si_coincide(self.0.iter().any(|p| nombres.imitan(p))),
            },
            icono: match icono {
                Lectura::Presente(_) => si_coincide(self.0.iter().any(|p| icono_de(p, huella))),
                Lectura::Ausente => Lectura::Ausente,
                Lectura::NoComprobable(motivo) => Lectura::NoComprobable(*motivo),
            },
            paquete: si_coincide(self.0.iter().any(|p| p.paquetes.contains(&app.paquete))),
        }
    }

    /// La entidad a la que se parece en al menos dos cosas.
    fn parecida(&self, app: &ObservacionApp) -> Option<&str> {
        if self.es_de_la_lista(app) != Lectura::Ausente {
            return None;
        }
        let nombres = Nombres::de(app);
        let huella = app.visible.icono.dato().and_then(HuellaDeIcono::nueva);
        let parecidos = |p: &&Protegida| {
            let en = [
                nombres.imitan(p),
                icono_de(p, huella),
                p.paquetes.contains(&app.paquete),
            ];
            en.iter().filter(|si| **si).count() >= 2
        };
        self.0.iter().find(parecidos).map(|p| p.entidad.as_str())
    }
}

fn icono_de(protegida: &Protegida, huella: Option<HuellaDeIcono>) -> bool {
    huella.is_some_and(|h| protegida.iconos.iter().any(|i| i.se_parece(h)))
}

/// El nombre de la app y el del lanzador. Pueden ser distintos a propósito: se miran los dos.
struct Nombres {
    leidos: Vec<Nombre>,
    falta: Option<Motivo>,
}

impl Nombres {
    fn de(app: &ObservacionApp) -> Self {
        let mut nombres = Self {
            leidos: Vec::new(),
            falta: None,
        };
        for lectura in [&app.etiqueta, &app.visible.nombre] {
            match lectura {
                Lectura::Presente(texto) => nombres.leidos.extend(Nombre::nuevo(texto)),
                Lectura::Ausente => {}
                Lectura::NoComprobable(motivo) => nombres.falta = Some(*motivo),
            }
        }
        nombres
    }

    fn imitan(&self, protegida: &Protegida) -> bool {
        let de_ella = |n: &Nombre| protegida.nombres.iter().any(|p| n.imita(p));
        self.leidos.iter().any(de_ella)
    }
}

/// Un catálogo de indicadores que además compara la apariencia. Con la lista vacía es el mismo.
#[derive(Debug, Clone)]
pub struct ConApariencia<I> {
    /// El catálogo.
    pub indicadores: I,
    /// La lista.
    pub protegidas: Protegidas,
}

impl<I: CatalogoIndicadores> CatalogoIndicadores for ConApariencia<I> {
    fn version(&self) -> u64 {
        self.indicadores.version()
    }

    fn comparar(&self, app: &ObservacionApp) -> Coincidencias {
        Coincidencias {
            apariencia: self.protegidas.comparar(app),
            ..self.indicadores.comparar(app)
        }
    }

    fn es_certificado_publico(&self, huella: &HuellaSha256) -> bool {
        self.indicadores.es_certificado_publico(huella)
    }

    fn parecida(&self, app: &ObservacionApp) -> Option<String> {
        self.protegidas.parecida(app).map(str::to_owned)
    }
}
