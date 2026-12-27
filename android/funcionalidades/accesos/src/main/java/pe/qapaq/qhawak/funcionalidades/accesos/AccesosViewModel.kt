package pe.qapaq.qhawak.funcionalidades.accesos

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import pe.qapaq.qhawak.core.puente.HallazgoPuente
import pe.qapaq.qhawak.core.puente.ResumenPuente

class AccesosViewModel(
    private val leerGuardado: suspend () -> Pair<ResumenPuente, List<HallazgoPuente>>?,
) : ViewModel() {
    private val _estado = MutableStateFlow(AccesosEstado())
    val estado: StateFlow<AccesosEstado> = _estado
    private val _busqueda = MutableStateFlow("")
    val busqueda: StateFlow<String> = _busqueda

    fun buscar(texto: String) {
        _busqueda.value = texto
    }

    init {
        cargar()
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
                    it.copy(cargando = false, error = error.message ?: "No se pudieron leer los accesos.")
                }
            }
        }
    }
}
