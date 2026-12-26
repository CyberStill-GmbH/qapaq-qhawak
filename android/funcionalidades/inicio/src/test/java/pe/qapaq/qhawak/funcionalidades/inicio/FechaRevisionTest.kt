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

    @Test
    fun elCambioDeDiaPasaDeHoyAAyerEnLaZonaDelTelefono() {
        val zona = ZoneId.of("America/Lima")
        val locale = Locale("es", "PE")
        val revision = java.time.ZonedDateTime.of(2026, 12, 16, 9, 41, 0, 0, zona).toInstant().toEpochMilli()
        val mismoDia = java.time.ZonedDateTime.of(2026, 12, 16, 23, 50, 0, 0, zona).toInstant().toEpochMilli()
        val diaSiguiente = java.time.ZonedDateTime.of(2026, 12, 17, 0, 10, 0, 0, zona).toInstant().toEpochMilli()
        val hoy = formatearUltimaRevision(revision, mismoDia, zona, locale, "Hoy, %1\$s", "Ayer, %1\$s")
        val ayer = formatearUltimaRevision(revision, diaSiguiente, zona, locale, "Hoy, %1\$s", "Ayer, %1\$s")
        assertTrue(hoy.startsWith("Hoy,"))
        assertTrue(ayer.startsWith("Ayer,"))
        assertTrue(ayer.contains("09:41"))
    }

    @Test
    fun laMismaHoraUtcCambiaDeDiaSegunLaZona() {
        val instante = java.time.ZonedDateTime.of(2026, 12, 17, 4, 0, 0, 0, ZoneId.of("UTC")).toInstant().toEpochMilli()
        val ahora = java.time.ZonedDateTime.of(2026, 12, 17, 6, 0, 0, 0, ZoneId.of("UTC")).toInstant().toEpochMilli()
        val lima = formatearUltimaRevision(instante, ahora, ZoneId.of("America/Lima"), Locale("es", "PE"), "Hoy, %1\$s", "Ayer, %1\$s")
        val utc = formatearUltimaRevision(instante, ahora, ZoneId.of("UTC"), Locale("es", "PE"), "Hoy, %1\$s", "Ayer, %1\$s")
        assertTrue(lima.startsWith("Ayer,"))
        assertTrue(utc.startsWith("Hoy,"))
    }
}
