package pe.qapaq.qhawak.funcionalidades.hallazgos

import org.junit.Assert.assertEquals
import org.junit.Test
import pe.qapaq.qhawak.core.puente.HallazgoPuente
import pe.qapaq.qhawak.core.puente.ResumenPuente

class HallazgosEstadoTest {
    @Test
    fun porRevisarOrdenaPorGravedadYDejaInformativosAparte() {
        val estado = HallazgosEstado(
            cargando = false,
            hallazgos = listOf(
                hallazgo("media", "media", "por_revisar"),
                hallazgo("alta", "alta", "por_revisar"),
                hallazgo("info", "informativa", "informativo"),
            ),
        )
        assertEquals(listOf("alta", "media"), estado.porRevisar.map { it.id })
        assertEquals(listOf("info"), estado.informativos.map { it.id })
    }

    @Test
    fun losConteosSalenDelResumenDelNucleo() {
        val estado = HallazgosEstado(
            cargando = false,
            resumen = ResumenPuente(
                instanteEpochMs = 1,
                hallazgosPorRevisar = 2u,
                hallazgosUrgentes = 1u,
                reconocidos = 3u,
                informativos = 4u,
                noComprobables = 0u,
                incompleta = false,
                appsConAccesosSensibles = 0u,
            ),
        )
        assertEquals(2, estado.conteoPorRevisar)
        assertEquals(4, estado.conteoInformativos)
        assertEquals(3, estado.conteoReconocidos)
    }

    private fun hallazgo(id: String, gravedad: String, estado: String) = HallazgoPuente(
        id = id,
        tipo = "app",
        estado = estado,
        gravedad = gravedad,
        titulo = id,
        detalle = id,
        paquete = null,
        nombreApp = null,
        abreAlertaEspia = false,
    )
}
