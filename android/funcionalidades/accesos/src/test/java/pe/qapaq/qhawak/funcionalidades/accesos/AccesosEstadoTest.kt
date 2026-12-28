package pe.qapaq.qhawak.funcionalidades.accesos

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import pe.qapaq.qhawak.core.puente.HallazgoPuente
import pe.qapaq.qhawak.core.puente.ResumenPuente

class AccesosEstadoTest {
    @Test
    fun cuentaAppsDistintasSoloEnCategoriasComprobadas() {
        val estado = AccesosEstado(
            cargando = false,
            resumen = resumen(),
            hallazgos = listOf(
                hallazgo("accesibilidad:a", "pe.uno"),
                hallazgo("accesibilidad:b", "pe.uno"),
                hallazgo("admin:c", "pe.dos"),
                hallazgo("accesibilidad-vacia", null, "correcto"),
            ),
        )
        val accesibilidad = estado.filas.first { it.categoria == CategoriaAcceso.Accesibilidad }
        val camara = estado.filas.first { it.categoria == CategoriaAcceso.Camara }
        assertTrue(accesibilidad.comprobada)
        assertEquals(1, accesibilidad.apps)
        assertFalse(camara.comprobada)
        assertEquals(0, camara.apps)
    }

    @Test
    fun laBusquedaFiltraPorNombre() {
        val lista = ListaCategoriaEstado(
            categoria = CategoriaAcceso.Accesibilidad,
            cargando = false,
            busqueda = "ban",
            apps = listOf(hallazgo("accesibilidad:a", "pe.uno", nombre = "Banco"), hallazgo("accesibilidad:b", "pe.dos", nombre = "Mapas")),
        )
        assertEquals(listOf("Banco"), lista.visibles.map { it.nombreApp })
    }

    private fun resumen() = ResumenPuente(
        instanteEpochMs = 1,
        hallazgosPorRevisar = 1u,
        hallazgosUrgentes = 0u,
        reconocidos = 0u,
        informativos = 0u,
        noComprobables = 0u,
        incompleta = false,
        appsConAccesosSensibles = 2u,
        categoriasAccesosComprobadas = listOf("accesibilidad", "administracion"),
    )

    private fun hallazgo(id: String, paquete: String?, estado: String = "por_revisar", nombre: String = "App") =
        HallazgoPuente(id, "acceso", estado, "media", nombre, "detalle", paquete, nombre, false)
}
