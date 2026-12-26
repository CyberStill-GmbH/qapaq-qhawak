package pe.qapaq.qhawak.funcionalidades.inicio

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.delay
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Before
import org.junit.Test
import pe.qapaq.qhawak.core.puente.HallazgoPuente
import pe.qapaq.qhawak.core.puente.LecturaPuente
import pe.qapaq.qhawak.core.puente.ObservacionPuente
import pe.qapaq.qhawak.core.puente.ResumenPuente

@OptIn(ExperimentalCoroutinesApi::class)
class InicioViewModelTest {
    private val dispatcher = StandardTestDispatcher()

    @Before
    fun preparar() {
        Dispatchers.setMain(dispatcher)
    }

    @After
    fun limpiar() {
        Dispatchers.resetMain()
    }

    @Test
    fun restauraElResumenGuardadoTrasRotacionOReinicio() = runTest(dispatcher) {
        val vm = modelo(leer = { resumen() to emptyList() })
        advanceUntilIdle()
        assertEquals(3u, vm.estado.value.resumen?.hallazgosPorRevisar)
    }

    @Test
    fun dobleToqueNoIniciaDosRevisiones() = runTest(dispatcher) {
        var llamadas = 0
        val vm = modelo(
            recolectar = {
                llamadas += 1
                delay(1_000)
                observacion()
            },
        )
        advanceUntilIdle()
        vm.revisar()
        vm.revisar()
        dispatcher.scheduler.runCurrent()
        assertEquals(1, llamadas)
        advanceUntilIdle()
        assertEquals(1, llamadas)
        assertEquals(false, vm.estado.value.cargando)
    }

    @Test
    fun errorConservaElUltimoResultado() = runTest(dispatcher) {
        var fallar = false
        val vm = modelo(
            ejecutar = {
                if (fallar) error("sin núcleo")
                resumen(urgentes = 1u)
            },
        )
        advanceUntilIdle()
        vm.revisar()
        advanceUntilIdle()
        assertEquals(1u, vm.estado.value.resumen?.hallazgosUrgentes)
        fallar = true
        vm.revisar()
        advanceUntilIdle()
        assertEquals("sin núcleo", vm.estado.value.error)
        assertEquals(1u, vm.estado.value.resumen?.hallazgosUrgentes)
        assertEquals(PresentacionInicio.Error, vm.estado.value.presentacion())
    }

    @Test
    fun cancelarLaPrimeraRevisionDejaInicioSinResultadoInventado() = runTest(dispatcher) {
        val vm = modelo(
            recolectar = {
                delay(1_000)
                observacion()
            },
        )
        advanceUntilIdle()
        vm.revisar()
        dispatcher.scheduler.runCurrent()
        assertEquals(true, vm.estado.value.primeraRevision)
        vm.cancelar()
        advanceUntilIdle()
        assertEquals(false, vm.estado.value.cargando)
        assertEquals(null, vm.estado.value.resumen)
    }

    @Test
    fun revisionCorrectaGuardaElResumenDelNucleo() = runTest(dispatcher) {
        var guardado: ResumenPuente? = null
        val vm = modelo(guardar = { resumen, _ -> guardado = resumen })
        advanceUntilIdle()
        vm.revisar()
        advanceUntilIdle()
        assertEquals(4u, guardado?.appsConAccesosSensibles)
        assertNull(vm.estado.value.error)
        assertEquals(PresentacionInicio.SinUrgentes, vm.estado.value.presentacion())
    }

    private fun modelo(
        recolectar: suspend () -> ObservacionPuente = { observacion() },
        ejecutar: suspend (ObservacionPuente) -> ResumenPuente = { resumen() },
        listar: suspend () -> List<HallazgoPuente> = { emptyList() },
        guardar: suspend (ResumenPuente, List<HallazgoPuente>) -> Unit = { _, _ -> },
        leer: suspend () -> Pair<ResumenPuente, List<HallazgoPuente>>? = { null },
    ) = InicioViewModel(recolectar, ejecutar, listar, guardar, leer)

    private fun resumen(urgentes: UInt = 0u) = ResumenPuente(
        instanteEpochMs = 10,
        hallazgosPorRevisar = if (urgentes > 0u) urgentes else 3u,
        hallazgosUrgentes = urgentes,
        reconocidos = 0u,
        informativos = 1u,
        noComprobables = 0u,
        incompleta = false,
        appsConAccesosSensibles = 4u,
    )

    private fun observacion() = ObservacionPuente(
        instanteEpochMs = 10,
        paquetePropio = "pe.qapaq.qhawak.personal",
        certificadoPropioSha256 = "aa".repeat(32),
        apps = emptyList(),
        accesibilidad = emptyList(),
        administradores = emptyList(),
        depuracionUsb = LecturaPuente.DESACTIVADA,
        depuracionInalambrica = LecturaPuente.NO_APLICA,
        api = 35u,
    )
}
