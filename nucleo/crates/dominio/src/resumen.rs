use std::collections::BTreeSet;

use crate::{EstadoHallazgo, Gravedad, Hallazgo, TipoHallazgo};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResumenRevision {
    pub instante_epoch_ms: i64,
    pub hallazgos_por_revisar: u32,
    pub hallazgos_urgentes: u32,
    pub reconocidos: u32,
    pub informativos: u32,
    pub no_comprobables: u32,
    pub incompleta: bool,
    /// Apps distintas con un acceso sensible observado. No es la suma de categorías.
    pub apps_con_accesos_sensibles: u32,
    /// Categorías de acceso que esta revisión sí comprobó.
    pub categorias_accesos_comprobadas: Vec<String>,
}

/// Hoy el dominio solo observa accesibilidad y administración del dispositivo.
pub const CATEGORIAS_ACCESOS_COMPROBADAS: [&str; 2] = ["accesibilidad", "administracion"];

/// Cada categoría y el hallazgo que dice que no se pudo comprobar. Así el resumen sale igual después de guardarlo.
pub const SIN_COMPROBAR_ACCESOS: [(&str, &str); 2] = [
    ("accesibilidad", "accesibilidad-sin-comprobar"),
    ("administracion", "admin-sin-comprobar"),
];

pub fn construir_resumen(
    instante_epoch_ms: i64,
    hallazgos: &[Hallazgo],
    incompleta: bool,
) -> ResumenRevision {
    let mut por_revisar = 0;
    let mut urgentes = 0;
    let mut reconocidos = 0;
    let mut informativos = 0;
    let mut no_comprobables = 0;
    for hallazgo in hallazgos {
        match hallazgo.estado {
            EstadoHallazgo::PorRevisar => {
                por_revisar += 1;
                if hallazgo.gravedad == Gravedad::Alta {
                    urgentes += 1;
                }
            }
            EstadoHallazgo::Reconocido => reconocidos += 1,
            EstadoHallazgo::Informativo => informativos += 1,
            EstadoHallazgo::NoComprobable => no_comprobables += 1,
            EstadoHallazgo::Correcto => {}
        }
    }
    ResumenRevision {
        instante_epoch_ms,
        hallazgos_por_revisar: por_revisar,
        hallazgos_urgentes: urgentes,
        reconocidos,
        informativos,
        no_comprobables,
        incompleta: incompleta || no_comprobables > 0,
        apps_con_accesos_sensibles: contar_apps_con_accesos_sensibles(hallazgos),
        categorias_accesos_comprobadas: CATEGORIAS_ACCESOS_COMPROBADAS
            .iter()
            .filter(|categoria| {
                !SIN_COMPROBAR_ACCESOS
                    .iter()
                    .any(|(c, id)| c == *categoria && hallazgos.iter().any(|h| h.id == *id))
            })
            .map(|categoria| (*categoria).to_string())
            .collect(),
    }
}

fn contar_apps_con_accesos_sensibles(hallazgos: &[Hallazgo]) -> u32 {
    let mut paquetes = BTreeSet::new();
    for hallazgo in hallazgos {
        if hallazgo.tipo != TipoHallazgo::Acceso {
            continue;
        }
        if hallazgo.estado == EstadoHallazgo::Correcto {
            continue;
        }
        if let Some(paquete) = hallazgo.paquete.as_deref() {
            paquetes.insert(paquete);
        }
    }
    paquetes.len() as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Hallazgo;

    fn acceso(id: &str, paquete: Option<&str>, estado: EstadoHallazgo) -> Hallazgo {
        Hallazgo::nuevo(
            id,
            TipoHallazgo::Acceso,
            estado,
            Gravedad::Media,
            "Acceso",
            "Detalle",
            paquete.map(str::to_string),
            paquete.map(str::to_string),
        )
    }

    #[test]
    fn cuenta_apps_unicas_aunque_tengan_varios_accesos() {
        let hallazgos = vec![
            acceso(
                "accesibilidad:a",
                Some("com.ejemplo.uno"),
                EstadoHallazgo::PorRevisar,
            ),
            acceso(
                "admin:a",
                Some("com.ejemplo.uno"),
                EstadoHallazgo::PorRevisar,
            ),
            acceso(
                "accesibilidad:b",
                Some("com.ejemplo.dos"),
                EstadoHallazgo::Informativo,
            ),
            acceso("accesibilidad-vacia", None, EstadoHallazgo::Correcto),
        ];
        let resumen = construir_resumen(1, &hallazgos, false);
        assert_eq!(resumen.apps_con_accesos_sensibles, 2);
    }

    #[test]
    fn no_cuenta_hallazgos_que_no_son_acceso() {
        let remoto = Hallazgo::nuevo(
            "remoto:com.anydesk.anydeskandroid",
            TipoHallazgo::App,
            EstadoHallazgo::PorRevisar,
            Gravedad::Media,
            "AnyDesk",
            "Control remoto",
            Some("com.anydesk.anydeskandroid".into()),
            Some("AnyDesk".into()),
        );
        let resumen = construir_resumen(1, &[remoto], false);
        assert_eq!(resumen.apps_con_accesos_sensibles, 0);
    }

    #[test]
    fn informa_solo_accesibilidad_y_administracion() {
        let resumen = construir_resumen(1, &[], false);
        assert_eq!(
            resumen.categorias_accesos_comprobadas,
            vec!["accesibilidad".to_string(), "administracion".to_string()]
        );
    }
}
