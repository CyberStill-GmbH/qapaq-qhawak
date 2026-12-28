package pe.qapaq.qhawak.funcionalidades.ajustes

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class AjustesViewModelTest {
    @Before
    fun preparar() {
        Dispatchers.setMain(UnconfinedTestDispatcher())
    }

    @After
    fun cerrar() {
        Dispatchers.resetMain()
    }

    @Test
    fun elInterruptorSigueElTrabajoProgramado() = runTest {
        var preferida = false
        var programado = false
        val vm = AjustesViewModel(
            leerPreferencia = { preferida },
            guardarPreferencia = { preferida = it },
            trabajoProgramado = { programado },
            programar = { programado = true },
            cancelarTrabajo = { programado = false },
            bateriaBaja = { false },
            avisosPermitidos = { true },
        )
        assertFalse(vm.estado.value.vigilanciaActiva)
        vm.pedirCambio(true)
        assertTrue(vm.estado.value.pedirConfirmacion)
        vm.confirmarActivacion()
        assertTrue(vm.estado.value.vigilanciaActiva)
        vm.pedirCambio(false)
        assertFalse(vm.estado.value.vigilanciaActiva)
    }
}
