package pe.qapaq.qhawak

import android.app.Dialog
import android.content.Intent
import android.content.pm.ApplicationInfo
import android.net.Uri
import android.provider.Settings
import android.view.WindowManager
import android.view.accessibility.AccessibilityNodeInfo
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.async
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test
import org.junit.runner.RunWith
import pe.qapaq.qhawak.adaptadores.almacenamiento.PreferenciasLocales
import pe.qapaq.qhawak.adaptadores.sistema.RecolectorObservacion
import pe.qapaq.qhawak.adaptadores.sistema.resolverAjustes
import pe.qapaq.qhawak.core.puente.PuenteNucleo

@RunWith(AndroidJUnit4::class)
class RevisionInstrumentadaTest {
    @Test
    fun guardaYLeeLaBienvenida() = runBlocking {
        val contexto = InstrumentationRegistry.getInstrumentation().targetContext.applicationContext
        val preferencias = PreferenciasLocales(contexto)
        preferencias.marcarBienvenidaVista(false)
        assertFalse(preferencias.bienvenidaVista())
        preferencias.marcarBienvenidaVista(true)
        assertTrue(preferencias.bienvenidaVista())
    }

    @Test
    fun unaRevisionCanceladaLiberaElHiloDeConsulta() = runBlocking {
        val contexto = InstrumentationRegistry.getInstrumentation().targetContext
        val trabajo = async(start = CoroutineStart.LAZY) {
            RecolectorObservacion(contexto).recolectar(System.currentTimeMillis())
        }
        trabajo.cancel()
        try {
            trabajo.await()
            fail("La revisión cancelada no debe devolver un perfil")
        } catch (_: CancellationException) {
        }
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
    fun conservaLasLetrasOriginalesYQuitaLosControlesDeDireccion() = runBlocking {
        val contexto = InstrumentationRegistry.getInstrumentation().targetContext
        val controles = "\u061c\u200e\u200f\u202a\u202b\u202c\u202d\u202e\u2066\u2067\u2068\u2069"
        val observacion = RecolectorObservacion(contexto).recolectar(System.currentTimeMillis()).let { base ->
            val propia = base.apps.first { it.paquete == contexto.packageName }
            base.copy(
                apps = base.apps + propia.copy(
                    paquete = "pe.qapaq.prueba",
                    etiqueta = "Árbol ${controles}العربية\nOtro título",
                    sistema = false,
                    instalador = null,
                ),
            )
        }
        PuenteNucleo.ejecutarRevision(observacion)
        val hallazgos = PuenteNucleo.listarHallazgos()
        val origen = hallazgos.single { it.id == "origen:pe.qapaq.prueba" }
        assertEquals("Árbol العربية", origen.titulo)
        assertFalse(origen.titulo.contains('\n'))
    }

    @Test
    fun inicioNoDejaFlagSecureFijoYElMecanismoCubreDialogos() {
        val contexto = InstrumentationRegistry.getInstrumentation().targetContext
        val inicio = requireNotNull(contexto.packageManager.getLaunchIntentForPackage(contexto.packageName))
        ActivityScenario.launch<MainActivity>(inicio).use { escenario ->
            escenario.onActivity { actividad ->
                assertTrue(!actividad.window.tieneVentanaSegura())
                actividad.window.aplicarVentanaSegura(true)
                assertTrue(actividad.window.tieneVentanaSegura())
                val dialogo = Dialog(actividad)
                dialogo.aplicarVentanaSegura(true)
                assertTrue(
                    requireNotNull(dialogo.window).attributes.flags and WindowManager.LayoutParams.FLAG_SECURE != 0,
                )
                dialogo.aplicarVentanaSegura(false)
                actividad.window.aplicarVentanaSegura(false)
                assertTrue(!actividad.window.tieneVentanaSegura())
            }
        }
    }

    @Test
    fun abreDesdeElLanzadorYPresentaLaMarca() {
        val contexto = InstrumentationRegistry.getInstrumentation().targetContext
        runBlocking { PreferenciasLocales(contexto).marcarBienvenidaVista() }
        val inicio = requireNotNull(contexto.packageManager.getLaunchIntentForPackage(contexto.packageName))
        assertEquals(Intent.ACTION_MAIN, inicio.action)
        ActivityScenario.launch<MainActivity>(inicio).use {
            val automatizacion = InstrumentationRegistry.getInstrumentation().uiAutomation
            val limite = System.nanoTime() + 15_000_000_000L
            var visible = false
            var ultimoArbol = "sin ventana activa"
            while (!visible && System.nanoTime() < limite) {
                val raiz = automatizacion.rootInActiveWindow
                if (raiz != null) {
                    ultimoArbol = describirArbol(raiz)
                    visible = cabeceraVisible(raiz, "Qapaq Qhawak") && cabeceraDeInicio(raiz)
                }
                if (!visible) {
                    InstrumentationRegistry.getInstrumentation().waitForIdleSync()
                    Thread.sleep(50)
                }
            }
            if (!visible) {
                throw AssertionError(
                    "La cabecera debe ser visible al abrir la actividad\n$ultimoArbol\n${logcatReciente()}",
                )
            }
        }
    }

    @Test
    fun recolectaElPerfilYElNucleoDevuelveResumen() = runBlocking {
        val contexto = InstrumentationRegistry.getInstrumentation().targetContext
        val observacion = RecolectorObservacion(contexto).recolectar(System.currentTimeMillis())
        assertTrue(observacion.apps.any { it.paquete == contexto.packageName })
        assertEquals(contexto.packageName, observacion.paquetePropio)
        assertTrue(observacion.certificadoPropioSha256.length == 64)
        assertFalse(observacion.apps.any { it.paquete == "pe.qapaq.prueba" })
        val resumen = PuenteNucleo.ejecutarRevision(observacion)
        val otra = PuenteNucleo.obtenerResumen()
        assertEquals(resumen, otra)
        val hallazgos = PuenteNucleo.listarHallazgos()
        assertTrue(hallazgos.any { it.id == "depuracion-usb" })
        assertTrue(hallazgos.any { it.id.startsWith("accesibilidad") })
        assertTrue(hallazgos.any { it.id.startsWith("admin") })
        assertTrue(hallazgos.any { it.id.startsWith("remoto") })
        assertTrue(hallazgos.any { it.id.startsWith("origen") })
    }

    @Test
    fun cargaUniffiYConservaLasMarcasDelCatalogo() = runBlocking {
        val marcas = listOf(
            "com.sand.airdroid",
            "com.google.android.marvin.talkback",
            "com.sand.airdroid.auxiliar",
            "pe.qapaq.qhawak",
            "com.sand.airdroid",
        ).map { PuenteNucleo.clasificar(it).toInt() }
        assertEquals(listOf(1, 2, 0, 0, 1), marcas)
    }

    private fun cabeceraVisible(raiz: AccessibilityNodeInfo, texto: String): Boolean {
        if (nodoVisibleConTexto(raiz, texto)) return true
        return raiz.findAccessibilityNodeInfosByText(texto).any { nodo ->
            nodo.text?.toString() == texto && nodo.isVisibleToUser
        }
    }

    private fun nodoVisibleConTexto(nodo: AccessibilityNodeInfo, texto: String): Boolean {
        if (nodo.text?.toString() == texto && nodo.isVisibleToUser) return true
        for (indice in 0 until nodo.childCount) {
            val hijo = nodo.getChild(indice) ?: continue
            if (nodoVisibleConTexto(hijo, texto)) return true
        }
        return false
    }

    private fun cabeceraDeInicio(nodo: AccessibilityNodeInfo): Boolean {
        if (nodo.contentDescription?.toString() == "Avisos" && nodo.isVisibleToUser) return true
        for (indice in 0 until nodo.childCount) {
            val hijo = nodo.getChild(indice) ?: continue
            if (cabeceraDeInicio(hijo)) return true
        }
        return false
    }

    private fun describirArbol(nodo: AccessibilityNodeInfo, nivel: Int = 0): String {
        val texto = nodo.text?.toString().orEmpty()
        val descripcion = nodo.contentDescription?.toString().orEmpty()
        val linea = "${"  ".repeat(nivel)}texto=$texto desc=$descripcion visible=${nodo.isVisibleToUser}"
        val hijos = buildString {
            for (indice in 0 until nodo.childCount) {
                val hijo = nodo.getChild(indice) ?: continue
                append('\n')
                append(describirArbol(hijo, nivel + 1))
            }
        }
        return linea + hijos
    }
}
