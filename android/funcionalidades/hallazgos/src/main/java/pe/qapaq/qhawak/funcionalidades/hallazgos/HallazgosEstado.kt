package pe.qapaq.qhawak.funcionalidades.hallazgos

import pe.qapaq.qhawak.core.puente.HallazgoPuente
import pe.qapaq.qhawak.core.puente.ResumenPuente

enum class FiltroHallazgos { PorRevisar, Informativos, Reconocidos }

data class HallazgosEstado(
    val cargando: Boolean = true,
    val revisando: Boolean = false,
    val nuncaRevisado: Boolean = false,
    val error: String? = null,
    val filtro: FiltroHallazgos = FiltroHallazgos.PorRevisar,
    val hallazgos: List<HallazgoPuente> = emptyList(),
    val resumen: ResumenPuente? = null,
    val deshacerId: String? = null,
) {
    val porRevisar: List<HallazgoPuente>
        get() = hallazgos.filter { it.estado == "por_revisar" || it.estado == "no_comprobable" }
            .sortedWith(compareByDescending<HallazgoPuente> { gravedadOrden(it.gravedad) }.thenBy { it.titulo })

    val informativos: List<HallazgoPuente>
        get() = hallazgos.filter { it.estado == "informativo" }

    val reconocidos: List<HallazgoPuente>
        get() = hallazgos.filter { it.estado == "reconocido" }

    val conteoPorRevisar: Int
        get() = resumen?.hallazgosPorRevisar?.toInt() ?: porRevisar.size

    val conteoInformativos: Int
        get() = resumen?.informativos?.toInt() ?: informativos.size

    val conteoReconocidos: Int
        get() = resumen?.reconocidos?.toInt() ?: reconocidos.size
}

private fun gravedadOrden(gravedad: String): Int = when (gravedad) {
    "alta" -> 3
    "media" -> 2
    else -> 1
}
