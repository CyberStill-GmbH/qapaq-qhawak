package pe.qapaq.qhawak

import android.app.Dialog
import android.content.Intent
import android.content.pm.ApplicationInfo
import android.net.Uri
import android.provider.Settings
import android.view.WindowManager
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import pe.qapaq.qhawak.adaptadores.sistema.RecolectorObservacion
import pe.qapaq.qhawak.adaptadores.sistema.resolverAjustes
import pe.qapaq.qhawak.core.puente.PuenteNucleo
import kotlinx.coroutines.runBlocking

@RunWith(AndroidJUnit4::class)
class RevisionInstrumentadaTest {
    @Test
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
        }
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
        val inicio = requireNotNull(contexto.packageManager.getLaunchIntentForPackage(contexto.packageName))
        ActivityScenario.launch<MainActivity>(inicio).use { escenario ->
            escenario.onActivity { actividad ->
                assertTrue(actividad.findViewById<android.view.View>(android.R.id.content).isShown)
            }
        }
    }

    @Test
    fun recolectaElPerfilYElNucleoDevuelveResumen() {
        val contexto = InstrumentationRegistry.getInstrumentation().targetContext
        val observacion = runBlocking { RecolectorObservacion(contexto).recolectar(System.currentTimeMillis()) }
        assertTrue(observacion.apps.any { it.paquete == contexto.packageName })
        val resumen = runBlocking { PuenteNucleo.ejecutarRevision(observacion) }
        val otra = runBlocking { PuenteNucleo.obtenerResumen() }
        assertEquals(resumen, otra)
        assertTrue(observacion.certificadoPropioSha256.length == 64)
    }
}
