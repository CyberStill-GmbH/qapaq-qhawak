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

    /// La firma alguna entidad de la lista, hoy o antes de un cambio de clave que Android comprobó. Cualquiera de sus apps
    /// queda fuera frente a toda la lista, esté o no en ella.
    fn es_de_la_lista(&self, app: &ObservacionApp) -> Valor {
        let mut duda = None;
        for (certificados, si_falta) in [
            (&app.certificados_sha256, Some(Motivo::NoInformada)),
            (&app.certificados_anteriores, None),
        ] {
            match certificados {
                Lectura::Presente(suyos) => {
                    if (self.0.iter()).any(|p| !p.certificados.is_disjoint(suyos)) {
                        return Lectura::Presente(());
                    }
                }
                Lectura::Ausente => duda = duda.or(si_falta),
                Lectura::NoComprobable(motivo) => duda = duda.or(Some(*motivo)),
            }
        }
        duda.map_or(Lectura::Ausente, Lectura::NoComprobable)
    }

    /// La entidad con la que más coincide, y en qué. Las tres cosas se miran en la misma: el nombre de un banco y el icono
    /// de otro no son una imitación de ninguno.
    fn mas_parecida(&self, vista: &Vista<'_>) -> Option<(&Protegida, [bool; 3])> {
        let mut mejor = None;
        for p in &self.0 {
            let en = [
                vista.nombre_de(p),
                vista.icono_de(p),
                p.paquetes.contains(vista.paquete),
            ];
            let cuantas = en.iter().filter(|si| **si).count();
            if cuantas > mejor.map_or(0, |(_, _, n)| n) {
                mejor = Some((p, en, cuantas));
            }
        }
        mejor.map(|(p, en, _)| (p, en))
    }

    fn comparar(&self, app: &ObservacionApp) -> Apariencia {
        if self.vacia() {
            return Apariencia::SIN_LISTA;
        }
        let firma = self.es_de_la_lista(app);
        let vista = Vista::de(app);
        let en = self.mas_parecida(&vista).map_or([false; 3], |(_, en)| en);
        // Con la firma ilegible puede ser la original: lo que coincida queda en duda.
        let valor = |coincide: bool, falta: Option<Motivo>| match (firma, coincide, falta) {
            (Lectura::Presente(()), ..) | (_, false, None) => Lectura::Ausente,
            (Lectura::NoComprobable(motivo), true, _) | (_, false, Some(motivo)) => {
                Lectura::NoComprobable(motivo)
            }
            (_, true, _) => Lectura::Presente(()),
        };
        let [nombre, icono, paquete] = en;
        Apariencia {
            nombre: valor(nombre, vista.falta_nombre),
            icono: valor(icono, vista.falta_icono),
            paquete: valor(paquete, None),
        }
    }

    /// La entidad a la que se parece en al menos dos cosas.
    fn parecida(&self, app: &ObservacionApp) -> Option<&str> {
        if self.es_de_la_lista(app) != Lectura::Ausente {
            return None;
        }
        let (entidad, en) = self.mas_parecida(&Vista::de(app))?;
        (en.iter().filter(|si| **si).count() >= 2).then_some(entidad.entidad.as_str())
    }
}

/// Lo que ve la persona. El nombre de la app y el del lanzador pueden ser distintos a propósito: se miran los dos.
struct Vista<'a> {
    paquete: &'a Paquete,
    nombres: Vec<Nombre>,
    falta_nombre: Option<Motivo>,
    icono: Option<HuellaDeIcono>,
    falta_icono: Option<Motivo>,
}

impl<'a> Vista<'a> {
    fn de(app: &'a ObservacionApp) -> Self {
        let mut vista = Self {
            paquete: &app.paquete,
            nombres: Vec::new(),
            falta_nombre: None,
            icono: app.visible.icono.dato().and_then(HuellaDeIcono::nueva),
            falta_icono: None,
        };
        for lectura in [&app.etiqueta, &app.visible.nombre] {
            match lectura {
                Lectura::Presente(texto) => {
                    let leidos = Nombre::leidos(texto);
                    // Hay algo escrito y no se sabe qué lee la persona.
                    if leidos.is_empty() && !texto.trim().is_empty() {
                        vista.falta_nombre = Some(Motivo::ErrorLectura);
                    }
                    vista.nombres.extend(leidos);
                }
                Lectura::Ausente => {}
                Lectura::NoComprobable(motivo) => vista.falta_nombre = Some(*motivo),
            }
        }
        if let Lectura::NoComprobable(motivo) = app.visible.icono {
            vista.falta_icono = Some(motivo);
        }
        vista
    }

    fn nombre_de(&self, protegida: &Protegida) -> bool {
        let de_ella = |n: &Nombre| protegida.nombres.iter().any(|p| n.imita(p));
        self.nombres.iter().any(de_ella)
    }

    fn icono_de(&self, protegida: &Protegida) -> bool {
        (self.icono).is_some_and(|h| protegida.iconos.iter().any(|i| i.se_parece(h)))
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
