package pe.qapaq.qhawak.adaptadores.almacenamiento

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import pe.qapaq.qhawak.core.puente.ConsejoPuente
import pe.qapaq.qhawak.core.puente.HallazgoPuente
import pe.qapaq.qhawak.core.puente.ResumenPuente

class FormatoRevisionTest {
    private val resumen = ResumenPuente(5, 1u, 1u, 0u, 0u, 0u, true, 1u, listOf("accesibilidad"))

    private fun hallazgo(texto: String, consejo: ConsejoPuente?) =
        HallazgoPuente("ESP-01:a.b", "app", "por_revisar", "alta", texto, texto, "a.b", texto, true, consejo)

    @Test
    fun s13_r10_nombres_hostiles() {
        val nombres = listOf(
            "a|b", "a\nH|x|app|correcto", "\\", "\\n", "\\p\\", "a\\|b\r\nc", "||||||0", "\u0085\u2028x", "1|0|",
        )
        for (nombre in nombres) {
            for (consejo in listOf(null, ConsejoPuente(nombre, nombre, listOf(nombre, "", nombre), true, false))) {
                val revision = RevisionGuardada(resumen, listOf(hallazgo(nombre, consejo), hallazgo("otra", consejo)))
                assertEquals(revision, leerRevision(escribirRevision(revision)))
            }
        }
    }

    @Test
    fun s13_r09_ninguna_categoria_comprobada() {
        val revision = RevisionGuardada(resumen.copy(categoriasAccesosComprobadas = emptyList()), emptyList())
        assertEquals(revision, leerRevision(escribirRevision(revision)))
    }

    @Test
    fun leeLoQueGuardaronLasVersionesAnteriores() {
        val leida = leerRevision("R|5|1|1|0|0|0|0|1|accesibilidad\nH|x|app|por_revisar|alta|T|uno\\ndos|a.b|App|1\n")
        val esperado = HallazgoPuente("x", "app", "por_revisar", "alta", "T", "uno\ndos", "a.b", "App", true)
        assertEquals(listOf(esperado), leida?.hallazgos)
        assertNull(leerRevision(""))
        assertNull(leerRevision("R|x|1|1|0|0|0|0"))
    }
}
