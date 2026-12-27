package pe.qapaq.qhawak

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.createEmptyComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import pe.qapaq.qhawak.adaptadores.almacenamiento.PreferenciasLocales

@RunWith(AndroidJUnit4::class)
class BienvenidaInstrumentadaTest {
    @get:Rule
    val compose = createEmptyComposeRule()

    private lateinit var escenario: ActivityScenario<MainActivity>

    @Before
    fun abrirSinBienvenida() {
        val contexto = InstrumentationRegistry.getInstrumentation().targetContext
        runBlocking { PreferenciasLocales(contexto).marcarBienvenidaVista(false) }
        escenario = ActivityScenario.launch(MainActivity::class.java)
        compose.esperarHasta {
            compose.onAllNodesWithText("Bienvenido a Qapaq Qhawak").fetchSemanticsNodes().isNotEmpty()
        }
    }

    @After
    fun cerrar() {
        if (::escenario.isInitialized) escenario.close()
    }

    @Test
    fun primeraVezMuestraBienvenidaYContinuarAbreInicio() {
        compose.onNodeWithText("Bienvenido a Qapaq Qhawak").assertIsDisplayed()
        compose.onNodeWithText("Continuar").performClick()
        if (BuildConfig.FLAVOR == "gestionada") {
            compose.esperarHasta {
                compose.onAllNodesWithText("Versión gestionada por tu organización").fetchSemanticsNodes().isNotEmpty()
            }
            compose.onNodeWithText("Continuar").performClick()
        }
        compose.esperarHasta {
            compose.onAllNodesWithText("Revisar ahora").fetchSemanticsNodes().isNotEmpty() ||
                compose.onAllNodesWithText("Aún no has revisado este teléfono").fetchSemanticsNodes().isNotEmpty() ||
                compose.onAllNodesWithText("No se pudo guardar la bienvenida.").fetchSemanticsNodes().isNotEmpty()
        }
        if (compose.onAllNodesWithText("No se pudo guardar la bienvenida.").fetchSemanticsNodes().isNotEmpty()) {
            throw AssertionError("No se pudo guardar la bienvenida.\n${logcatReciente()}")
        }
    }
}
