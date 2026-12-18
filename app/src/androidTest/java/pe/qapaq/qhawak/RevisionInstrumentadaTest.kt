package pe.qapaq.qhawak

import android.content.Intent
import android.provider.Settings
import android.view.View
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class RevisionInstrumentadaTest {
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
        val secciones = Inspector(contexto).revisar()
        assertEquals(listOf("Depuración", "Servicios de accesibilidad", "Administración del dispositivo",
            "Control remoto", "Origen de las aplicaciones"), secciones.map { it.titulo })
        assertEquals(listOf("Depuración USB", "Depuración inalámbrica"), secciones.first().elementos.map { it.titulo })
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
        assertArrayEquals(intArrayOf(1, 2, 0, 0, 1), Motor.clasificar(paquetes))
    }
}
