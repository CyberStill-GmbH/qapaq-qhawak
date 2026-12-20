package pe.qapaq.qhawak

import android.app.Activity
import android.app.Instrumentation
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.ApplicationInfo
import android.net.Uri
import android.provider.Settings
import android.view.View
import android.widget.TextView
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import java.util.concurrent.CancellationException
import java.util.concurrent.FutureTask
import java.util.concurrent.TimeUnit

@RunWith(AndroidJUnit4::class)
class RevisionInstrumentadaTest {
    @Test
    fun unaRevisionCanceladaLiberaElHiloDeConsulta() {
        val contexto = InstrumentationRegistry.getInstrumentation().targetContext
        val inspector = Inspector(contexto)
        val tarea = FutureTask {
            Thread.currentThread().interrupt()
            try {
                inspector.revisar()
                false
            } catch (_: CancellationException) {
                true
            }
        }
        Thread(tarea).start()
        assertTrue("La revisión debe detenerse antes de consultar el perfil", tarea.get(5, TimeUnit.SECONDS))
    }

    @Test
    @Suppress("DEPRECATION")
    fun dirigeLaNavegacionSoloAComponentesExplicitosDeAjustes() {
        val contexto = InstrumentationRegistry.getInstrumentation().targetContext
        val pm = contexto.packageManager
        val inicioTercero = requireNotNull(pm.getLaunchIntentForPackage(contexto.packageName))
        assertNull(resolverAjustes(pm, inicioTercero))

        val ajustes = requireNotNull(resolverAjustes(pm, Intent(Settings.ACTION_SETTINGS)))
        val componente = requireNotNull(ajustes.component)
        assertTrue(pm.getActivityInfo(componente, 0).applicationInfo.flags and ApplicationInfo.FLAG_SYSTEM != 0)
        assertNull(ajustes.data)

        val uri = Uri.fromParts("package", contexto.packageName, null)
        val detalles = Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, uri)
        assertNull(resolverAjustes(pm, Intent(detalles).setPackage(contexto.packageName)))
        resolverAjustes(pm, detalles)?.let { directo ->
            assertNotNull(directo.component)
            assertEquals(uri, directo.data)
            val principal = Intent(Settings.ACTION_SETTINGS).setPackage(requireNotNull(directo.component).packageName)
            assertNotNull(resolverAjustes(pm, principal))
        }
    }

    @Test
    fun conservaLasLetrasOriginalesYQuitaLosControlesDeDireccion() {
        val controles = "\u061c\u200e\u200f\u202a\u202b\u202c\u202d\u202e\u2066\u2067\u2068\u2069"
        val paquete = "pe.qapaq.prueba"
        assertEquals("Árbol العربية", etiquetaVisible("Árbol ${controles}العربية\nOtro título", paquete))
        assertEquals(paquete, etiquetaVisible(controles, paquete))
    }

    @Test
    fun abreDesdeElLanzadorYPresentaLaRevision() {
        val contexto = InstrumentationRegistry.getInstrumentation().targetContext
        val inicio = requireNotNull(contexto.packageManager.getLaunchIntentForPackage(contexto.packageName))
        assertEquals(Intent.ACTION_MAIN, inicio.action)
        ActivityScenario.launch<MainActivity>(inicio).use { escenario ->
            escenario.onActivity { actividad ->
                val textos = ArrayList<View>()
                actividad.window.decorView.findViewsWithText(textos, "Qapaq Qhawak", View.FIND_VIEWS_WITH_TEXT)
                assertTrue("La cabecera debe ser visible al abrir la actividad", textos.any { it.isShown })
            }
        }
    }

    @Test
    fun consultaElPerfilYAsociaLosPendientesConAjustes() {
        val contexto = InstrumentationRegistry.getInstrumentation().targetContext
        val informe = Inspector(contexto).revisar()
        val secciones = informe.secciones
        @Suppress("DEPRECATION")
        val visibles = contexto.packageManager.getInstalledApplications(0).map { it.packageName }.toSet()
        assertTrue(contexto.packageName in visibles)
        assertEquals(visibles.size, informe.cobertura.appsVisibles)
        assertEquals(visibles.size, informe.cobertura.appsCotejadas)
        assertTrue(informe.cobertura.catalogoConsultado)
        assertEquals(listOf("Depuración", "Bloqueo de pantalla", "Servicios de accesibilidad",
            "Acceso a notificaciones", "Administración del dispositivo", "Red privada virtual", "Control remoto",
            "Origen de las aplicaciones"), secciones.map { it.titulo })
        assertEquals(listOf("Opciones de desarrollador", "Depuración USB", "Depuración inalámbrica"),
            secciones.first().elementos.map { it.titulo })
        // El emulador de CI no tiene bloqueo de pantalla ni VPN: ambas lecturas deben ser concluyentes.
        val keyguard = contexto.getSystemService(android.app.KeyguardManager::class.java)
        assertEquals(if (keyguard.isDeviceSecure) Estado.CORRECTO else Estado.REVISAR,
            secciones[1].elementos.single().estado)
        assertTrue(secciones[5].elementos.single().estado in listOf(Estado.CORRECTO, Estado.REVISAR))
        for (seccion in secciones) {
            assertTrue(seccion.titulo, seccion.elementos.isNotEmpty())
            for (hallazgo in seccion.elementos) {
                assertTrue(hallazgo.titulo, hallazgo.detalle.isNotBlank())
                if (hallazgo.estado in listOf(Estado.DESCONOCIDO, Estado.REVISAR)) {
                    assertNotNull(hallazgo.titulo, hallazgo.destino)
                }
            }
        }
        @Suppress("DEPRECATION")
        val instalador = if (android.os.Build.VERSION.SDK_INT >= 30) {
            contexto.packageManager.getInstallSourceInfo(contexto.packageName).installingPackageName
        } else {
            contexto.packageManager.getInstallerPackageName(contexto.packageName)
        }
        val propia = secciones.last().elementos.singleOrNull { it.destino?.paquete == contexto.packageName }
        when (instalador) {
            null -> assertEquals(Estado.DESCONOCIDO, propia?.estado)
            "com.android.vending" -> assertEquals(null, propia)
            else -> assertEquals(Estado.REVISAR, propia?.estado)
        }
        if (propia != null) assertEquals(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, propia.destino?.accion)
    }

    @Test
    fun cargaLaBibliotecaNativaYConservaElOrdenDelLote() {
        val paquetes = listOf("com.sand.airdroid", "com.google.android.marvin.talkback",
            "com.sand.airdroid.auxiliar", "pe.qapaq.qhawak", "com.sand.airdroid")
        assertArrayEquals(intArrayOf(Marca.CONTROL_REMOTO, Marca.ACCESIBILIDAD, Marca.NINGUNA, Marca.NINGUNA,
            Marca.CONTROL_REMOTO), Motor.clasificar(paquetes))
        assertArrayEquals(IntArray(0), Motor.clasificar(emptyList()))
        assertEquals(mapOf("com.sand.airdroid" to Marca.CONTROL_REMOTO, "pe.qapaq.qhawak" to Marca.NINGUNA),
            Motor.clasificarPorPaquete(listOf("com.sand.airdroid", "pe.qapaq.qhawak", "com.sand.airdroid")))
    }

    @Test
    fun laActividadPublicaUnaRevisionCompleta() {
        val contexto = InstrumentationRegistry.getInstrumentation().targetContext
        val inicio = requireNotNull(contexto.packageManager.getLaunchIntentForPackage(contexto.packageName))
        ActivityScenario.launch<MainActivity>(inicio).use { escenario ->
            val limite = System.currentTimeMillis() + 20_000
            var publicado = false
            while (!publicado && System.currentTimeMillis() < limite) {
                escenario.onActivity { actividad ->
                    val textos = ArrayList<View>()
                    actividad.window.decorView.findViewsWithText(textos, "Última revisión",
                        View.FIND_VIEWS_WITH_TEXT)
                    val cobertura = ArrayList<View>()
                    actividad.window.decorView.findViewsWithText(cobertura, "Apps visibles consultadas",
                        View.FIND_VIEWS_WITH_TEXT)
                    publicado = textos.any { it.isShown } && cobertura.any { it.isShown }
                }
                if (!publicado) Thread.sleep(200)
            }
            assertTrue("La revisión y su cobertura deben publicarse en la cabecera", publicado)
        }
    }

    @Test
    fun confirmaAntesDeAbrirElSelectorYCancelarNoComparteNada() {
        val instrumentacion = InstrumentationRegistry.getInstrumentation()
        val contexto = instrumentacion.targetContext
        val reporte = requireNotNull(ReporteSeguridad.crear(controlRemoto("App de prueba", "pe.ejemplo.app"),
            contexto.getString(R.string.version_catalogo), true))
        val monitor = instrumentacion.addMonitor(IntentFilter(Intent.ACTION_CHOOSER),
            Instrumentation.ActivityResult(Activity.RESULT_CANCELED, null), true)
        try {
            ActivityScenario.launch(MainActivity::class.java).use { escenario ->
                escenario.onActivity { actividad ->
                    val vista = actividad.previsualizar(reporte)
                    assertTrue(vista.isShowing)
                    val mensaje = requireNotNull(vista.findViewById<TextView>(android.R.id.message)).text
                    assertTrue(mensaje.toString().startsWith(reporte.texto))
                    assertTrue(mensaje.contains("No se ha enviado nada"))
                    assertEquals(0, monitor.hits)
                    vista.getButton(android.app.AlertDialog.BUTTON_NEGATIVE).performClick()
                }
                instrumentacion.waitForIdleSync()
                assertEquals(0, monitor.hits)
                escenario.onActivity { actividad ->
                    val vista = actividad.previsualizar(reporte)
                    vista.getButton(android.app.AlertDialog.BUTTON_POSITIVE).performClick()
                }
                instrumentacion.waitForIdleSync()
                assertEquals(1, monitor.hits)
            }
        } finally {
            instrumentacion.removeMonitor(monitor)
        }
    }

    @Test
    @Suppress("DEPRECATION")
    fun elSelectorSoloIncluyeElTextoMostradoSinDestinatariosNiAdjuntos() {
        val contexto = InstrumentationRegistry.getInstrumentation().targetContext
        val reporte = requireNotNull(ReporteSeguridad.crear(controlRemoto("Nombre no compartido", "pe.ejemplo.app"),
            contexto.getString(R.string.version_catalogo), true))
        val chooser = selectorDeReporte(reporte)
        assertEquals(Intent.ACTION_CHOOSER, chooser.action)
        val envio = requireNotNull(chooser.getParcelableExtra<Intent>(Intent.EXTRA_INTENT))
        assertEquals(Intent.ACTION_SEND, envio.action)
        assertEquals("text/plain", envio.type)
        assertEquals(setOf(Intent.EXTRA_TEXT), envio.extras?.keySet())
        assertEquals(reporte.texto, envio.getStringExtra(Intent.EXTRA_TEXT))
        assertNull(envio.component)
        assertNull(envio.getPackage())
        assertNull(envio.data)
        assertNull(envio.clipData)
        assertFalse(envio.flags and Intent.FLAG_GRANT_READ_URI_PERMISSION != 0)
    }
}
