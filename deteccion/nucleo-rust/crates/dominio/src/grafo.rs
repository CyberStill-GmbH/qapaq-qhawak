//! Cómo se relaciona lo encontrado. Los tipos; quien lo construye implementa el puerto `Correlador`.

use std::collections::{BTreeMap, BTreeSet};

use crate::catalogo::enumeracion;
use crate::{Capacidad, Fecha, Historias, HuellaSha256, Motivo, Paquete, Rasgo, TipoIncrustado};

enumeracion! {
    /// Si quien instaló la app sigue en el teléfono.
    EstadoInstalador {
        Presente => "presente", "Sigue instalada";
        Retirado => "retirado", "Ya no está instalada";
        SinConfirmar => "sin_confirmar", "No se pudo confirmar si sigue instalada";
    }
}

enumeracion! {
    /// Qué es quien instaló la app.
    ClaseInstalador {
        InstaladorDeAndroid => "instalador_de_android", "Se instaló o actualizó a mano o con el instalador de Android";
        GooglePlay => "google_play", "La instaló o actualizó Google Play";
        TiendaVerificada => "tienda_verificada", "La instaló o actualizó la tienda del fabricante, verificada";
        DelSistema => "del_sistema", "La instaló o actualizó una app que venía con el teléfono";
        OtraApp => "otra_app", "La instaló o actualizó otra app";
        SinSaber => "sin_saber", "La instaló o actualizó otra app; no se sabe si venía con el teléfono";
    }
}

impl ClaseInstalador {
    /// Instala tantas apps que compartirla no relaciona a dos: ni la tienda que venía con el teléfono.
    pub const fn es_general(self) -> bool {
        matches!(
            self,
            Self::InstaladorDeAndroid
                | Self::GooglePlay
                | Self::TiendaVerificada
                | Self::DelSistema
        )
    }
}

/// Punto del grafo.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Nodo {
    /// App instalada.
    App(Paquete),
    /// Quien instaló o actualizó una app.
    Instalador {
        /// Su nombre.
        paquete: Paquete,
        /// Si sigue instalada.
        estado: EstadoInstalador,
        /// Qué es.
        clase: ClaseInstalador,
    },
    /// Certificado de firma.
    Certificado(HuellaSha256),
    /// Acceso autorizado o en uso de una app.
    Acceso(Paquete, Capacidad),
    /// Cambio de una app desde la revisión de referencia.
    Cambio(Paquete, Rasgo),
    /// Archivo escondido dentro de una app.
    Artefacto(Paquete, HuellaSha256, TipoIncrustado),
}

enumeracion! {
    /// Qué une dos puntos.
    TipoRelacion {
        Instalo => "instalo", "Instaló o actualizó";
        Firmo => "firmo", "Firmó";
        Obtuvo => "obtuvo", "Obtuvo";
        Cambio => "cambio", "Cambió";
        Contiene => "contiene", "Contiene";
        SeParece => "se_parece_a", "Se parece a";
    }
}

enumeracion! {
    /// De dónde sale una relación observada.
    FuenteRelacion {
        Android => "android", "Lo dice Android hoy";
        LineaBase => "linea_base", "Se vio en una revisión anterior";
        Archivo => "archivo", "Está en el archivo de la app";
    }
}

/// Relación observada. Lo deducido va en [`Propuesta`].
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Relacion {
    /// Qué une.
    pub tipo: TipoRelacion,
    /// Desde dónde.
    pub de: Nodo,
    /// Hasta dónde.
    pub a: Nodo,
    /// De dónde sale.
    pub fuente: FuenteRelacion,
    /// Día de la revisión en que se vio.
    pub fecha: Fecha,
}

