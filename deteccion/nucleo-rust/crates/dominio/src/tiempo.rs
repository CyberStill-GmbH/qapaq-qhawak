//! Cuándo pasó algo, sin fingir más precisión de la que hay: entre dos revisiones no se conoce la hora.

use crate::catalogo::enumeracion;
use crate::{DatoInvalido, Fecha};

const DIA: i64 = 86_400;
const HORA: i64 = 3_600;

/// Segundos desde 1970, en UTC, según el reloj del teléfono.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Instante(i64);

impl Instante {
    /// Hasta el año 3000, como [`Fecha`].
    pub const MAXIMO: i64 = 32_503_680_000;

    /// Valida el rango.
    pub fn nuevo(segundos: i64) -> Result<Self, DatoInvalido> {
        if (0..Self::MAXIMO).contains(&segundos) {
            Ok(Self(segundos))
        } else {
            Err(DatoInvalido("instante"))
        }
    }

    /// Segundos desde 1970.
    pub const fn segundos(self) -> i64 {
        self.0
    }
}

/// «No antes de» y «no después de». Un extremo que falta no se conoce.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Intervalo {
    /// No antes de.
    pub no_antes: Option<Instante>,
    /// No después de.
    pub no_despues: Option<Instante>,
}

enumeracion! {
    /// Si un hecho fue antes que otro.
    Orden {
        Seguro => "seguro", "Se sabe que fue antes";
        Posible => "posible", "Pudo ser antes: no se conoce la hora exacta";
        Contrario => "contrario", "Se sabe que fue después";
        Desconocido => "desconocido", "No se sabe";
    }
}

impl Intervalo {
    /// No se sabe nada.
    pub const ABIERTO: Self = Self {
        no_antes: None,
        no_despues: None,
    };

    /// Un momento conocido.
    pub const fn en(instante: Instante) -> Self {
        Self {
            no_antes: Some(instante),
            no_despues: Some(instante),
        }
    }

    /// Un día del teléfono, sin zona horaria: el más ancho posible, desde UTC+14 hasta UTC-12.
    pub fn del_dia(dia: Fecha) -> Self {
        let inicio = dia.dias_desde_1970() * DIA;
        Self {
            no_antes: Some(Instante(inicio - 14 * HORA)),
            no_despues: Some(Instante(inicio + DIA + 12 * HORA)),
        }
    }

    /// Termina antes de empezar.
    pub fn invertido(self) -> bool {
        matches!((self.no_antes, self.no_despues), (Some(a), Some(b)) if a > b)
    }

    /// Algún extremo es posterior.
    pub fn despues_de(self, limite: Instante) -> bool {
        self.no_antes.max(self.no_despues) > Some(limite)
    }

    /// ¿Fue este hecho antes que `otro`?
    pub fn antes_que(self, otro: Self) -> Orden {
        let termina =
            |a: Self, b: Self| matches!((a.no_despues, b.no_antes), (Some(x), Some(y)) if x < y);
        if termina(self, otro) {
            Orden::Seguro
        } else if termina(otro, self) {
            Orden::Contrario
        } else if [
            self.no_antes,
            self.no_despues,
            otro.no_antes,
            otro.no_despues,
        ]
        .contains(&None)
        {
            Orden::Desconocido
        } else {
            Orden::Posible
        }
    }
}

impl Orden {
    /// Orden de un hecho frente a varios. Solo es contrario si lo es frente a todos.
    pub fn frente_a_varios(ordenes: impl IntoIterator<Item = Self>) -> Self {
        let (mut hay, mut todos_seguros, mut alguno_sabido) = (false, true, false);
        let mut alguno = false;
        for orden in ordenes {
            alguno = true;
            if orden == Self::Contrario {
                continue;
            }
            hay = true;
            todos_seguros &= orden == Self::Seguro;
            alguno_sabido |= orden != Self::Desconocido;
        }
        match (alguno, hay) {
            (false, _) => Self::Desconocido,
            (true, false) => Self::Contrario,
            (true, true) if todos_seguros => Self::Seguro,
            (true, true) if alguno_sabido => Self::Posible,
            (true, true) => Self::Desconocido,
        }
    }
}
