package pe.qapaq.qhawak.funcionalidades.inicio

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import pe.qapaq.qhawak.core.puente.HallazgoPuente
import pe.qapaq.qhawak.core.puente.ObservacionPuente
import pe.qapaq.qhawak.core.puente.ResumenPuente

class InicioViewModel(
    private val recolectar: suspend () -> ObservacionPuente,
    private val ejecutar: suspend (ObservacionPuente) -> ResumenPuente,
    private val listar: suspend () -> List<HallazgoPuente>,
    private val guardar: suspend (ResumenPuente, List<HallazgoPuente>) -> Unit,
    private val leerGuardado: suspend () -> Pair<ResumenPuente, List<HallazgoPuente>>?,
    sesionDesarrollo: Boolean,
) : ViewModel() {
    private val _estado = MutableStateFlow(InicioEstado(sesionDesarrollo = sesionDesarrollo))
    val estado: StateFlow<InicioEstado> = _estado
    private var enCurso = false

    init {
        viewModelScope.launch { restaurar() }
    }

    fun revisar() {
        if (enCurso) return
        enCurso = true
        viewModelScope.launch {
            _estado.update { it.copy(cargando = true, error = null) }
            try {
                val observacion = recolectar()
                val resumen = ejecutar(observacion)
                val hallazgos = listar()
                guardar(resumen, hallazgos)
                _estado.update { it.copy(cargando = false, resumen = resumen, hallazgos = hallazgos) }
            } catch (error: Exception) {
                _estado.update {
                    it.copy(
                        cargando = false,
                        error = error.message ?: MENSAJE_ERROR,
                    )
                }
            } finally {
                enCurso = false
            }
        }
    }

    private suspend fun restaurar() {
        val previo = leerGuardado() ?: return
        _estado.update { it.copy(resumen = previo.first, hallazgos = previo.second) }
    }

    private companion object {
        const val MENSAJE_ERROR = "No se pudo completar la revisión."
    }
}
