//! Qué pudo cambiar desde el último resultado.

use crate::catalogo::enumeracion;

enumeracion! {
    /// Motivo por el que un resultado guardado puede no describir el teléfono de ahora.
    Desfase {
        Accesos => "accesos", "Los accesos de las apps pueden haber cambiado desde entonces";
        Reglas => "reglas", "Ahora hay otras reglas de detección";
        Indicadores => "indicadores", "Ahora hay otra lista de apps conocidas";
        Motor => "motor", "Qhawak analiza ahora los archivos de otra forma";
        Apps => "apps", "Alguna app se instaló, cambió o se quitó, o no se pudo comprobar";
    }
}
