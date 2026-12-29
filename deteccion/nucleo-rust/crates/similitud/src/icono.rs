//! HuellaDeIcono de un icono: dónde cambia la claridad y hacia dónde.

use dominio::Icono;

/// Celdas por lado de la rejilla. Cada una se compara con la de su derecha y con la de abajo.
const CELDAS: usize = 8;

/// Diferencia mínima entre dos celdas, de 0 a 255, para decir que hay un borde. Por debajo es fondo, ruido o un degradado.
const BORDE: i32 = 12;

/// Bordes que necesita un icono para compararse, de 128. Con menos se parecería a demasiados.
const BORDES: u32 = 16;

/// Diferencia hasta la que dos iconos se parecen, en centésimas de los bordes de los dos. Sale de la medición de
/// `docs/rendimiento.md`.
pub(crate) const UMBRAL: u32 = 25;

/// Bordes de un icono, y cuáles bajan de claro a oscuro. El fondo no cuenta: compartir un fondo liso no es parecerse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct HuellaDeIcono {
    bordes: u128,
    bajan: u128,
}

impl HuellaDeIcono {
    /// `None` si el icono es casi liso.
    pub fn nueva(icono: &Icono) -> Option<Self> {
        // Una celda más por lado, para que la última también tenga vecina.
        let lado = CELDAS + 1;
        let media = |fila: usize, columna: usize| {
            let tramo = |i: usize| i * Icono::LADO / lado..(i + 1) * Icono::LADO / lado;
            let (mut suma, mut cuantos) = (0i32, 0i32);
            for y in tramo(fila) {
                for x in tramo(columna) {
                    suma += i32::from(icono.punto(x, y));
                    cuantos += 1;
                }
            }
            suma / cuantos.max(1)
        };
        let mut huella = Self {
            bordes: 0,
            bajan: 0,
        };
        for fila in 0..CELDAS {
            for columna in 0..CELDAS {
                let esta = media(fila, columna);
                for vecina in [media(fila, columna + 1), media(fila + 1, columna)] {
                    let cambio = esta - vecina;
                    huella.bordes = huella.bordes << 1 | u128::from(cambio.abs() >= BORDE);
                    huella.bajan = huella.bajan << 1 | u128::from(cambio >= BORDE);
                }
            }
        }
        (huella.bordes.count_ones() >= BORDES).then_some(huella)
    }

    /// Diferencia de 0 a 100, sobre los bordes de cualquiera de los dos.
    pub const fn diferencia(self, otra: Self) -> u32 {
        let todos = self.bordes | otra.bordes;
        let distintos = (self.bordes ^ otra.bordes) | (self.bajan ^ otra.bajan);
        distintos.count_ones() * 100 / if todos == 0 { 1 } else { todos.count_ones() }
    }

    /// Se parecen lo bastante.
    pub const fn se_parece(self, otra: Self) -> bool {
        self.diferencia(otra) <= UMBRAL
    }
}
