package pe.qapaq.qhawak.funcionalidades.inicio

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import pe.qapaq.qhawak.core.puente.HallazgoPuente
import pe.qapaq.qhawak.core.puente.ObservacionPuente
import pe.qapaq.qhawak.core.puente.PuenteNucleo
import pe.qapaq.qhawak.core.puente.ResumenPuente

class InicioViewModel(
    private val recolectar: suspend () -> ObservacionPuente,
    private val guardar: suspend (ResumenPuente, List<HallazgoPuente>) -> Unit,
    private val leerGuardado: suspend () -> ResumenPuente?,
    sesionDesarrollo: Boolean,
) : ViewModel() {
    private val _estado = MutableStateFlow(InicioEstado(sesionDesarrollo = sesionDesarrollo))
    val estado: StateFlow<InicioEstado> = _estado
    private var enCurso = false

    init {
        viewModelScope.launch {
            val previo = leerGuardado()
            if (previo != null) _estado.update { it.copy(resumen = previo) }
        }
    }

    fun revisar() {
        if (enCurso) return
        enCurso = true
        viewModelScope.launch {
            _estado.update { it.copy(cargando = true, error = null) }
            try {
                val observacion = recolectar()
                val resumen = PuenteNucleo.ejecutarRevision(observacion)
                val hallazgos = PuenteNucleo.listarHallazgos()
                guardar(resumen, hallazgos)
                _estado.update { it.copy(cargando = false, resumen = resumen) }
            } catch (error: Exception) {
                _estado.update {
                    it.copy(
                        cargando = false,
                        error = error.message ?: "No se pudo completar la revisión.",
                    )
                }
            } finally {
                enCurso = false
            }
        }
    }
}
