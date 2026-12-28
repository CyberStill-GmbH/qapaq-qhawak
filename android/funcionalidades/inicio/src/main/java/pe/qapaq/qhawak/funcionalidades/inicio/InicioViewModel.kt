package pe.qapaq.qhawak.funcionalidades.inicio

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.isActive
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
    private val etapaNucleo: () -> UByte = { 0u },
) : ViewModel() {
    private val _estado = MutableStateFlow(InicioEstado())
    val estado: StateFlow<InicioEstado> = _estado
    private var enCurso = false
    private var trabajo: Job? = null
    private var seguimiento: Job? = null

    init {
        viewModelScope.launch { restaurar() }
    }

    fun revisar() {
        if (enCurso) return
        enCurso = true
        val primera = _estado.value.resumen == null
        trabajo = viewModelScope.launch {
            _estado.update {
                it.copy(
                    cargando = true,
                    error = null,
                    etapa = EtapaCarga.LeyendoApps,
                    primeraRevision = primera,
                )
            }
            seguimiento = launch { seguirEtapaDelNucleo() }
            try {
                val observacion = recolectar()
                val resumen = ejecutar(observacion)
                val hallazgos = listar()
                guardar(resumen, hallazgos)
                _estado.update {
                    it.copy(
                        cargando = false,
                        resumen = resumen,
                        hallazgos = hallazgos,
                        etapa = null,
                        primeraRevision = false,
                    )
                }
            } catch (cancelada: CancellationException) {
                _estado.update {
                    it.copy(cargando = false, etapa = null, primeraRevision = false)
                }
                throw cancelada
            } catch (error: Exception) {
                _estado.update {
                    it.copy(
                        cargando = false,
                        etapa = null,
                        primeraRevision = false,
                        error = error.message ?: MENSAJE_ERROR,
                    )
                }
            } finally {
                seguimiento?.cancel()
                enCurso = false
            }
        }
    }

    fun cancelar() {
        trabajo?.cancel()
    }

    fun recargar() {
        viewModelScope.launch { restaurar() }
    }

    private suspend fun seguirEtapaDelNucleo() {
        while (kotlinx.coroutines.currentCoroutineContext().isActive) {
            val etapa = when (etapaNucleo()) {
                1.toUByte() -> EtapaCarga.Evaluando
                2.toUByte() -> EtapaCarga.Guardando
                else -> null
            }
            if (etapa != null) {
                _estado.update { actual ->
                    if (actual.cargando) actual.copy(etapa = etapa) else actual
                }
            }
            delay(40)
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
