package pe.qapaq.qhawak.funcionalidades.hallazgos

import pe.qapaq.qhawak.core.puente.GuiaPuente

enum class ResultadoComprobacion { Ninguno, Resuelto, SiguePresente }

data class GuiaEstado(
    val cargando: Boolean = true,
    val comprobando: Boolean = false,
    val error: String? = null,
    val guia: GuiaPuente? = null,
    val fabricante: Int = 0,
    val mensajeAjustes: String? = null,
    val resultado: ResultadoComprobacion = ResultadoComprobacion.Ninguno,
)
