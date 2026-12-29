//! Qué dicen los indicadores conocidos sobre una app y de dónde vino.

use crate::catalogo::enumeracion;
use crate::{Fecha, Lectura, Motivo, Valor};

enumeracion! {
    /// Quién instaló la app.
    Origen {
        Play => "play", "Google Play";
        TiendaFabricante => "tienda_fabricante", "Tienda del fabricante, verificada";
        Otro => "otro", "Otro origen, o una tienda sin verificar";
        Desconocido => "desconocido", "Android no registra quién la instaló";
        NoComprobable => "no_comprobable", "No se pudo leer el origen";
    }
}

impl Origen {
    /// Quién la instaló o actualizó, en una frase: Android no distingue las dos cosas. `anterior` es el último día en que constó que venía de fuera de Google Play: un
    /// origen favorable que se perdió no se menciona. De una app del sistema no hace falta que conste.
    pub fn frase(self, del_sistema: bool, anterior: Option<Fecha>) -> String {
        let hoy = match self {
            Self::Play => "La instaló o actualizó Google Play.",
            Self::TiendaFabricante => {
                "La instaló o actualizó la tienda del fabricante, verificada."
            }
            Self::Otro => "La última instalación o actualización no fue de Google Play.",
            Self::Desconocido | Self::NoComprobable if del_sistema => "Venía con el teléfono.",
            Self::Desconocido | Self::NoComprobable => "No se sabe quién la instaló o actualizó.",
        };
        match anterior {
            Some(fecha) => {
                format!(
                    "Hoy no se sabe quién la instaló o actualizó. El {fecha} constaba fuera de Google Play."
                )
            }
            None => hoy.to_owned(),
        }
    }
}

/// En qué se parece a una app protegida. Por separado no significan nada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Apariencia {
    /// Nombre visible.
    pub nombre: Valor,
    /// Icono.
    pub icono: Valor,
    /// Usa su paquete, con otra firma.
    pub paquete: Valor,
}

impl Apariencia {
    /// No hay con qué comparar.
    pub const SIN_LISTA: Self = Self {
        nombre: Lectura::NoComprobable(Motivo::NoInformada),
        icono: Lectura::NoComprobable(Motivo::NoInformada),
        paquete: Lectura::NoComprobable(Motivo::NoInformada),
    };
}

/// Resultado de comparar una app con los indicadores. Lo calcula el motor; el recolector no puede enviarlo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Coincidencias {
    /// Paquete y certificado son de la misma familia de espionaje.
    pub espionaje: Valor,
    /// Paquete y certificado son de la misma familia de supervisión.
    pub supervision: Valor,
    /// Paquete y certificado son de una misma app de doble uso.
    pub doble_uso: Valor,
    /// El certificado es de una familia de espionaje, sin identidad confirmada.
    pub solo_certificado: Valor,
    /// El paquete es de una familia de espionaje, sin identidad confirmada.
    pub solo_paquete: Valor,
    /// El paquete es de una app de supervisión o de doble uso, sin identidad confirmada.
    pub solo_paquete_no_espia: Valor,
    /// Igual, pero su certificado se leyó y no es ninguno de los conocidos.
    pub firma_distinta_no_espia: Valor,
    /// El certificado es de una app de doble uso y el paquete no es conocido.
    pub solo_certificado_doble_uso: Valor,
    /// La instaló una tienda conocida cuya identidad se comprobó.
    pub tienda_verificada: Valor,
    /// Parecido con una app protegida.
    pub apariencia: Apariencia,
}

impl Coincidencias {
    /// Sin indicadores con los que comparar no se puede afirmar ni descartar nada.
    pub const fn no_comprobables(motivo: Motivo) -> Self {
        Self {
            espionaje: Lectura::NoComprobable(motivo),
            supervision: Lectura::NoComprobable(motivo),
            doble_uso: Lectura::NoComprobable(motivo),
            solo_certificado: Lectura::NoComprobable(motivo),
            solo_paquete: Lectura::NoComprobable(motivo),
            solo_paquete_no_espia: Lectura::NoComprobable(motivo),
            firma_distinta_no_espia: Lectura::NoComprobable(motivo),
            solo_certificado_doble_uso: Lectura::NoComprobable(motivo),
            tienda_verificada: Lectura::NoComprobable(motivo),
            apariencia: Apariencia::SIN_LISTA,
        }
    }
}
