package pe.qapaq.qhawak.core.diseno

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class MovimientoQhawakTest {
    @Test
    fun tokensUsanLasTresDuraciones() {
        assertEquals(150, MovimientoQhawak.rapidoMs)
        assertEquals(220, MovimientoQhawak.normalMs)
        assertEquals(300, MovimientoQhawak.amplioMs)
        assertEquals(MovimientoQhawak.rapidoMs, MovimientoQhawak.cortoMs)
        assertEquals(MovimientoQhawak.normalMs, MovimientoQhawak.medioMs)
        assertEquals(MovimientoQhawak.amplioMs, MovimientoQhawak.largoMs)
    }

    @Test
    fun escalaCeroQuitaLasAnimaciones() {
        assertFalse(animacionesDelSistemaActivas(0f))
        assertTrue(animacionesDelSistemaActivas(1f))
    }

    @Test
    fun splashQuedaPorDebajoDeUnSegundo() {
        assertTrue(MovimientoQhawak.splashMaxMs < 1_000)
    }
}
