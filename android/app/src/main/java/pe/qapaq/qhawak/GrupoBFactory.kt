package pe.qapaq.qhawak

import android.content.Context
import android.os.Build
import androidx.core.app.NotificationManagerCompat
import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import pe.qapaq.qhawak.adaptadores.almacenamiento.PreferenciasLocales
import pe.qapaq.qhawak.adaptadores.almacenamiento.RepositorioRevisionLocal
import pe.qapaq.qhawak.core.puente.PuenteNucleo
import pe.qapaq.qhawak.funcionalidades.accesos.AccesosViewModel
import pe.qapaq.qhawak.funcionalidades.ajustes.AjustesViewModel

class AccesosFactory(
    private val revision: RepositorioRevisionLocal,
) : ViewModelProvider.Factory {
    @Suppress("UNCHECKED_CAST")
    override fun <T : ViewModel> create(modelClass: Class<T>): T {
        return AccesosViewModel(
            leerGuardado = {
                val guardada = revision.leer()
                val resumen = guardada.resumen ?: return@AccesosViewModel null
                PuenteNucleo.restaurar(resumen.instanteEpochMs, guardada.hallazgos)
                resumen to guardada.hallazgos
            },
        ) as T
    }
}

class AjustesFactory(
    private val contexto: Context,
    private val preferencias: PreferenciasLocales,
) : ViewModelProvider.Factory {
    @Suppress("UNCHECKED_CAST")
    override fun <T : ViewModel> create(modelClass: Class<T>): T {
        val app = contexto.applicationContext
        return AjustesViewModel(
            leerPreferencia = { preferencias.vigilanciaActiva() },
            guardarPreferencia = { preferencias.marcarVigilancia(it) },
            trabajoProgramado = { withContext(Dispatchers.IO) { VigilanciaProgramada.estaProgramada(app) } },
            programar = { VigilanciaProgramada.programar(app) },
            cancelarTrabajo = { VigilanciaProgramada.cancelar(app) },
            bateriaBaja = { VigilanciaProgramada.bateriaBaja(app) },
            avisosPermitidos = {
                if (Build.VERSION.SDK_INT < 33) true
                else NotificationManagerCompat.from(app).areNotificationsEnabled()
            },
        ) as T
    }
}
