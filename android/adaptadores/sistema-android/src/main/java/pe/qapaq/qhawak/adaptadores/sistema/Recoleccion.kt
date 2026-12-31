package pe.qapaq.qhawak.adaptadores.sistema

import pe.qapaq.qhawak.core.puente.ObservacionPuente

/** Lee el teléfono para uno de los motores. */
interface Recoleccion {
    suspend fun recolectar(ahoraEpochMs: Long): ObservacionPuente
}
