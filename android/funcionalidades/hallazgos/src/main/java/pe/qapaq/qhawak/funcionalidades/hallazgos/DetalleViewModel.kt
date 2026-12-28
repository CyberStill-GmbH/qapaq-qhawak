package pe.qapaq.qhawak.funcionalidades.hallazgos

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import pe.qapaq.qhawak.core.puente.DetallePuente
import pe.qapaq.qhawak.core.puente.HallazgoPuente
import pe.qapaq.qhawak.core.puente.ResumenPuente

class DetalleViewModel(
    private val id: String,
    private val restaurarSiHaceFalta: suspend () -> Unit,
    private val obtenerDetalle: suspend (String) -> DetallePuente,
    private val reconocer: suspend (String) -> ResumenPuente,
    private val volverARevisar: suspend (String) -> ResumenPuente,
    private val listar: suspend () -> List<HallazgoPuente>,
    private val guardar: suspend (ResumenPuente, List<HallazgoPuente>) -> Unit,
) : ViewModel() {
    private val _estado = MutableStateFlow(DetalleEstado())
    val estado: StateFlow<DetalleEstado> = _estado

    init {
        cargar()
    }

    fun cargar() {
        viewModelScope.launch {
            _estado.update { it.copy(cargando = true, error = null) }
            try {
                restaurarSiHaceFalta()
                val detalle = obtenerDetalle(id)
                _estado.update { it.copy(cargando = false, detalle = detalle) }
            } catch (error: Exception) {
                _estado.update {
                    it.copy(cargando = false, error = error.message ?: "No se pudo abrir el hallazgo.")
                }
            }
        }
    }

    fun reconocer(alTerminar: (String) -> Unit) {
        viewModelScope.launch {
            try {
                val resumen = reconocer(id)
                val hallazgos = listar()
                guardar(resumen, hallazgos)
                _estado.update { it.copy(reconocidoAhora = true) }
                alTerminar(id)
            } catch (error: Exception) {
                _estado.update { it.copy(error = error.message ?: "No se pudo reconocer el hallazgo.") }
            }
        }
    }

    fun volverAMarcar() {
        viewModelScope.launch {
            try {
                val resumen = volverARevisar(id)
                val hallazgos = listar()
                guardar(resumen, hallazgos)
                cargar()
            } catch (error: Exception) {
                _estado.update { it.copy(error = error.message ?: "No se pudo volver a marcar.") }
            }
        }
    }
}
