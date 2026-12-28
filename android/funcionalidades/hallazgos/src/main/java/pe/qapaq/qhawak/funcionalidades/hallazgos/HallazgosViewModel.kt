package pe.qapaq.qhawak.funcionalidades.hallazgos

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import pe.qapaq.qhawak.core.puente.HallazgoPuente
import pe.qapaq.qhawak.core.puente.ObservacionPuente
import pe.qapaq.qhawak.core.puente.ResumenPuente

class HallazgosViewModel(
    private val leerGuardado: suspend () -> Pair<ResumenPuente, List<HallazgoPuente>>?,
    private val recolectar: suspend () -> ObservacionPuente,
    private val ejecutar: suspend (ObservacionPuente) -> ResumenPuente,
    private val listar: suspend () -> List<HallazgoPuente>,
    private val guardar: suspend (ResumenPuente, List<HallazgoPuente>) -> Unit,
    private val volverARevisar: suspend (String) -> ResumenPuente,
) : ViewModel() {
    private val _estado = MutableStateFlow(HallazgosEstado())
    val estado: StateFlow<HallazgosEstado> = _estado
    private var enCurso = false

    init {
        viewModelScope.launch { cargar() }
    }

    fun filtrar(filtro: FiltroHallazgos) {
        _estado.update { it.copy(filtro = filtro) }
    }

    fun cargar() {
        viewModelScope.launch {
            _estado.update { it.copy(cargando = true, error = null) }
            try {
                val guardada = leerGuardado()
                _estado.update {
                    if (guardada == null) {
                        it.copy(cargando = false, nuncaRevisado = true, hallazgos = emptyList(), resumen = null)
                    } else {
                        it.copy(
                            cargando = false,
                            nuncaRevisado = false,
                            resumen = guardada.first,
                            hallazgos = guardada.second,
                        )
                    }
                }
            } catch (error: Exception) {
                _estado.update {
                    it.copy(cargando = false, error = error.message ?: "No se pudieron leer los hallazgos.")
                }
            }
        }
    }

    fun revisar() {
        if (enCurso) return
        enCurso = true
        viewModelScope.launch {
            _estado.update { it.copy(revisando = true, error = null) }
            try {
                val observacion = recolectar()
                val resumen = ejecutar(observacion)
                val hallazgos = listar()
                guardar(resumen, hallazgos)
                _estado.update {
                    it.copy(
                        revisando = false,
                        cargando = false,
                        nuncaRevisado = false,
                        resumen = resumen,
                        hallazgos = hallazgos,
                    )
                }
            } catch (error: Exception) {
                _estado.update {
                    it.copy(revisando = false, error = error.message ?: "No se pudo completar la revisión.")
                }
            } finally {
                enCurso = false
            }
        }
    }

    fun ofrecerDeshacer(id: String) {
        _estado.update { it.copy(deshacerId = id) }
    }

    fun deshacer() {
        val id = _estado.value.deshacerId ?: return
        viewModelScope.launch {
            try {
                val resumen = volverARevisar(id)
                val hallazgos = listar()
                guardar(resumen, hallazgos)
                _estado.update { it.copy(deshacerId = null, resumen = resumen, hallazgos = hallazgos) }
            } catch (error: Exception) {
                _estado.update { it.copy(error = error.message ?: "No se pudo deshacer.") }
            }
        }
    }

    fun ocultarDeshacer() {
        _estado.update { it.copy(deshacerId = null) }
    }
}
