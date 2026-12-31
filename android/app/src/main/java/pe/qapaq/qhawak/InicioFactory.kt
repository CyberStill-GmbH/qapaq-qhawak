package pe.qapaq.qhawak

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import pe.qapaq.qhawak.adaptadores.almacenamiento.RepositorioRevisionLocal
import pe.qapaq.qhawak.adaptadores.sistema.Recoleccion
import pe.qapaq.qhawak.core.puente.PuenteNucleo
import pe.qapaq.qhawak.funcionalidades.inicio.InicioViewModel

class InicioFactory(
    private val recolector: Recoleccion,
    private val revision: RepositorioRevisionLocal,
) : ViewModelProvider.Factory {
    @Suppress("UNCHECKED_CAST")
    override fun <T : ViewModel> create(modelClass: Class<T>): T {
        return InicioViewModel(
            recolectar = { recolector.recolectar(System.currentTimeMillis()) },
            ejecutar = { observacion -> PuenteNucleo.ejecutarRevision(observacion) },
            listar = { PuenteNucleo.listarHallazgos() },
            guardar = { _, _ -> SecuenciaRevision.guardarActual(revision) },
            leerGuardado = { SecuenciaRevision.restaurar(revision) },
            etapaNucleo = { PuenteNucleo.etapaRevision() },
        ) as T
    }
}
