package pe.qapaq.qhawak

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import pe.qapaq.qhawak.adaptadores.almacenamiento.RepositorioRevisionLocal
import pe.qapaq.qhawak.adaptadores.sistema.Recoleccion
import pe.qapaq.qhawak.core.puente.PuenteNucleo
import pe.qapaq.qhawak.funcionalidades.hallazgos.DetalleViewModel
import pe.qapaq.qhawak.funcionalidades.hallazgos.GuiaViewModel
import pe.qapaq.qhawak.funcionalidades.hallazgos.HallazgosViewModel

class HallazgosFactory(
    private val recolector: Recoleccion,
    private val revision: RepositorioRevisionLocal,
) : ViewModelProvider.Factory {
    @Suppress("UNCHECKED_CAST")
    override fun <T : ViewModel> create(modelClass: Class<T>): T {
        return HallazgosViewModel(
            leerGuardado = { SecuenciaRevision.restaurar(revision) },
            recolectar = { recolector.recolectar(System.currentTimeMillis()) },
            ejecutar = { observacion -> SecuenciaRevision.revisar(observacion, revision) },
            listar = { PuenteNucleo.listarHallazgos() },
            guardar = { _, _ -> SecuenciaRevision.guardarActual(revision) },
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
            restaurarSiHaceFalta = { SecuenciaRevision.restaurar(revision) },
            obtenerDetalle = { hallazgo -> PuenteNucleo.obtenerDetalle(hallazgo) },
            reconocer = { hallazgo -> PuenteNucleo.reconocer(hallazgo) },
            volverARevisar = { hallazgo -> PuenteNucleo.volverARevisar(hallazgo) },
            listar = { PuenteNucleo.listarHallazgos() },
            guardar = { _, _ -> SecuenciaRevision.guardarActual(revision) },
        ) as T
    }
}

class GuiaFactory(
    private val id: String,
    private val fabricante: Int,
    private val recolector: Recoleccion,
    private val revision: RepositorioRevisionLocal,
) : ViewModelProvider.Factory {
    @Suppress("UNCHECKED_CAST")
    override fun <T : ViewModel> create(modelClass: Class<T>): T {
        return GuiaViewModel(
            id = id,
            fabricanteInicial = fabricante,
            restaurarSiHaceFalta = { SecuenciaRevision.restaurar(revision) },
            obtenerGuia = { hallazgo, marca -> PuenteNucleo.obtenerGuia(hallazgo, marca) },
            recolectar = { recolector.recolectar(System.currentTimeMillis()) },
            ejecutar = { observacion -> SecuenciaRevision.revisar(observacion, revision) },
            listar = { PuenteNucleo.listarHallazgos() },
            guardar = { _, _ -> SecuenciaRevision.guardarActual(revision) },
            siguePresente = { hallazgo -> PuenteNucleo.siguePresente(hallazgo) },
        ) as T
    }
}
