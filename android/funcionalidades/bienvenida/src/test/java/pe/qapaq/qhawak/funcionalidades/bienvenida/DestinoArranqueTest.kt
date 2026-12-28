package pe.qapaq.qhawak.funcionalidades.bienvenida

import org.junit.Assert.assertEquals
import org.junit.Test
import pe.qapaq.qhawak.core.navegacion.Rutas

class DestinoArranqueTest {
    @Test
    fun primeraVezAbreBienvenida() {
        assertEquals(Rutas.BIENVENIDA, destinoTrasSplash(false))
    }

    @Test
    fun bienvenidaVistaAbreInicio() {
        assertEquals(Rutas.INICIO, destinoTrasSplash(true))
    }
}
