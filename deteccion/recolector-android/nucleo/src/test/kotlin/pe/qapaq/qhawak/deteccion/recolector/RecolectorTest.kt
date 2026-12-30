package pe.qapaq.qhawak.deteccion.recolector

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Test
import pe.qapaq.qhawak.deteccion.recolector.modelo.Lectura
import pe.qapaq.qhawak.deteccion.recolector.modelo.Motivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionApp
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionDispositivo

class RecolectorTest {
    private val recibidas = mutableListOf<String>()
    private var telefonos = 0
    private var ahora = 0L
    private var completa = true
    private var delicadas = emptySet<String>()

    private val receptor = object : Receptor {
        override fun dispositivo(observacion: ObservacionDispositivo) {
            telefonos++
        }

        override fun app(observacion: ObservacionApp, avance: Int, total: Int) {
            recibidas += "${observacion.paquete} $avance/$total"
        }
    }

    private val recolector = Recolector(
        apps = { _, solo ->
            ahora += 500 // Listar no consume el límite.
            object : VistaDeApps {
                override val paquetes = solo ?: setOf("c.c", "a.a", "b.b")
                override val completa = this@RecolectorTest.completa
                override val sinDescribir = 0
                override val delicadas = this@RecolectorTest.delicadas
                override val sinFicha = 2

                // Cada app tarda 10 ms. «b.b» se desinstala durante la recolección.
                override fun observar(paquete: String): ObservacionApp? {
                    ahora += 10
                    return if (paquete == "b.b") null else ObservacionApp.noComprobable(paquete, Motivo.ERROR_LECTURA)
                }
            }
        },
        dispositivo = { ObservacionDispositivo(35, Lectura.NoComprobable(Motivo.ERROR_LECTURA), emptyMap()) },
        reloj = { ahora },
    )

    @Test
    fun `entrega las apps en orden y quita del inventario la que se desinstalo`() {
        val resumen = recolector.recolectar(receptor, { false }, 1_000)
        assertEquals(Resumen(Final.COMPLETA, setOf("a.a", "c.c"), emptySet(), 0, 2), resumen)
        assertEquals(listOf("a.a 1/3", "c.c 3/3"), recibidas)
        assertEquals(1, telefonos)
    }

    @Test
    fun `s09_r04 primero lo pendiente y lo delicado`() {
        delicadas = setOf("c.c")
        recolector.recolectar(receptor, { false }, 1_000)
        assertEquals(listOf("c.c 1/3", "a.a 2/3"), recibidas)
        recibidas.clear()
        delicadas = setOf("a.a")
        recolector.recolectar(receptor, { false }, 1_000, primero = setOf("c.c"))
        assertEquals(listOf("c.c 1/3", "a.a 2/3"), recibidas)
    }

    @Test
    fun `al cancelar conserva lo entregado y dice que falta`() {
        val resumen = recolector.recolectar(receptor, { recibidas.isNotEmpty() }, 1_000)
        assertEquals(Final.CANCELADA, resumen.final)
        assertEquals(setOf("b.b", "c.c"), resumen.pendientes)
        assertEquals(listOf("a.a 1/3"), recibidas)
    }

    @Test
    fun `cancelar antes de empezar no lee nada`() {
        val resumen = recolector.recolectar(receptor, { true }, 1_000)
        assertEquals(setOf("a.a", "b.b", "c.c"), resumen.pendientes)
        assertEquals(0, telefonos + recibidas.size)
    }

    @Test
    fun `el tiempo agotado deja pendientes que se pueden pedir despues`() {
        val primera = recolector.recolectar(receptor, { false }, 20)
        assertEquals(Resumen(Final.TIEMPO_AGOTADO, setOf("a.a", "c.c"), setOf("c.c"), 0, 2), primera)
        val segunda = recolector.recolectar(receptor, { false }, 1_000, solo = primera.pendientes)
        assertEquals(Final.COMPLETA, segunda.final)
        assertEquals(listOf("a.a 1/3", "c.c 1/1"), recibidas)
        assertEquals(1, telefonos)
    }

    @Test
    fun `una lista parcial no se ofrece como inventario`() {
        completa = false
        assertNull(recolector.recolectar(receptor, { false }, 1_000).inventario)
    }

    @Test
    fun `sin lista de apps queda el estado del telefono`() {
        val telefono = ObservacionDispositivo(35, Lectura.Ausente, emptyMap())
        val sinLista = Recolector({ _, _ -> throw InventarioIlegible() }, { telefono }, { 0 })
        assertThrows(InventarioIlegible::class.java) { sinLista.recolectar(receptor, { false }, 1_000) }
        assertEquals(1, telefonos)
    }
}
