package pe.qapaq.qhawak

import android.provider.Settings
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** Reglas de interpretación del informe, sin dispositivo. Cada prueba cita el requisito que cubre. */
class ReglasTest {
    @Test
    fun fn01_unoEsActivoYRequiereRevisionEnOpcionesDeDesarrollador() {
        val h = interruptor("Depuración USB", "1", ceroVisible = true)
        assertEquals(Estado.REVISAR, h.estado)
        assertEquals(Settings.ACTION_APPLICATION_DEVELOPMENT_SETTINGS, h.destino?.accion)
    }

    @Test
    fun fn01_ceroFiableEsCorrectoYSinAccion() {
        val h = interruptor("Depuración USB", "0", ceroVisible = true)
        assertEquals(Estado.CORRECTO, h.estado)
        assertNull(h.destino)
    }

    @Test
    fun fn01_ceroEnmascaradoAusenteOImprevistoQuedaSinVerificar() {
        for ((valor, ceroVisible) in listOf("0" to false, null to true, "2" to true, "" to true, " 1" to true)) {
            val h = interruptor("Depuración USB", valor, ceroVisible)
            assertEquals("valor=$valor", Estado.DESCONOCIDO, h.estado)
            assertEquals(DESARROLLO, h.destino)
        }
    }

    @Test
    fun fn01_elCeroDejaDeSerFiableDesdeLaApi37() {
        assertTrue(ceroUsbFiable(26))
        assertTrue(ceroUsbFiable(36))
        assertFalse(ceroUsbFiable(37))
        assertFalse(ceroUsbFiable(40))
    }

    @Test
    fun fn02_antesDeAndroid11SeExplicaElRequisitoDeVersion() {
        val h = wifiNoDisponible()
        assertEquals(Estado.INFORMATIVO, h.estado)
        assertTrue(h.detalle.contains("Android 11"))
        assertNull(h.destino)
    }

    @Test
    fun fn03_servicioDelCatalogoEsInformativoYElAjenoPideRevision() {
        val conocido = servicioAccesibilidad("TalkBack", "com.google.android.marvin.talkback",
            "com.google.android.marvin.talkback.TalkBackService", Marca.ACCESIBILIDAD)
        val ajeno = servicioAccesibilidad("Prueba", "pe.ejemplo.lector", "pe.ejemplo.lector.Servicio", Marca.NINGUNA)
        assertEquals(Estado.INFORMATIVO, conocido.estado)
        assertEquals(Estado.REVISAR, ajeno.estado)
        assertTrue(ajeno.detalle.startsWith("pe.ejemplo.lector/pe.ejemplo.lector.Servicio\n"))
        assertEquals(ACCESIBILIDAD, conocido.destino)
        assertEquals(ACCESIBILIDAD, ajeno.destino)
    }

    @Test
    fun fn03_unServicioDeControlRemotoPideRevision() {
        val h = servicioAccesibilidad("AnyDesk", "com.anydesk.anydeskandroid", "Servicio", Marca.CONTROL_REMOTO)
        assertEquals(Estado.REVISAR, h.estado)
    }

    @Test
    fun fn03_sinCatalogoElServicioQuedaSinVerificar() {
        val h = servicioAccesibilidad("Lector", "pe.ejemplo", "Servicio", null)
        assertEquals(Estado.DESCONOCIDO, h.estado)
        assertEquals(ACCESIBILIDAD, h.destino)
    }

    @Test
    fun fn04_administradorMuestraComponenteYAbreSeguridad() {
        val h = administrador("MDM", "pe.ejemplo/.Receptor")
        assertEquals(Estado.REVISAR, h.estado)
        assertEquals(Settings.ACTION_SECURITY_SETTINGS, h.destino?.accion)
        assertTrue(h.detalle.startsWith("pe.ejemplo/.Receptor\n"))
    }

    @Test
    fun fn05_soloLaMarcaDeControlRemotoCuenta() {
        assertTrue(esControlRemoto(Marca.CONTROL_REMOTO))
        assertTrue(esControlRemoto(Marca.CONTROL_REMOTO or Marca.ACCESIBILIDAD))
        assertFalse(esControlRemoto(Marca.ACCESIBILIDAD))
        assertFalse(esControlRemoto(Marca.NINGUNA))
    }

