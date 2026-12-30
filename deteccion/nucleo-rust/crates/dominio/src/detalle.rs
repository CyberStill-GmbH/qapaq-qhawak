//! Qué puede hacer cada servicio de accesibilidad y qué tarjetas emula una app. Explica un acceso; las reglas no lo usan.

use std::collections::BTreeSet;

use crate::catalogo::enumeracion;
use crate::{Lectura, Motivo, Paquete, Valor};

enumeracion! {
    /// Lo que Android permite a un servicio de accesibilidad. La app no puede cambiarlo en marcha.
    CapacidadServicio {
        LeerVentana => "leer_ventana", "Ver el contenido de la pantalla y pulsar botones";
        Gestos => "gestos", "Hacer gestos";
        Captura => "captura", "Capturar la pantalla";
        Teclas => "teclas", "Recibir las teclas de un teclado físico";
        ExploracionTactil => "exploracion_tactil", "Cambiar el manejo táctil";
        Ampliacion => "ampliacion", "Ampliar la pantalla";
        Huella => "huella", "Recibir gestos en el lector de huellas";
    }
}

enumeracion! {
    /// Avisos que recibe un servicio de accesibilidad y si actúa como teclado. La app sí puede cambiarlos en marcha.
    EventoServicio {
        Texto => "texto", "Lo que se escribe";
        Escritura => "escritura", "Lee y escribe en el campo de texto, como un teclado";
        Notificacion => "notificacion", "Las notificaciones y los avisos breves";
        Ventana => "ventana", "Qué pantalla se abre o cambia";
        Otros => "otros", "Otros, como pulsaciones y desplazamientos";
    }
}

enumeracion! {
    /// Para qué sirve la tarjeta que emula una app.
    CategoriaNfc {
        Pago => "pago", "La app declara que es para pagar";
        Otros => "otros", "La app declara otros usos, como transporte o acceso. Lo dice ella: no se comprueba";
    }
}

/// De qué apps recibe avisos un servicio.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Objetivo {
    /// De todas.
    Todas,
    /// De una lista.
    Concretas {
        /// Cuántas nombra.
        total: u32,
        /// Cuántas de ellas están instaladas.
        instaladas: Lectura<u32>,
        /// Cuáles. No comprobable si la lista se recortó.
        paquetes: Lectura<BTreeSet<Paquete>>,
    },
}

impl Objetivo {
    /// Cuántas apps de `lista` vigila. Una lista recortada no permite saberlo.
    pub fn cuantas_de(&self, lista: &BTreeSet<Paquete>) -> Lectura<usize> {
        match self {
            Self::Todas => Lectura::Presente(lista.len()),
            Self::Concretas { paquetes, .. } => match paquetes {
                Lectura::Presente(p) => Lectura::Presente(p.intersection(lista).count()),
                Lectura::Ausente => Lectura::Presente(0),
                Lectura::NoComprobable(motivo) => Lectura::NoComprobable(*motivo),
            },
        }
    }
}

/// Configuración de un servicio de accesibilidad.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ConfiguracionServicio {
    /// Qué puede hacer.
    pub capacidades: BTreeSet<CapacidadServicio>,
    /// Qué avisos recibe.
    pub eventos: BTreeSet<EventoServicio>,
    /// De qué apps.
    pub objetivo: Lectura<Objetivo>,
    /// Se declara herramienta de accesibilidad. Lo dice la propia app y no baja ninguna gravedad.
    pub herramienta: Valor,
}

/// Un servicio de accesibilidad, o varios autorizados unidos en un resumen.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ServicioAccesibilidad {
    /// La persona lo autorizó en Ajustes.
    pub autorizado: Valor,
    /// Lo que declara la app.
    pub manifiesto: Lectura<ConfiguracionServicio>,
    /// Lo que usa ahora. `Ausente` si no está en marcha.
    pub enlazada: Lectura<ConfiguracionServicio>,
}

impl ServicioAccesibilidad {
    /// Un servicio del que solo se sabe que existe.
    pub const fn sin_detalle(motivo: Motivo) -> Self {
        Self {
            autorizado: Lectura::NoComprobable(motivo),
            manifiesto: Lectura::NoComprobable(motivo),
            enlazada: Lectura::NoComprobable(motivo),
        }
    }

    /// La configuración en uso no es la que declara.
    pub fn cambio_en_marcha(&self) -> Valor {
        match (&self.manifiesto, &self.enlazada) {
            (_, Lectura::Ausente) => Lectura::Ausente,
            (Lectura::NoComprobable(m), _) | (_, Lectura::NoComprobable(m)) => {
                Lectura::NoComprobable(*m)
            }
            (Lectura::Ausente, _) => Lectura::NoComprobable(Motivo::ErrorLectura),
            (Lectura::Presente(antes), Lectura::Presente(ahora)) => antes.distinta(ahora),
        }
    }
}

impl ConfiguracionServicio {
    fn distinta(&self, otra: &Self) -> Valor {
        if self.capacidades != otra.capacidades || self.eventos != otra.eventos {
            return Lectura::Presente(());
        }
        match (&self.objetivo, &otra.objetivo) {
            (Lectura::Presente(a), Lectura::Presente(b)) => match (a, b) {
                (Objetivo::Todas, Objetivo::Todas) => Lectura::Ausente,
                (
                    Objetivo::Concretas {
                        total, paquetes, ..
                    },
                    Objetivo::Concretas {
                        total: t,
                        paquetes: p,
                        ..
                    },
                ) if total == t => match (paquetes, p) {
                    // Dos listas recortadas del mismo tamaño pueden ser distintas.
                    (Lectura::NoComprobable(m), _) | (_, Lectura::NoComprobable(m)) => {
                        Lectura::NoComprobable(*m)
                    }
                    (a, b) if a == b => Lectura::Ausente,
                    _ => Lectura::Presente(()),
                },
                _ => Lectura::Presente(()),
            },
            (Lectura::NoComprobable(m), _) | (_, Lectura::NoComprobable(m)) => {
                Lectura::NoComprobable(*m)
            }
            _ => Lectura::NoComprobable(Motivo::ErrorLectura),
        }
    }
}

/// Servicios de accesibilidad de una app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetalleAccesibilidad {
    /// Los que cupieron. El orden no importa.
    pub servicios: Vec<ServicioAccesibilidad>,
    /// Cuántos quedaron fuera por tamaño. Nunca uno autorizado.
    pub omitidos: u32,
}

/// Uso de NFC de una app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetalleNfc {
    /// Declara el permiso `NFC`, con el que se pueden leer tarjetas.
    pub permiso: Valor,
    /// Para qué son las tarjetas que emula. `Ausente` si no emula ninguna.
    pub categorias: Lectura<BTreeSet<CategoriaNfc>>,
    /// Es la app elegida para pagar.
    pub elegida_para_pagar: Valor,
}

/// Detalle opcional de los accesos de una app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetalleAccesos {
    /// Servicios de accesibilidad.
    pub accesibilidad: Lectura<DetalleAccesibilidad>,
    /// NFC.
    pub nfc: DetalleNfc,
}

impl Default for DetalleAccesos {
    fn default() -> Self {
        const DUDA: Motivo = Motivo::NoInformada;
        Self {
            accesibilidad: Lectura::NoComprobable(DUDA),
            nfc: DetalleNfc {
                permiso: Lectura::NoComprobable(DUDA),
                categorias: Lectura::NoComprobable(DUDA),
                elegida_para_pagar: Lectura::NoComprobable(DUDA),
            },
        }
    }
}
