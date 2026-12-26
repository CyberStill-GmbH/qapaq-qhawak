package pe.qapaq.qhawak

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import pe.qapaq.qhawak.adaptadores.almacenamiento.RepositorioRevisionLocal
import pe.qapaq.qhawak.adaptadores.sistema.RecolectorObservacion
import pe.qapaq.qhawak.core.puente.PuenteNucleo
import pe.qapaq.qhawak.funcionalidades.hallazgos.DetalleViewModel
import pe.qapaq.qhawak.funcionalidades.hallazgos.GuiaViewModel
import pe.qapaq.qhawak.funcionalidades.hallazgos.HallazgosViewModel

class HallazgosFactory(
    private val recolector: RecolectorObservacion,
    private val revision: RepositorioRevisionLocal,
) : ViewModelProvider.Factory {
    @Suppress("UNCHECKED_CAST")
    override fun <T : ViewModel> create(modelClass: Class<T>): T {
        return HallazgosViewModel(
            leerGuardado = { restaurarRevision(revision) },
            recolectar = { recolector.recolectar(System.currentTimeMillis()) },
            ejecutar = { observacion -> PuenteNucleo.ejecutarRevision(observacion) },
            listar = { PuenteNucleo.listarHallazgos() },
            guardar = { resumen, hallazgos -> revision.guardar(resumen, hallazgos) },
            volverARevisar = { id -> PuenteNucleo.volverARevisar(id) },
        ) as T
    }
}

class DetalleFactory(
    private val id: String,
    private val revision: RepositorioRevisionLocal,
) : ViewModelProvider.Factory {
    @Suppress("UNCHECKED_CAST")
    override fun <T : ViewModel> create(modelClass: Class<T>): T {
        return DetalleViewModel(
            id = id,
            restaurarSiHaceFalta = { restaurarRevision(revision) },
            obtenerDetalle = { hallazgo -> PuenteNucleo.obtenerDetalle(hallazgo) },
            reconocer = { hallazgo -> PuenteNucleo.reconocer(hallazgo) },
            volverARevisar = { hallazgo -> PuenteNucleo.volverARevisar(hallazgo) },
            listar = { PuenteNucleo.listarHallazgos() },
            guardar = { resumen, hallazgos -> revision.guardar(resumen, hallazgos) },
        ) as T
    }
}

class GuiaFactory(
    private val id: String,
    private val fabricante: Int,
    private val recolector: RecolectorObservacion,
    private val revision: RepositorioRevisionLocal,
) : ViewModelProvider.Factory {
    @Suppress("UNCHECKED_CAST")
    override fun <T : ViewModel> create(modelClass: Class<T>): T {
        return GuiaViewModel(
            id = id,
            fabricanteInicial = fabricante,
            restaurarSiHaceFalta = { restaurarRevision(revision) },
            obtenerGuia = { hallazgo, marca -> PuenteNucleo.obtenerGuia(hallazgo, marca) },
            recolectar = { recolector.recolectar(System.currentTimeMillis()) },
            ejecutar = { observacion -> PuenteNucleo.ejecutarRevision(observacion) },
            listar = { PuenteNucleo.listarHallazgos() },
            guardar = { resumen, hallazgos -> revision.guardar(resumen, hallazgos) },
            siguePresente = { hallazgo -> PuenteNucleo.siguePresente(hallazgo) },
        ) as T
    }
}

private suspend fun restaurarRevision(
    revision: RepositorioRevisionLocal,
): Pair<pe.qapaq.qhawak.core.puente.ResumenPuente, List<pe.qapaq.qhawak.core.puente.HallazgoPuente>>? {
    val guardada = revision.leer()
    val resumen = guardada.resumen ?: return null
    PuenteNucleo.restaurar(resumen.instanteEpochMs, guardada.hallazgos)
    return resumen to guardada.hallazgos
}
