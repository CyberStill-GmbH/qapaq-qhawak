package pe.qapaq.qhawak.deteccion.recolector

import java.io.File
import java.io.IOException
import java.util.Collections
import kotlin.concurrent.thread
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class AlmacenEnArchivoTest {
    @get:Rule
    val carpeta = TemporaryFolder()

    private val almacen by lazy { AlmacenEnArchivo(carpeta.root) }

    @Test
    fun `guarda reemplaza y borra`() {
        assertNull(almacen.leer())
        almacen.guardar(ByteArray(100) { 1 })
        almacen.guardar(byteArrayOf(2))
        assertArrayEquals(byteArrayOf(2), almacen.leer())
        assertEquals(1, carpeta.root.list()!!.size)
        almacen.borrar()
        assertNull(almacen.leer())
        almacen.borrar()
    }

    @Test
    fun `un guardado interrumpido no altera lo anterior`() {
        almacen.guardar(byteArrayOf(1))
        File(carpeta.root, "linea-base.json.nuevo").writeBytes(byteArrayOf(9, 9))
        assertArrayEquals(byteArrayOf(1), almacen.leer())
        almacen.guardar(byteArrayOf(2))
        assertArrayEquals(byteArrayOf(2), almacen.leer())
    }

    @Test
    fun `no poder leer es un error y no una linea base vacia`() {
        File(carpeta.root, "linea-base.json").mkdir()
        assertThrows(IOException::class.java) { almacen.leer() }
        assertThrows(IOException::class.java) { AlmacenEnArchivo(File(carpeta.root, "no-existe")).leer() }
    }

    @Test
    fun `un archivo enorme se lee solo hasta pasar el maximo`() {
        val maximo = 8 * 1024 * 1024
        File(carpeta.root, "linea-base.json").writeBytes(ByteArray(maximo + 1000))
        assertEquals(maximo + 1, almacen.leer()!!.size)
        assertThrows(IOException::class.java) { almacen.guardar(ByteArray(maximo + 1)) }
    }

    @Test
    fun `dos instancias no se pisan`() {
        val errores = Collections.synchronizedList(mutableListOf<Throwable>())
        val hilos = List(4) { n ->
            thread {
                val propio = AlmacenEnArchivo(carpeta.root)
                repeat(50) {
                    runCatching {
                        propio.guardar(ByteArray(5_000) { n.toByte() })
                        val leido = propio.leer()!!
                        assertEquals(5_000 to 1, leido.size to leido.distinct().size)
                    }.onFailure(errores::add)
                }
            }
        }
        hilos.forEach(Thread::join)
        assertEquals(emptyList<Throwable>(), errores)
    }
}
