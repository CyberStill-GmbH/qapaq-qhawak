package pe.qapaq.qhawak

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import pe.qapaq.qhawak.adaptadores.almacenamiento.RepositorioRevisionLocal
import pe.qapaq.qhawak.adaptadores.sistema.RecolectorObservacion
import pe.qapaq.qhawak.core.puente.PuenteNucleo
import pe.qapaq.qhawak.funcionalidades.inicio.InicioViewModel

class InicioFactory(
    private val recolector: RecolectorObservacion,
    private val revision: RepositorioRevisionLocal,
) : ViewModelProvider.Factory {
    @Suppress("UNCHECKED_CAST")
    override fun <T : ViewModel> create(modelClass: Class<T>): T {
        return InicioViewModel(
            recolectar = { recolector.recolectar(System.currentTimeMillis()) },
            ejecutar = { observacion -> PuenteNucleo.ejecutarRevision(observacion) },
            listar = { PuenteNucleo.listarHallazgos() },
            guardar = { resumen, hallazgos -> revision.guardar(resumen, hallazgos) },
            leerGuardado = {
                val guardada = revision.leer()
                val resumen = guardada.resumen
                if (resumen != null) {
                    PuenteNucleo.restaurar(resumen.instanteEpochMs, guardada.hallazgos)
                    resumen to guardada.hallazgos
                } else {
                    null
                }
            },
            etapaNucleo = { PuenteNucleo.etapaRevision() },
        ) as T
    }
}
