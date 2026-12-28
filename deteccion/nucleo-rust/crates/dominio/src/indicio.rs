//! Cuánto pesa cada evidencia.

use crate::catalogo::enumeracion;

enumeracion! {
    /// Peso de una evidencia. No es una probabilidad.
    Fuerza {
        Contexto => "contexto", "Ayuda a entender, pero no demuestra nada";
        Apoyo => "apoyo", "Encaja, y también aparece en apps legítimas";
        Fuerte => "fuerte", "Es difícil de explicar en una app corriente";
        Determinante => "determinante", "Identifica a la app";
    }
}
