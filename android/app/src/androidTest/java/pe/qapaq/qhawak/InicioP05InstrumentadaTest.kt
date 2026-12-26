package pe.qapaq.qhawak

import android.content.res.Configuration
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class InicioP05InstrumentadaTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun talkBackLeeLaTarjetaYLaCampana() {
        compose.onNodeWithContentDescription("Avisos").assertIsDisplayed()
        compose.onNodeWithText("Revisar ahora").assertIsDisplayed()
        compose.onNode(hasContentDescription("Apps con accesos sensibles", substring = true)).assertIsDisplayed()
    }

    @Test
    fun fuenteAlDoblePorCientoSigueMostrandoRevisarAhora() {
        compose.activityRule.scenario.onActivity { actividad ->
            val config = Configuration(actividad.resources.configuration)
            config.fontScale = 2f
            actividad.resources.updateConfiguration(config, actividad.resources.displayMetrics)
        }
        compose.onNodeWithText("Revisar ahora").performScrollTo().assertIsDisplayed()
    }

    @Test
    fun rotacionConservaElUltimoResultadoVisible() {
        compose.onNodeWithText("Revisar ahora").performClick()
        compose.waitUntil(15_000) {
            compose.onAllNodesWithText("Última revisión").fetchSemanticsNodes().isNotEmpty() ||
                compose.onAllNodesWithText("Revisión incompleta").fetchSemanticsNodes().isNotEmpty() ||
                compose.onAllNodesWithText("Sin hallazgos urgentes").fetchSemanticsNodes().isNotEmpty() ||
                compose.onAllNodesWithText("hallazgo urgente", substring = true).fetchSemanticsNodes().isNotEmpty()
        }
        compose.activityRule.scenario.recreate()
        compose.onNodeWithText("Última revisión").assertIsDisplayed()
    }
}
