package pe.qapaq.qhawak.core.navegacion

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class PoliticaVentanaSeguraTest {
    @Test
    fun activaSoloEnSesionAlertaYVincular() {
        assertTrue(PoliticaVentanaSegura.requiere(PoliticaVentanaSegura.SESION))
        assertTrue(PoliticaVentanaSegura.requiere(PoliticaVentanaSegura.ALERTA))
        assertTrue(PoliticaVentanaSegura.requiere(PoliticaVentanaSegura.VINCULAR))
        assertTrue(PoliticaVentanaSegura.requiere("sesion/ayuda"))
        assertFalse(PoliticaVentanaSegura.requiere(Rutas.INICIO))
        assertFalse(PoliticaVentanaSegura.requiere(Rutas.HALLAZGOS))
        assertFalse(PoliticaVentanaSegura.requiere(Rutas.ACCESOS))
        assertFalse(PoliticaVentanaSegura.requiere(Rutas.AJUSTES))
        assertFalse(PoliticaVentanaSegura.requiere(null))
        assertTrue(PoliticaVentanaSegura.requiere(Rutas.ALERTA))
        assertFalse(PoliticaVentanaSegura.requiere("provisional/Avisos"))
        assertFalse(PoliticaVentanaSegura.requiere(Rutas.AVISOS))
        assertFalse(PoliticaVentanaSegura.requiere(Rutas.SPLASH))
        assertFalse(PoliticaVentanaSegura.requiere(Rutas.BIENVENIDA))
        assertFalse(PoliticaVentanaSegura.requiere(Rutas.GESTIONADA))
    }
}
