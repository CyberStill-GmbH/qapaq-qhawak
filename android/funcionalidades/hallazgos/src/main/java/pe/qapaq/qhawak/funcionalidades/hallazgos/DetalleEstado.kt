package pe.qapaq.qhawak.funcionalidades.hallazgos

import pe.qapaq.qhawak.core.puente.DetallePuente

data class DetalleEstado(
    val cargando: Boolean = true,
    val error: String? = null,
    val detalle: DetallePuente? = null,
    val reconocidoAhora: Boolean = false,
)
