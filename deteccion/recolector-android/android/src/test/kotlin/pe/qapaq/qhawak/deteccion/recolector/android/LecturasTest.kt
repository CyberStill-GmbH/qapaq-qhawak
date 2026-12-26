package pe.qapaq.qhawak.deteccion.recolector.android

import org.junit.Assert.assertEquals
import org.junit.Test
import pe.qapaq.qhawak.deteccion.recolector.modelo.Lectura
import pe.qapaq.qhawak.deteccion.recolector.modelo.Motivo

class LecturasTest {
    @Test
    fun `ningun fallo de otra app detiene la lectura`() {
        for (fallo in listOf(IllegalStateException(), Exception(), OutOfMemoryError(), StackOverflowError())) {
            assertEquals(Lectura.NoComprobable(Motivo.ERROR_LECTURA), leer<String> { throw fallo })
        }
        val restringido = Lectura.NoComprobable(Motivo.RESTRINGIDO_POR_SISTEMA)
        assertEquals(restringido, leer<String> { throw SecurityException() })
    }

    @Test
    fun `el parche debe ser una fecha que exista`() {
        assertEquals(Lectura.Presente("2026-10-05"), FuenteDeDispositivoAndroid.parche("2026-10-05"))
        for (malo in listOf(null, "", "2026-02-30", "2026-13-01", "26-1-1", "2026-10-05x")) {
            assertEquals(Lectura.NoComprobable(Motivo.ERROR_LECTURA), FuenteDeDispositivoAndroid.parche(malo))
        }
    }
}
