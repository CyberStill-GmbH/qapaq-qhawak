package pe.qapaq.qhawak

import android.app.UiAutomation
import android.os.ParcelFileDescriptor
import android.os.SystemClock
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createEmptyComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import pe.qapaq.qhawak.adaptadores.almacenamiento.PreferenciasLocales
import pe.qapaq.qhawak.adaptadores.almacenamiento.RepositorioRevisionLocal
import pe.qapaq.qhawak.adaptadores.sistema.AlmacenesDeteccion
import pe.qapaq.qhawak.adaptadores.sistema.RecolectorDeteccion
import pe.qapaq.qhawak.adaptadores.sistema.mirarRetirada
import pe.qapaq.qhawak.core.puente.CanalPuente
import pe.qapaq.qhawak.core.puente.CasosNucleo
import pe.qapaq.qhawak.core.puente.FalloNucleo
import pe.qapaq.qhawak.core.puente.PuenteNucleo
import uniffi.qhawak.EventoFfi

/** El motor nuevo, de principio a fin, con una app inofensiva instalada de verdad. */
@RunWith(AndroidJUnit4::class)
class DeteccionInstrumentadaTest {
    @get:Rule
    val compose = createEmptyComposeRule()

    private val instrumentacion = InstrumentationRegistry.getInstrumentation()
    private val contexto = instrumentacion.targetContext.applicationContext
    private val revision = RepositorioRevisionLocal(contexto)
    private val casos = CasosNucleo(AlmacenesDeteccion(contexto))

    @Before
    fun instalar() {
        runBlocking {
            SecuenciaRevision.borrarDatos(contexto, revision)
            PreferenciasLocales(contexto).marcarBienvenidaVista()
        }
        assertTrue(shell("pm install -t -r /data/local/tmp/qhawak-sintetica.apk").contains("Success"))
        darAcceso()
    }

    @After
    fun retirar() {
        quitarAcceso()
        shell("pm uninstall $SINTETICA")
        runBlocking { SecuenciaRevision.borrarDatos(contexto, revision) }
    }

    @Test
    fun s13_r18_recorrido_completo() {
        // Revisar y ver el resultado, como lo hace la persona.
        ActivityScenario.launch(MainActivity::class.java).use {
            compose.esperarHasta { compose.onAllNodesWithText("Revisar ahora").fetchSemanticsNodes().isNotEmpty() }
            compose.onNodeWithText("Revisar ahora").performScrollTo().performClick()
            // Como la app: leer el archivo sin el cerrojo, mientras se crea por primera vez, puede fallar.
            compose.esperarHasta(60_000) {
                runBlocking { SecuenciaRevision.restaurar(revision)?.second.orEmpty().any { it.id == ESPIA } }
            }
            compose.esperarHasta(15_000) {
                compose.onAllNodesWithContentDescription("Hallazgos").fetchSemanticsNodes().isNotEmpty()
            }
            compose.onNodeWithContentDescription("Hallazgos").performClick()
            compose.esperarHasta(15_000) {
                compose.onAllNodes(hasText("Su nombre de paquete coincide", substring = true))
                    .fetchSemanticsNodes().isNotEmpty()
            }
        }
        runBlocking { responder() }
    }

