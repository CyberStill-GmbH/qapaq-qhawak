package pe.qapaq.qhawak.adaptadores.sistema

import org.junit.Assert.assertEquals
import org.junit.Test

class NombreAppTest {
    @Test
    fun quitaControlesYLimitaLaLongitud() {
        assertEquals("Bancooculto", sanitizarNombreApp("Banco\u202Eoculto\nsegunda", "pe.banco"))
        assertEquals("pe.banco", sanitizarNombreApp("\u0000\u200E", "pe.banco"))
        assertEquals(100, sanitizarNombreApp("a".repeat(140), "pe.banco").length)
    }
}