enumeracion! {
    /// Por qué conviene revisar una app que no tiene hallazgos.
    MotivoPropuesta {
        MismoCertificado => "mismo_certificado", "Tiene la misma firma que otra app con un aviso. Puede ser de la misma empresa o agencia. No significa que sea mala";
        LaInstalo => "la_instalo", "Instaló o actualizó una app con un aviso. No significa que sea mala";
        LaInstaloDelSistema => "la_instalo_del_sistema", "Venía con el teléfono y suele instalar muchas apps. Una de ellas tiene un aviso. No la quites ni la desactives por esto";
    }
}

/// App que conviene revisar por su relación con otra. No es un hallazgo.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Propuesta {
    /// App por revisar.
    pub paquete: Paquete,
    /// Por qué.
    pub motivo: MotivoPropuesta,
    /// App señalada con la que se relaciona.
    pub por: Paquete,
    /// Relaciones de las que se deduce.
    pub de: Vec<Relacion>,
}

/// Relación que no se pudo comprobar.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Hueco {
    /// App.
    pub paquete: Paquete,
    /// Qué relación falta.
    pub relacion: TipoRelacion,
    /// Acceso o cambio concreto, si lo hay.
    pub detalle: Option<&'static str>,
    /// Por qué.
    pub motivo: Motivo,
}

/// Lo encontrado en una revisión, relacionado. No se guarda.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Correlacion {
    /// Puntos.
    pub nodos: BTreeSet<Nodo>,
    /// Uniones.
    pub relaciones: BTreeSet<Relacion>,
    /// Lo que no se pudo comprobar.
    pub sin_comprobar: BTreeSet<Hueco>,
    /// Apps por revisar.
    pub propuestas: BTreeSet<Propuesta>,
    /// Apps que constan como instaladas por sí mismas: es una actualización.
    pub actualizadas_solas: BTreeSet<Paquete>,
    /// Apps con hallazgos, o a pocos saltos de una, con esos saltos. Cero si tiene hallazgos.
    pub cercania: BTreeMap<Paquete, u8>,
    /// No cupo todo.
    pub recortado: bool,
    /// Hallazgos que cuentan lo mismo. `None` si no hay cadenas activas.
    pub historias: Option<Historias>,
}

impl Correlacion {
    /// Solo lo unido a un hallazgo: es lo único que sale en el informe.
    #[must_use]
    pub fn minima(&self) -> Self {
        let senalada = |p: &Paquete| self.cercania.get(p) == Some(&0);
        let suya = |n: &Nodo| match n {
            Nodo::App(p)
            | Nodo::Acceso(p, _)
            | Nodo::Cambio(p, _)
            | Nodo::Artefacto(p, ..)
            | Nodo::Instalador { paquete: p, .. } => senalada(p),
            Nodo::Certificado(_) => false,
        };
        // Lo que une a otras con una señalada: quien la instaló y quien la firmó.
        let puentes: BTreeSet<&Nodo> = self
            .relaciones
            .iter()
            .filter(|r| suya(&r.a))
            .map(|r| &r.de)
            .filter(|n| !matches!(n, Nodo::Instalador { clase, .. } if clase.es_general()))
            .collect();
        let cercana = |n: &Nodo| match n {
            Nodo::App(p) => self.cercania.contains_key(p),
            Nodo::Instalador { .. } => puentes.contains(n),
            _ => false,
        };
        let relaciones: BTreeSet<_> = self
            .relaciones
            .iter()
            .filter(|r| suya(&r.de) || suya(&r.a) || puentes.contains(&r.de) && cercana(&r.a))
            .cloned()
            .collect();
        let nodos = relaciones
            .iter()
            .flat_map(|r| [&r.de, &r.a])
            .cloned()
            .collect();
        Self {
            nodos,
            relaciones,
            sin_comprobar: (self.sin_comprobar.iter())
                .filter(|h| senalada(&h.paquete))
                .cloned()
                .collect(),
            propuestas: self.propuestas.clone(),
            actualizadas_solas: (self.actualizadas_solas.iter())
                .filter(|p| senalada(p))
                .cloned()
                .collect(),
            cercania: self.cercania.clone(),
            recortado: self.recortado,
            historias: self.historias.clone(),
        }
    }
}
