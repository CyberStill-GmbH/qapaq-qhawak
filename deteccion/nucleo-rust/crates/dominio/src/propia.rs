//! Avisos sobre la propia Qhawak. Describen lo que se ve desde dentro: ni impiden nada ni garantizan nada.

use std::collections::BTreeSet;
use std::fmt;

use crate::catalogo::enumeracion;
use crate::{HuellaSha256, Lectura, Motivo, Paquete, Valor};

enumeracion! {
    /// Algo puede estar interfiriendo con Qhawak. La lista es cerrada.
    AvisoPropio {
        FirmaDistinta => "firma_distinta", "Esta copia de Qhawak no lleva la firma oficial. Pide ayuda a Seguridad desde otro teléfono";
        Depuracion => "depuracion", "Qhawak se puede depurar: otro programa podría leer o cambiar lo que muestra";
        AccesibilidadAjena => "accesibilidad_ajena", "Otra app usa la accesibilidad y puede leer esta pantalla o pulsar en ella. Un lector de pantalla también aparece aquí. Si no la reconoces, no la quites todavía: pide ayuda a Seguridad desde otro teléfono";
        DatosDanados => "datos_danados", "Lo que Qhawak guardaba está dañado y se volverá a crear. Puede faltar lo que se sabía de antes";
        VentanaTapada => "ventana_tapada", "Algo se mostraba encima de Qhawak: puede ser un filtro de luz, una burbuja de chat u otra app. Ciérralo o ponlo en pausa y vuelve a tocar. Pedir ayuda funciona igual";
    }
}

/// Lo que Qhawak ve de sí misma. No se guarda ni sale del teléfono.
#[derive(Clone, PartialEq, Eq)]
pub struct ObservacionPropia {
    /// Paquete de Qhawak.
    pub paquete: Paquete,
    /// Certificados que la firman hoy.
    pub certificados: Lectura<BTreeSet<HuellaSha256>>,
    /// Se compiló para poder depurarla.
    pub depurable: Valor,
    /// Hay un depurador conectado.
    pub depurador: Valor,
    /// Apps con un servicio de accesibilidad en marcha.
    pub accesibilidad_en_marcha: Lectura<BTreeSet<Paquete>>,
    /// Apps con un servicio de accesibilidad autorizado.
    pub accesibilidad_autorizada: Lectura<BTreeSet<Paquete>>,
    /// El último toque llegó con la ventana tapada.
    pub ventana_tapada: Valor,
    /// Uno por almacén: presente si su contenido no es válido.
    pub datos_danados: Vec<Valor>,
}

impl fmt::Debug for ObservacionPropia {
    /// Sin paquetes: esto podría acabar en un registro.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ObservacionPropia(..)")
    }
}

impl ObservacionPropia {
    /// Las otras apps que usan la accesibilidad, para nombrarlas junto al aviso. No son por eso peligrosas.
    pub fn con_accesibilidad(&self) -> BTreeSet<&Paquete> {
        [
            &self.accesibilidad_en_marcha,
            &self.accesibilidad_autorizada,
        ]
        .into_iter()
        .filter_map(Lectura::dato)
        .flatten()
        .filter(|p| **p != self.paquete)
        .collect()
    }

    /// Los cinco avisos, siempre en el mismo orden. Sin la huella oficial no se sabe si la firma es la buena.
    pub fn avisos(&self, oficial: Option<&HuellaSha256>) -> Vec<(AvisoPropio, Valor)> {
        let ajena = alguna([
            self.ajenas(&self.accesibilidad_en_marcha),
            self.ajenas(&self.accesibilidad_autorizada),
        ]);
        AvisoPropio::TODOS
            .iter()
            .map(|&aviso| {
                let valor = match aviso {
                    AvisoPropio::FirmaDistinta => self.firma_distinta(oficial),
                    AvisoPropio::Depuracion => alguna([self.depurable, self.depurador]),
                    AvisoPropio::AccesibilidadAjena => ajena,
                    AvisoPropio::DatosDanados => alguna(self.datos_danados.iter().copied()),
                    AvisoPropio::VentanaTapada => match self.ventana_tapada {
                        // Android no avisa de las ventanas de accesibilidad: las considera de confianza.
                        Lectura::Ausente if ajena != Lectura::Ausente => {
                            Lectura::NoComprobable(Motivo::RestringidoPorSistema)
                        }
                        otro => otro,
                    },
                };
                (aviso, valor)
            })
            .collect()
    }

    fn ajenas(&self, apps: &Lectura<BTreeSet<Paquete>>) -> Valor {
        match apps {
            Lectura::Presente(a) if a.iter().any(|p| *p != self.paquete) => Lectura::Presente(()),
            Lectura::Presente(_) | Lectura::Ausente => Lectura::Ausente,
            Lectura::NoComprobable(motivo) => Lectura::NoComprobable(*motivo),
        }
    }

    fn firma_distinta(&self, oficial: Option<&HuellaSha256>) -> Valor {
        match (&self.certificados, oficial) {
            (Lectura::NoComprobable(motivo), _) => Lectura::NoComprobable(*motivo),
            // Toda app instalada está firmada.
            (Lectura::Ausente, _) => Lectura::NoComprobable(Motivo::ErrorLectura),
            (_, None) => Lectura::NoComprobable(Motivo::NoInformada),
            (Lectura::Presente(hoy), Some(oficial)) if hoy.iter().eq([oficial]) => Lectura::Ausente,
            (Lectura::Presente(_), Some(_)) => Lectura::Presente(()),
        }
    }
}

/// Presente si alguna lo está; ausente solo si todas se leyeron y ninguna lo está.
fn alguna(lecturas: impl IntoIterator<Item = Valor>) -> Valor {
    lecturas
        .into_iter()
        .fold(None, |hasta: Option<Valor>, v| {
            Some(match (hasta, v) {
                (Some(Lectura::Presente(())), _) | (_, Lectura::Presente(())) => {
                    Lectura::Presente(())
                }
                (Some(duda @ Lectura::NoComprobable(_)), _) => duda,
                (_, otro) => otro,
            })
        })
        .unwrap_or(Lectura::NoComprobable(Motivo::NoInformada))
}