    @Test
    fun fn05_controlRemotoAbreLaFichaDeLaApp() {
        val h = controlRemoto("AnyDesk", "com.anydesk.anydeskandroid")
        assertEquals(Estado.REVISAR, h.estado)
        assertEquals(Destino(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, "com.anydesk.anydeskandroid"), h.destino)
    }

    @Test
    fun fn06_googlePlayQuedaFueraDeLosHallazgos() {
        assertNull(origen("App", "pe.ejemplo", INSTALADOR_PLAY))
    }

    @Test
    fun fn06_otraTiendaSeIdentificaPorNombre() {
        val h = origen("App", "pe.ejemplo", "com.sec.android.app.samsungapps")!!
        assertEquals(Estado.REVISAR, h.estado)
        assertTrue(h.detalle.contains("com.sec.android.app.samsungapps"))
        assertEquals(detallesDe("pe.ejemplo"), h.destino)
    }

    @Test
    fun fn06_instaladorAusenteQuedaSinVerificar() {
        for (instalador in listOf(null, "", "  ")) {
            val h = origen("App", "pe.ejemplo", instalador)!!
            assertEquals(Estado.DESCONOCIDO, h.estado)
            assertEquals(detallesDe("pe.ejemplo"), h.destino)
        }
    }

    @Test
    fun fn06_sinHallazgosIndicaCuantasAppsSeConsultaron() {
        val h = origenSinHallazgos(12).single()
        assertEquals(Estado.CORRECTO, h.estado)
        assertTrue(h.detalle.contains("12"))
    }

    @Test
    fun fn08_elPieAbreElPermisoDeInstalacionDesconocida() {
        assertEquals(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, INSTALACION_DESCONOCIDA.accion)
        assertNull(INSTALACION_DESCONOCIDA.paquete)
    }

    @Test
    fun nfn05_lecturaIncompletaQuedaSinVerificarConAcceso() {
        val h = indeterminado(APLICACIONES).single()
        assertEquals(Estado.DESCONOCIDO, h.estado)
        assertEquals(APLICACIONES, h.destino)
    }

    @Test
    fun fn07_todoPendienteOSinVerificarTieneDestino() {
        val muestras = listOf(
            interruptor("USB", "1", true), interruptor("USB", null, true),
            servicioAccesibilidad("S", "p", "c", Marca.NINGUNA), servicioAccesibilidad("S", "p", "c", null),
            administrador("A", "p/.c"), controlRemoto("R", "p"), origen("O", "p", null)!!,
            origen("O", "p", "otra")!!, indeterminado(SEGURIDAD).single()
        )
        for (h in muestras.filter { it.estado == Estado.REVISAR || it.estado == Estado.DESCONOCIDO }) {
            assertTrue(h.titulo, h.destino != null)
        }
    }

    @Test
    fun nfn07_elResumenCuentaPendientesYSinVerificar() {
        val informe = listOf(
            Seccion("A", listOf(interruptor("USB", "1", true), interruptor("Wi-Fi", null, true))),
            Seccion("B", sinHallazgos("nada") + wifiNoDisponible()),
            Seccion("C", listOf(controlRemoto("R", "p"), origen("O", "q", null)!!))
        )
        assertEquals(Resumen(pendientes = 2, sinVerificar = 2), resumir(informe))
        assertEquals(Resumen(0, 0), resumir(emptyList()))
    }

    @Test
    fun nfn04_etiquetaQuitaControlesBidiYConservaLetras() {
        val controles = "\u061c\u200e\u200f\u202a\u202b\u202c\u202d\u202e\u2066\u2067\u2068\u2069"
        assertEquals("Árbol العربية", etiquetaVisible("Árbol ${controles}العربية\nOtro título", "pe.p"))
        assertEquals("pe.p", etiquetaVisible(controles, "pe.p"))
        assertEquals("pe.p", etiquetaVisible("  \n visible", "pe.p"))
    }

