use crate::{EstadoHallazgo, Gravedad, Hallazgo};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResumenRevision {
    pub instante_epoch_ms: i64,
    pub hallazgos_por_revisar: u32,
    pub hallazgos_urgentes: u32,
    pub reconocidos: u32,
    pub informativos: u32,
    pub no_comprobables: u32,
    pub incompleta: bool,
}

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
    }
}
