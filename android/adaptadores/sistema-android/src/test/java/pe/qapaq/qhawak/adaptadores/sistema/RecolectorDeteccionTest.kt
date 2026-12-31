package pe.qapaq.qhawak.adaptadores.sistema

import java.io.File
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.async
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import pe.qapaq.qhawak.core.puente.AlmacenPuente
import pe.qapaq.qhawak.core.puente.ArchivoPuente
import pe.qapaq.qhawak.deteccion.recolector.FuenteDeApps
import pe.qapaq.qhawak.deteccion.recolector.InventarioIlegible
import pe.qapaq.qhawak.deteccion.recolector.Recolector
import pe.qapaq.qhawak.deteccion.recolector.VistaDeApps
import pe.qapaq.qhawak.deteccion.recolector.modelo.Lectura
import pe.qapaq.qhawak.deteccion.recolector.modelo.Motivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionApp
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionDispositivo

class RecolectorDeteccionTest {
    @get:Rule
    val carpeta = TemporaryFolder()

    private val nombres = mutableListOf<Boolean>()
    private var hora = 0L
    private val marca by lazy { File(carpeta.root, "revision-en-curso") }

    private val almacen = object : AlmacenPuente {
        override fun leer(archivo: ArchivoPuente): ByteArray? = null
        override fun guardar(archivo: ArchivoPuente, contenido: ByteArray) = Unit
        override fun borrar(archivo: ArchivoPuente) = Unit
    }

    private val vacia = object : VistaDeApps {
        override val paquetes = emptySet<String>()
        override val sinDescribir = 3
        override val sinFicha = 0
        override val delicadas = emptySet<String>()
        override val completa = false
        override fun observar(paquete: String): ObservacionApp? = null
    }

    private fun recolector(fuente: FuenteDeApps) = RecolectorDeteccion(carpeta.root, almacen, { ++hora }) { etiquetas ->
        nombres += etiquetas
        val noSe = Lectura.NoComprobable(Motivo.ERROR_LECTURA)
        Recolector(fuente, { ObservacionDispositivo(35, noSe, emptyMap()) }, { 0 })
    }

    @Before
    fun empezar() = nombres.clear()

    @Test
    fun s13_r12_sin_lista() {
        val sinLista = recolector { _, _ -> throw InventarioIlegible() }
        val error = assertThrows(SinListaDeApps::class.java) { runBlocking { sinLista.recolectar(1) } }
        assertTrue(checkNotNull(error.message).contains("no se revisó nada"))
        assertFalse(marca.exists())
    }

    @Test
    fun s13_r13_tras_un_cierre() = runBlocking {
        val normal = recolector { _, _ -> vacia }
        marca.createNewFile()
        normal.recolectar(1)
        normal.recolectar(2)
        assertEquals(listOf(false, true), nombres)
    }

    @Test
    fun s13_r20_cada_recoleccion_lleva_su_orden() = runBlocking {
        val normal = recolector { _, _ -> vacia }
        val ordenes = List(3) { async { normal.recolectar(1).orden } }.map { it.await() }
        assertEquals(3, ordenes.toSet().size)
        val leida = normal.recolectar(1_798_700_000_000)
        assertTrue(leida.orden > ordenes.max())
        assertEquals(3, leida.sinDescribir)
        assertEquals(null, leida.inventario)
    }

    @Test
    fun cancelarNoEntregaNadaNiDejaLaMarca() {
        assertThrows(CancellationException::class.java) {
            runBlocking {
                lateinit var trabajo: kotlinx.coroutines.Deferred<*>
                val lento = recolector { cancelacion, _ ->
                    trabajo.cancel()
                    assertTrue(cancelacion.cancelada())
                    vacia
                }
                trabajo = async(start = kotlinx.coroutines.CoroutineStart.LAZY) { lento.recolectar(1) }
                trabajo.await()
            }
        }
        assertFalse(marca.exists())
    }
}
