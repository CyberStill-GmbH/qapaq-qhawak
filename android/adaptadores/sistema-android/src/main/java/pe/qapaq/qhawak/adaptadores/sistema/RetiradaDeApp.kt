package pe.qapaq.qhawak.adaptadores.sistema

import android.content.Context
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import pe.qapaq.qhawak.core.puente.RespuestaPuente
import pe.qapaq.qhawak.core.puente.RetiradaPuente
import pe.qapaq.qhawak.deteccion.recolector.android.observarRetirada
import pe.qapaq.qhawak.deteccion.recolector.modelo.Lectura
import pe.qapaq.qhawak.deteccion.recolector.modelo.Valor

/** Mira qué quedó de una app. [dialogoEpochMs] es cuándo se cerró el diálogo con el que Android la desinstala. */
suspend fun mirarRetirada(contexto: Context, paquete: String, dialogoEpochMs: Long?): RetiradaPuente =
    withContext(Dispatchers.IO) {
        val vista = observarRetirada(contexto, paquete)
        RetiradaPuente(
            archivada = respuesta(vista.archivada),
            conAccesos = respuesta(vista.conAccesos),
            conDueno = respuesta(vista.conDueno),
            otroPerfil = respuesta(vista.otroPerfil),
            dialogoEpochMs = dialogoEpochMs,
        )
    }

private fun respuesta(valor: Valor) = when (valor) {
    is Lectura.Presente -> RespuestaPuente.SI
    Lectura.Ausente -> RespuestaPuente.NO
    is Lectura.NoComprobable -> RespuestaPuente.NO_SE_SABE
}