    private suspend fun responder() {
        val hallazgos = revision.leer().hallazgos
        val espia = hallazgos.single { it.id == ESPIA }
        assertEquals("por_revisar", espia.estado)
        assertFalse("el nombre de paquete no basta para la alerta", espia.abreAlertaEspia)
        val acceso = hallazgos.find { it.id == "accesibilidad:$SINTETICA" }
        assertNotNull("Android tiene «${accesos()}» y la lista ${hallazgos.map { it.id }}", acceso)
        assertEquals(espia.consejo?.pasos, acceso?.consejo?.pasos)
        val guia = PuenteNucleo.obtenerGuia(ESPIA, "android")
        assertEquals(espia.consejo?.pasos, guia.pasos)
        assertNull("llevaría a la ficha donde se desinstala", guia.paquete)
        falla { PuenteNucleo.reconocer(ESPIA) }

        // Abrir un caso, abandonarlo y retomarlo.
        falla { casos.abrir(SINTETICA, emptyList(), true) }
        val canal = CanalPuente("Canal de prueba", "000", "2026-12-31")
        assertEquals("pedir_ayuda", casos.abrir(SINTETICA, listOf(canal), true).paso)
        val avanzado = casos.avanzar(SINTETICA, EventoFfi.AyudaRecibida)
        revisar()
        assertEquals(avanzado.paso, casos.retomar(SINTETICA).paso)

        // La persona la quita. Aquí lo hace la prueba.
        quitarAcceso()
        assertTrue(shell("pm uninstall $SINTETICA").contains("Success"))
        val retirada = System.currentTimeMillis()
        revisar()
        assertFalse(PuenteNucleo.siguePresente(ESPIA))
        val comprobacion = casos.comprobarRetirada(SINTETICA, mirarRetirada(contexto, SINTETICA, retirada))
        assertNotEquals(comprobacion.toString(), "sigue_presente", comprobacion.resultado)

        // Borrar los datos.
        val archivos = listOf("linea-base.json", "casos.json").map { File(contexto.noBackupFilesDir, it) }
        assertTrue(archivos.all(File::exists))
        SecuenciaRevision.borrarDatos(contexto, revision)
        assertFalse(archivos.any(File::exists))
        assertNull(revision.leer().resumen)
        falla { PuenteNucleo.obtenerResumen() }
        falla { casos.retomar(SINTETICA) }
    }

    @Test
    fun s13_r06_en_un_telefono_real_hay_un_solo_aviso_de_lo_no_comprobado() = runBlocking {
        val observacion = RecolectorDeteccion(contexto).recolectar(System.currentTimeMillis())
        assertNotNull(observacion.dispositivo)
        assertNotNull("Android dio la lista completa", observacion.inventario)
        assertEquals(emptyList<String>(), observacion.pendientes)
        PuenteNucleo.ejecutarRevision(observacion)
        val hallazgos = PuenteNucleo.listarHallazgos()
        assertTrue(hallazgos.count { it.estado == "no_comprobable" } <= 1)
        assertTrue(hallazgos.none { it.estado == "correcto" })
        assertTrue(hallazgos.any { it.id == "reglas" })
        // De las apps de un teléfono de fábrica no debe avisar.
        assertEquals(listOf(ESPIA), hallazgos.filter { it.tipo == "app" }.map { it.id })
    }

    private suspend fun revisar() {
        SecuenciaRevision.revisar(RecolectorDeteccion(contexto).recolectar(System.currentTimeMillis()), revision)
    }

    private suspend fun falla(accion: suspend () -> Any) {
        try {
            accion()
        } catch (_: FalloNucleo) {
            return
        }
        fail("Tenía que fallar")
    }

    /** Al instalar o desinstalar, Android reescribe esta lista un poco después y puede quitar lo recién puesto. */
    private fun darAcceso() {
        val limite = SystemClock.elapsedRealtime() + 20_000
        var seguidas = 0
        while (seguidas < 10) {
            assertTrue("Android no conserva el acceso", SystemClock.elapsedRealtime() < limite)
            if (SINTETICA in accesos()) {
                seguidas++
            } else {
                seguidas = 0
                shell("settings put secure enabled_accessibility_services $SERVICIO")
                shell("settings put secure accessibility_enabled 1")
            }
            SystemClock.sleep(200)
        }
    }

    private fun accesos(): String = shell("settings get secure enabled_accessibility_services")

    private fun quitarAcceso() {
        shell("settings delete secure enabled_accessibility_services")
        shell("settings put secure accessibility_enabled 0")
    }

    /** Sin la marca, la propia prueba detendría los servicios de accesibilidad. */
    private fun shell(orden: String): String {
        val salida = instrumentacion.getUiAutomation(UiAutomation.FLAG_DONT_SUPPRESS_ACCESSIBILITY_SERVICES)
            .executeShellCommand(orden)
        return ParcelFileDescriptor.AutoCloseInputStream(salida).bufferedReader().use { it.readText() }
    }

    private companion object {
        /** El nombre de paquete es el de una app de espionaje conocida. El APK no tiene nada de ella. */
        const val SINTETICA = "com.epasufob.kybavfgt"
        const val SERVICIO = "$SINTETICA/pe.qapaq.qhawak.sintetica.Accesibilidad"
        const val ESPIA = "ESP-06:$SINTETICA"
    }
}
