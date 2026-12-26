package pe.qapaq.qhawak

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import pe.qapaq.qhawak.adaptadores.almacenamiento.RepositorioRevisionLocal
import pe.qapaq.qhawak.adaptadores.sistema.RecolectorObservacion
import pe.qapaq.qhawak.funcionalidades.inicio.InicioViewModel

class InicioFactory(
    private val recolector: RecolectorObservacion,
    private val revision: RepositorioRevisionLocal,
    private val sesionDesarrollo: Boolean,
) : ViewModelProvider.Factory {
    @Suppress("UNCHECKED_CAST")
    override fun <T : ViewModel> create(modelClass: Class<T>): T {
        return InicioViewModel(
            recolectar = { recolector.recolectar(System.currentTimeMillis()) },
            guardar = { resumen, hallazgos -> revision.guardar(resumen, hallazgos) },
            leerGuardado = { revision.leer().resumen },
            sesionDesarrollo = sesionDesarrollo,
        ) as T
    }
}
