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
    fun `s07_r15 toque tapado`() {
        val tapado = 1
        val enParte = 2
        for (marcas in listOf(tapado, enParte, tapado or enParte)) {
            assertEquals(Lectura.Presente(Unit), ventanaTapada(marcas or 8, 29))
        }
        assertEquals(Lectura.Ausente, ventanaTapada(8, 29))
        // Android 9 no dice si estaba tapada en parte.
        assertEquals(Lectura.Presente(Unit), ventanaTapada(tapado, 28))
        for (marcas in listOf(0, enParte)) {
            assertEquals(Lectura.NoComprobable(Motivo.VERSION_ANDROID), ventanaTapada(marcas, 28))
        }
    }

    @Test
    fun `s11_r03 una lista ilegible deja la duda`() {
        val con = Lectura.Presente(setOf("a.b"))
        val sin = Lectura.Presente(emptySet<String>())
        val ilegible = Lectura.NoComprobable(Motivo.ERROR_LECTURA)
        assertEquals(Lectura.Presente(Unit), estaEnAlguna(listOf(ilegible, con), "a.b"))
        assertEquals(ilegible, estaEnAlguna(listOf(sin, ilegible), "a.b"))
        assertEquals(Lectura.Ausente, estaEnAlguna(listOf(sin, con, Lectura.Ausente), "a.c"))
    }

    @Test
    fun `s08_r12 otro perfil deja la duda`() {
        val si = Lectura.Presente(Unit)
        val duda = Lectura.NoComprobable(Motivo.RESTRINGIDO_POR_SISTEMA)
        val ilegible = Lectura.NoComprobable(Motivo.ERROR_LECTURA)
        assertEquals(Lectura.Ausente, FuenteDeDispositivoAndroid.enEstePerfil(Lectura.Ausente, Lectura.Presente(1)))
        assertEquals(duda, FuenteDeDispositivoAndroid.enEstePerfil(Lectura.Ausente, Lectura.Presente(2)))
        assertEquals(duda, FuenteDeDispositivoAndroid.enEstePerfil(Lectura.Ausente, ilegible))
        assertEquals(si, FuenteDeDispositivoAndroid.enEstePerfil(si, Lectura.Presente(2)))
    }

    @Test
    fun `s08_r03 certificado añadido`() {
        assertEquals(false, FuenteDeDispositivoAndroid.hayAnadidos(sequenceOf()))
        assertEquals(false, FuenteDeDispositivoAndroid.hayAnadidos(sequenceOf("system:00673b5b.0", "system:user:1.0")))
        assertEquals(true, FuenteDeDispositivoAndroid.hayAnadidos(sequenceOf("system:00673b5b.0", "user:9a5ba575.0")))
    }

    @Test
    fun `el parche debe ser una fecha que exista`() {
        assertEquals(Lectura.Presente("2026-10-05"), FuenteDeDispositivoAndroid.parche("2026-10-05"))
        for (malo in listOf(null, "", "2026-02-30", "2026-13-01", "26-1-1", "2026-10-05x")) {
            assertEquals(Lectura.NoComprobable(Motivo.ERROR_LECTURA), FuenteDeDispositivoAndroid.parche(malo))
        }
    }
}
