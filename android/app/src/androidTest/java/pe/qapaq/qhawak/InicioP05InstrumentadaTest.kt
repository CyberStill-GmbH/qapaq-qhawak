package pe.qapaq.qhawak

import android.content.res.Configuration
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assertContentDescriptionEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.junit4.createEmptyComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import pe.qapaq.qhawak.adaptadores.almacenamiento.PreferenciasLocales
import pe.qapaq.qhawak.adaptadores.almacenamiento.RepositorioRevisionLocal
import pe.qapaq.qhawak.core.puente.HallazgoPuente
import pe.qapaq.qhawak.core.puente.ResumenPuente

@RunWith(AndroidJUnit4::class)
class InicioP05InstrumentadaTest {
    @get:Rule
    val compose = createEmptyComposeRule()

    private lateinit var escenario: ActivityScenario<MainActivity>

    @Before
    fun limpiarRevisionGuardada() {
        val contexto = InstrumentationRegistry.getInstrumentation().targetContext
        runBlocking {
            // También la memoria del núcleo, que sobrevive de una prueba a otra.
            SecuenciaRevision.borrarDatos(contexto, RepositorioRevisionLocal(contexto))
            PreferenciasLocales(contexto).marcarBienvenidaVista()
        }
        escenario = ActivityScenario.launch(MainActivity::class.java)
        compose.esperarHasta {
            compose.onAllNodesWithContentDescription("Avisos").fetchSemanticsNodes().isNotEmpty()
        }
    }

    @After
    fun cerrarActividad() {
        if (::escenario.isInitialized) {
            escenario.close()
        }
    }

    @Test
    fun talkBackLeeLaTarjetaYLaCampana() {
        compose.onNodeWithContentDescription("Avisos").assertIsDisplayed()
        compose.onNodeWithContentDescription("Avisos").assertContentDescriptionEquals("Avisos")
        // Un emulador limpio no tiene nada urgente: se guarda una revisión que sí.
        val contexto = InstrumentationRegistry.getInstrumentation().targetContext
        val urgente = HallazgoPuente(
            "ESP-01:pe.qapaq.prueba", "app", "por_revisar", "alta", "App de espionaje", "Detalle", "pe.qapaq.prueba",
            "Prueba", true,
        )
        val resumen = ResumenPuente(System.currentTimeMillis(), 1u, 1u, 0u, 0u, 0u, true, 1u, listOf("accesibilidad"))
        runBlocking {
            // Lo guardado solo se usa si el núcleo no tiene nada en memoria.
            val revision = RepositorioRevisionLocal(contexto)
            SecuenciaRevision.borrarDatos(contexto, revision)
            revision.guardar(resumen, listOf(urgente))
        }
        escenario.close()
        escenario = ActivityScenario.launch(MainActivity::class.java)
        compose.waitUntil(15_000) { resultadoVisible() }
        compose.onNodeWithTag("tarjeta-urgente").performScrollTo().assertIsDisplayed()
        val tarjetas = compose.onAllNodesWithTag("tarjeta-urgente").fetchSemanticsNodes()
        assertEquals(1, tarjetas.size)
        val lectura = tarjetas.single().config.getOrNull(SemanticsProperties.ContentDescription)?.joinToString(" ").orEmpty()
        assertTrue(lectura.contains("Urgente"))
        assertTrue(lectura.contains("hallazgo urgente") || lectura.contains("hallazgos urgentes"))
        assertTrue(lectura.contains("Requiere tu atención"))
        assertTrue(lectura.contains("Abrir"))
        compose.onNode(
            hasContentDescription("Apps con accesos sensibles", substring = true)
                .and(hasContentDescription("Conteo parcial", substring = true)),
        ).performScrollTo().assertIsDisplayed()
    }

    @Test
    fun fuenteAlDoblePorCientoSigueMostrandoRevisarAhora() {
        escenario.onActivity { actividad ->
            val config = Configuration(actividad.resources.configuration)
            config.fontScale = 2f
            @Suppress("DEPRECATION")
            actividad.resources.updateConfiguration(config, actividad.resources.displayMetrics)
        }
        escenario.recreate()
        escenario.onActivity { actividad ->
            val config = Configuration(actividad.resources.configuration)
            config.fontScale = 2f
            @Suppress("DEPRECATION")
            actividad.resources.updateConfiguration(config, actividad.resources.displayMetrics)
        }
        compose.waitForIdle()
        desplazarHastaTexto("Revisar ahora")
        compose.onNodeWithText("Revisar ahora").assertIsDisplayed()
        compose.onNodeWithText("Revisar ahora").performClick()
        compose.waitUntil(60_000) {
            compose.onAllNodesWithText("Revisando este teléfono…").fetchSemanticsNodes().isNotEmpty() ||
                resultadoVisible() ||
                errorVisible()
        }
        if (errorVisible()) {
            throw AssertionError("La revisión terminó en error")
        }
    }

