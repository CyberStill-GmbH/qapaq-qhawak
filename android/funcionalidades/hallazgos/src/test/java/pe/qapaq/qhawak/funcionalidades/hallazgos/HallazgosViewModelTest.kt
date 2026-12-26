package pe.qapaq.qhawak.funcionalidades.hallazgos

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import pe.qapaq.qhawak.core.puente.HallazgoPuente
import pe.qapaq.qhawak.core.puente.LecturaPuente
import pe.qapaq.qhawak.core.puente.ObservacionPuente
import pe.qapaq.qhawak.core.puente.ResumenPuente

@OptIn(ExperimentalCoroutinesApi::class)
class HallazgosViewModelTest {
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
    fun sinRevisionQuedaNuncaRevisado() = runTest(dispatcher) {
        val vm = modelo(leer = { null })
        advanceUntilIdle()
        assertTrue(vm.estado.value.nuncaRevisado)
        assertEquals(false, vm.estado.value.cargando)
    }

    @Test
    fun filtrarReconocidosConservaElFiltro() = runTest(dispatcher) {
        val vm = modelo(leer = { resumen() to listOf(hallazgo("reconocido")) })
        advanceUntilIdle()
        vm.filtrar(FiltroHallazgos.Reconocidos)
        assertEquals(FiltroHallazgos.Reconocidos, vm.estado.value.filtro)
        assertEquals(1, vm.estado.value.reconocidos.size)
    }

    @Test
    fun deshacerVuelveAMarcarElHallazgo() = runTest(dispatcher) {
        var estado = "reconocido"
        val vm = modelo(
            leer = { resumen(reconocidos = 1u) to listOf(hallazgo(estado)) },
            volver = {
                estado = "por_revisar"
                resumen()
            },
            listar = { listOf(hallazgo(estado)) },
        )
        advanceUntilIdle()
        vm.ofrecerDeshacer("usb")
        vm.deshacer()
        advanceUntilIdle()
        assertEquals("por_revisar", vm.estado.value.hallazgos.single().estado)
        assertEquals(null, vm.estado.value.deshacerId)
    }

    private fun modelo(
        leer: suspend () -> Pair<ResumenPuente, List<HallazgoPuente>>? = { resumen() to emptyList() },
        listar: suspend () -> List<HallazgoPuente> = { emptyList() },
        volver: suspend (String) -> ResumenPuente = { resumen() },
    ) = HallazgosViewModel(
        leerGuardado = leer,
        recolectar = { observacion() },
        ejecutar = { resumen() },
        listar = listar,
        guardar = { _, _ -> },
        volverARevisar = volver,
    )

    private fun resumen(reconocidos: UInt = 0u) = ResumenPuente(
        instanteEpochMs = 10,
        hallazgosPorRevisar = 1u,
        hallazgosUrgentes = 0u,
        reconocidos = reconocidos,
        informativos = 0u,
        noComprobables = 0u,
        incompleta = false,
        appsConAccesosSensibles = 0u,
    )

    private fun hallazgo(estado: String) = HallazgoPuente(
        id = "usb",
        tipo = "configuracion",
        estado = estado,
        gravedad = "media",
        titulo = "Depuración",
        detalle = "activa",
        paquete = null,
        nombreApp = null,
        abreAlertaEspia = false,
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
