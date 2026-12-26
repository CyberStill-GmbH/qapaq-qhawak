package pe.qapaq.qhawak.funcionalidades.inicio

import pe.qapaq.qhawak.core.puente.HallazgoPuente
import pe.qapaq.qhawak.core.puente.ResumenPuente

enum class EtapaCarga {
    LeyendoApps,
    Evaluando,
    Guardando,
}

data class InicioEstado(
    val cargando: Boolean = false,
    val error: String? = null,
    val resumen: ResumenPuente? = null,
    val hallazgos: List<HallazgoPuente> = emptyList(),
    val etapa: EtapaCarga? = null,
    val primeraRevision: Boolean = false,
)

enum class PresentacionInicio {
    NuncaRevisado,
    Revisando,
    Urgente,
    SinUrgentes,
    Incompleta,
    Error,
}

fun InicioEstado.presentacion(): PresentacionInicio = when {
    error != null -> PresentacionInicio.Error
    cargando && resumen == null -> PresentacionInicio.Revisando
    resumen == null -> PresentacionInicio.NuncaRevisado
    resumen.incompleta -> PresentacionInicio.Incompleta
    resumen.hallazgosUrgentes > 0u -> PresentacionInicio.Urgente
    else -> PresentacionInicio.SinUrgentes
}

fun InicioEstado.unSoloUrgente(): Boolean =
    resumen?.hallazgosUrgentes == 1u && hallazgos.count { it.gravedad == "alta" && it.estado == "por_revisar" } <= 1