    @Test
    fun rotacionConservaElUltimoResultadoVisible() {
        desplazarHastaTexto("Revisar ahora")
        compose.onNodeWithText("Revisar ahora").performClick()
        esperarResultado()
        val antes = textoResultado()
        escenario.recreate()
        compose.waitForIdle()
        desplazarHastaTexto("Última revisión")
        compose.onNodeWithText("Última revisión").assertIsDisplayed()
        assertEquals(antes, textoResultado())
    }

    @Test
    fun rotacionDuranteRevisionNoLaReiniciaNiLaDuplica() {
        desplazarHastaTexto("Revisar ahora")
        compose.onNodeWithText("Revisar ahora").performClick()
        escenario.recreate()
        esperarResultado()
        assertEquals(1, compose.onAllNodesWithText("Última revisión").fetchSemanticsNodes().size)
        escenario.recreate()
        compose.waitUntil(5_000) {
            compose.onAllNodesWithText("Última revisión").fetchSemanticsNodes().isNotEmpty()
        }
        assertEquals(1, compose.onAllNodesWithText("Última revisión").fetchSemanticsNodes().size)
        assertTrue(compose.onAllNodesWithText("Revisando este teléfono…").fetchSemanticsNodes().isEmpty())
    }

    @Test
    fun cierreDeActividadRestauraElResultadoSinReiniciarLaRevision() {
        desplazarHastaTexto("Revisar ahora")
        compose.onNodeWithText("Revisar ahora").performClick()
        esperarResultado()
        val antes = textoResultado()
        escenario.close()
        escenario = ActivityScenario.launch(MainActivity::class.java)
        compose.waitUntil(15_000) { resultadoVisible() }
        assertEquals(antes, textoResultado())
        assertTrue(compose.onAllNodesWithText("Aún no has revisado este teléfono").fetchSemanticsNodes().isEmpty())
        assertTrue(compose.onAllNodesWithText("Revisando este teléfono…").fetchSemanticsNodes().isEmpty())
        assertEquals(1, compose.onAllNodesWithText("Última revisión").fetchSemanticsNodes().size)
    }

    @Test
    fun cierreDuranteRevisionNoRelanzaLaRevisionAlVolver() {
        desplazarHastaTexto("Revisar ahora")
        compose.onNodeWithText("Revisar ahora").performClick()
        escenario.close()
        escenario = ActivityScenario.launch(MainActivity::class.java)
        compose.waitForIdle()
        compose.waitUntil(60_000) {
            compose.onAllNodesWithText("Revisar ahora").fetchSemanticsNodes().isNotEmpty() ||
                resultadoVisible() ||
                errorVisible()
        }
        assertTrue(compose.onAllNodesWithText("Revisando este teléfono…").fetchSemanticsNodes().isEmpty())
        assertTrue(compose.onAllNodesWithText("Última revisión").fetchSemanticsNodes().size <= 1)
    }

    private fun desplazarHastaTexto(texto: String) {
        compose.onNodeWithText(texto).performScrollTo()
    }

    private fun esperarResultado() {
        compose.waitUntil(60_000) { resultadoVisible() || errorVisible() }
        if (errorVisible()) {
            throw AssertionError("La revisión terminó en error")
        }
        assertTrue(resultadoVisible())
    }

    private fun resultadoVisible(): Boolean =
        compose.onAllNodesWithText("Última revisión").fetchSemanticsNodes().isNotEmpty() ||
            compose.onAllNodesWithText("Revisión incompleta").fetchSemanticsNodes().isNotEmpty() ||
            compose.onAllNodesWithText("Sin hallazgos urgentes").fetchSemanticsNodes().isNotEmpty() ||
            compose.onAllNodesWithText("hallazgo urgente", substring = true).fetchSemanticsNodes().isNotEmpty()

    private fun errorVisible(): Boolean =
        compose.onAllNodesWithText("No se pudo completar la revisión.").fetchSemanticsNodes().isNotEmpty()

    private fun textoResultado(): String {
        val urgente = compose.onAllNodesWithTag("tarjeta-urgente").fetchSemanticsNodes()
        if (urgente.isNotEmpty()) {
            return urgente.single().config.getOrNull(SemanticsProperties.ContentDescription)?.joinToString(" ").orEmpty()
        }
        val incompleta = compose.onAllNodesWithText("Revisión incompleta").fetchSemanticsNodes()
        if (incompleta.isNotEmpty()) return "Revisión incompleta"
        return "Sin hallazgos urgentes"
    }
}
