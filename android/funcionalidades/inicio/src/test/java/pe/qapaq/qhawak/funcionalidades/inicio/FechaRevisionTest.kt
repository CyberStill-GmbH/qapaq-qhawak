package pe.qapaq.qhawak.funcionalidades.inicio

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.time.ZoneId
import java.util.Locale

class FechaRevisionTest {
    @Test
    fun formateaHoyConHoraDelInstante() {
        val zona = ZoneId.of("America/Lima")
        val instante = java.time.ZonedDateTime.of(2026, 12, 16, 9, 41, 0, 0, zona).toInstant().toEpochMilli()
        val texto = formatearUltimaRevision(instante, instante, zona, Locale("es", "PE"), "Hoy, %1\$s", "Ayer, %1\$s")
        assertTrue(texto.startsWith("Hoy,"))
        assertTrue(texto.contains("09:41"))
        assertEquals(true, esHoy(instante, instante, zona))
    }
}
