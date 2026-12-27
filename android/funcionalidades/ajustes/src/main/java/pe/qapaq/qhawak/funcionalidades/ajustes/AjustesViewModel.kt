package pe.qapaq.qhawak.funcionalidades.ajustes

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

class AjustesViewModel(
    private val leerPreferencia: suspend () -> Boolean,
    private val guardarPreferencia: suspend (Boolean) -> Unit,
    private val trabajoProgramado: suspend () -> Boolean,
    private val programar: () -> Unit,
    private val cancelarTrabajo: () -> Unit,
    private val bateriaBaja: () -> Boolean,
    private val avisosPermitidos: () -> Boolean,
) : ViewModel() {
    private val _estado = MutableStateFlow(AjustesEstado())
    val estado: StateFlow<AjustesEstado> = _estado

    init {
        refrescar()
    }

    fun refrescar() {
        viewModelScope.launch {
            val preferida = leerPreferencia()
            val programado = trabajoProgramado()
            _estado.update {
                it.copy(
                    vigilanciaActiva = preferida && programado,
                    trabajoProgramado = programado,
                    limitadaPorBateria = programado && bateriaBaja(),
                    avisosSinPermiso = preferida && programado && !avisosPermitidos(),
                )
            }
        }
    }

    fun pedirCambio(activar: Boolean) {
        if (activar) {
            _estado.update { it.copy(pedirConfirmacion = true) }
        } else {
            aplicar(false)
        }
    }

    fun confirmarActivacion() {
        _estado.update { it.copy(pedirConfirmacion = false) }
        aplicar(true)
    }

    fun cancelarActivacion() {
        _estado.update { it.copy(pedirConfirmacion = false) }
    }

    fun informarPermisoAvisos() {
        refrescar()
    }

    private fun aplicar(activa: Boolean) {
        viewModelScope.launch {
            guardarPreferencia(activa)
            if (activa) programar() else cancelarTrabajo()
            refrescar()
        }
    }
}