    @Test
    fun nfn04_etiquetaLargaSeRecortaSinPartirUnSurrogado() {
        assertEquals(100, etiquetaVisible("a".repeat(150), "p").length)
        val conEmoji = "a".repeat(99) + "\uD83D\uDE00"
        assertEquals("a".repeat(99), etiquetaVisible(conEmoji, "p"))
    }

    @Test
    fun nfn04_cadaBotonNombraSuDestino() {
        assertEquals("Abrir Opciones de desarrollador", nombreDestino(DESARROLLO))
        assertEquals("Abrir Accesibilidad", nombreDestino(ACCESIBILIDAD))
        assertEquals("Abrir Seguridad", nombreDestino(SEGURIDAD))
        assertEquals("Abrir Aplicaciones", nombreDestino(APLICACIONES))
        assertEquals("Abrir información de la app", nombreDestino(detallesDe("pe.ejemplo")))
        assertEquals("Revisar permiso de instalación", nombreDestino(INSTALACION_DESCONOCIDA))
        assertEquals("Abrir Ajustes", nombreDestino(Destino(Settings.ACTION_SETTINGS)))
    }

    @Test
    fun fn09_opcionesDeDesarrolladorSiguenLaReglaDelCero() {
        assertEquals(Estado.REVISAR, opcionesDesarrollador("1", true).estado)
        assertEquals(Estado.CORRECTO, opcionesDesarrollador("0", true).estado)
        assertEquals(Estado.DESCONOCIDO, opcionesDesarrollador("0", false).estado)
        assertEquals(Estado.DESCONOCIDO, opcionesDesarrollador(null, true).estado)
        assertEquals(DESARROLLO, opcionesDesarrollador("1", true).destino)
    }

    @Test
    fun fn10_sinBloqueoDePantallaPideRevisionEnSeguridad() {
        assertEquals(Estado.CORRECTO, bloqueoPantalla(true).estado)
        assertNull(bloqueoPantalla(true).destino)
        assertEquals(Estado.REVISAR, bloqueoPantalla(false).estado)
        assertEquals(SEGURIDAD, bloqueoPantalla(false).destino)
        assertEquals(Estado.DESCONOCIDO, bloqueoPantalla(null).estado)
        assertEquals("Bloqueo de pantalla", bloqueoPantalla(null).titulo)
    }

    @Test
    fun fn11_interpretaLaListaDeComponentesHabilitados() {
        assertEquals(emptyList<Pair<String, String>>(), componentesHabilitados(null))
        assertEquals(emptyList<Pair<String, String>>(), componentesHabilitados(""))
        assertEquals(listOf("com.a" to "com.a.Oyente", "org.b" to "x.Y"),
            componentesHabilitados("com.a/.Oyente:org.b/x.Y: :sinbarra:/vacio:com.a/com.a.Oyente"))
    }

    @Test
    fun fn11_clasificaLosOyentesDeNotificaciones() {
        val remoto = oyenteNotificaciones("AnyDesk", "com.anydesk.anydeskandroid", "c", false, Marca.CONTROL_REMOTO)
        val sistema = oyenteNotificaciones("Sistema", "com.android.x", "c", true, Marca.NINGUNA)
        val ajeno = oyenteNotificaciones("Ajeno", "pe.ejemplo", "pe.ejemplo.Oyente", false, null)
        assertEquals(Estado.REVISAR, remoto.estado)
        assertEquals(Estado.INFORMATIVO, sistema.estado)
        assertEquals(Estado.REVISAR, ajeno.estado)
        assertTrue(ajeno.detalle.startsWith("pe.ejemplo/pe.ejemplo.Oyente\n"))
        for (h in listOf(remoto, sistema, ajeno)) assertEquals(NOTIFICACIONES, h.destino)
        assertEquals("Abrir Acceso a notificaciones", nombreDestino(NOTIFICACIONES))
    }

    @Test
    fun fn12_unaVpnActivaPideRevision() {
        assertEquals(Estado.CORRECTO, vpn(false).estado)
        assertEquals(Estado.REVISAR, vpn(true).estado)
        assertEquals(VPN, vpn(true).destino)
        assertEquals(Estado.DESCONOCIDO, vpn(null).estado)
        assertEquals(VPN, vpn(null).destino)
        assertEquals("Abrir VPN", nombreDestino(VPN))
    }
}
