package pe.qapaq.qhawak

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test

/** NFN-03: formato del lote JNI y validación de la respuesta, sin cargar la biblioteca nativa. */
class LoteTest {
    @Test
    fun separaLosIdentificadoresConUnByteCero() {
        val lote = codificarLote(listOf("com.a", "org.b"))
        assertArrayEquals("com.a\u0000org.b".toByteArray(Charsets.UTF_8), lote)
    }

    @Test
    fun rechazaUnIdentificadorQueContieneElSeparador() {
        assertThrows(IllegalArgumentException::class.java) { codificarLote(listOf("com.a\u0000b")) }
    }

    @Test
    fun exigeUnaMarcaPorPaquete() {
        assertThrows(IllegalStateException::class.java) { decodificarMarcas(3, byteArrayOf(0, 1)) }
        assertThrows(IllegalStateException::class.java) { asociarMarcas(listOf("a"), intArrayOf(0, 1)) }
    }

    @Test
    fun conservaElOrdenYLeeLasMarcasSinSigno() {
        assertArrayEquals(intArrayOf(0, 1, 2, 255), decodificarMarcas(4, byteArrayOf(0, 1, 2, -1)))
    }

    @Test
    fun asociaCadaPaqueteConLaMarcaDeSuPosicion() {
        val marcas = asociarMarcas(listOf("com.sand.airdroid", "pe.ejemplo", "com.google.android.marvin.talkback"),
            intArrayOf(Marca.CONTROL_REMOTO, Marca.NINGUNA, Marca.ACCESIBILIDAD))
        assertEquals(mapOf("com.sand.airdroid" to 1, "pe.ejemplo" to 0, "com.google.android.marvin.talkback" to 2),
            marcas)
    }
}
