package pe.qapaq.qhawak.funcionalidades.inicio

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import pe.qapaq.qhawak.core.puente.HallazgoPuente
import pe.qapaq.qhawak.core.puente.ResumenPuente

class InicioEstadoTest {
    @Test
    fun nuncaRevisadoCuandoNoHayResumen() {
        assertEquals(PresentacionInicio.NuncaRevisado, InicioEstado().presentacion())
    }

    @Test
    fun revisandoSinResultadoPrevio() {
        assertEquals(PresentacionInicio.Revisando, InicioEstado(cargando = true).presentacion())
    }

    @Test
    fun urgenteCuandoHayHallazgosUrgentes() {
        assertEquals(PresentacionInicio.Urgente, InicioEstado(resumen = resumen(urgentes = 1u)).presentacion())
    }

    @Test
    fun sinUrgentesCuandoLaRevisionEstaCompleta() {
        assertEquals(PresentacionInicio.SinUrgentes, InicioEstado(resumen = resumen()).presentacion())
    }

    @Test
    fun incompletaNoSePresentaComoSinUrgentes() {
        assertEquals(
            PresentacionInicio.Incompleta,
            InicioEstado(resumen = resumen(incompleta = true)).presentacion(),
        )
    }

    @Test
    fun errorTienePrioridadYConservaElResumen() {
        val estado = InicioEstado(error = "fallo", resumen = resumen(urgentes = 2u))
        assertEquals(PresentacionInicio.Error, estado.presentacion())
        assertEquals(2u, estado.resumen?.hallazgosUrgentes)
    }

    @Test
    fun conteoDeAccesosEsParcialConLasCategoriasActuales() {
        assertTrue(conteoAccesosParcial(null))
        assertTrue(conteoAccesosParcial(resumen()))
    }

    @Test
    fun unSoloUrgenteAbreElDetalle() {
        val estado = InicioEstado(
            resumen = resumen(urgentes = 1u),
            hallazgos = listOf(hallazgo("alta", "por_revisar")),
        )
        assertTrue(estado.unSoloUrgente())
        assertFalse(InicioEstado(resumen = resumen(urgentes = 2u)).unSoloUrgente())
    }

    private fun resumen(urgentes: UInt = 0u, incompleta: Boolean = false) = ResumenPuente(
        instanteEpochMs = 1,
        hallazgosPorRevisar = urgentes,
        hallazgosUrgentes = urgentes,
        reconocidos = 0u,
        informativos = 0u,
        noComprobables = if (incompleta) 1u else 0u,
        incompleta = incompleta,
        appsConAccesosSensibles = 0u,
    )

    private fun hallazgo(gravedad: String, estado: String) = HallazgoPuente(
        id = "usb",
        tipo = "configuracion",
        estado = estado,
        gravedad = gravedad,
        titulo = "USB",
        detalle = "Activada",
        paquete = null,
        nombreApp = null,
        abreAlertaEspia = false,
    )
}
