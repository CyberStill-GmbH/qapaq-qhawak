package pe.qapaq.qhawak.funcionalidades.hallazgos

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import pe.qapaq.qhawak.core.puente.GuiaPuente
import pe.qapaq.qhawak.core.puente.HallazgoPuente
import pe.qapaq.qhawak.core.puente.ObservacionPuente
import pe.qapaq.qhawak.core.puente.ResumenPuente

class GuiaViewModel(
    private val id: String,
    fabricanteInicial: Int,
    private val restaurarSiHaceFalta: suspend () -> Unit,
    private val obtenerGuia: suspend (String, String) -> GuiaPuente,
    private val recolectar: suspend () -> ObservacionPuente,
    private val ejecutar: suspend (ObservacionPuente) -> ResumenPuente,
    private val listar: suspend () -> List<HallazgoPuente>,
    private val guardar: suspend (ResumenPuente, List<HallazgoPuente>) -> Unit,
    private val siguePresente: suspend (String) -> Boolean,
) : ViewModel() {
    private val _estado = MutableStateFlow(GuiaEstado(fabricante = fabricanteInicial))
    val estado: StateFlow<GuiaEstado> = _estado

    init {
        cargar()
    }

    fun elegirFabricante(fabricante: Int) {
        _estado.update { it.copy(fabricante = fabricante) }
        cargar()
    }

    fun cargar() {
        viewModelScope.launch {
            _estado.update { it.copy(cargando = true, error = null) }
            try {
                restaurarSiHaceFalta()
                val guia = obtenerGuia(id, marca(_estado.value.fabricante))
                _estado.update { it.copy(cargando = false, guia = guia) }
            } catch (error: Exception) {
                _estado.update {
                    it.copy(cargando = false, error = error.message ?: "No se pudo abrir la guía.")
                }
            }
        }
    }

    fun informarAjustes(mensaje: String?) {
        _estado.update { it.copy(mensajeAjustes = mensaje) }
    }

    fun volverAComprobar() {
        if (_estado.value.comprobando) return
        viewModelScope.launch {
            _estado.update { it.copy(comprobando = true, error = null, resultado = ResultadoComprobacion.Ninguno) }
            try {
                val observacion = recolectar()
                val resumen = ejecutar(observacion)
                val hallazgos = listar()
                guardar(resumen, hallazgos)
                val sigue = siguePresente(id)
                _estado.update {
                    it.copy(
                        comprobando = false,
                        resultado = if (sigue) ResultadoComprobacion.SiguePresente else ResultadoComprobacion.Resuelto,
                    )
                }
            } catch (error: Exception) {
                _estado.update {
                    it.copy(comprobando = false, error = error.message ?: "No se pudo comprobar.")
                }
            }
        }
    }

    private fun marca(fabricante: Int) = when (fabricante) {
        1 -> "samsung"
        2 -> "xiaomi"
        else -> "android"
    }
}
