package pe.qapaq.qhawak.funcionalidades.ajustes

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import app.cash.paparazzi.DeviceConfig
import app.cash.paparazzi.Paparazzi
import com.android.resources.Density
import org.junit.Rule
import org.junit.Test
import pe.qapaq.qhawak.core.diseno.BarraNavegacion
import pe.qapaq.qhawak.core.diseno.TemaQhawak

class AjustesCapturaTest {
    @get:Rule
    val paparazzi = Paparazzi(deviceConfig = dispositivo(360, 640, 1f))

    @Test fun ajustes360() = capturar("ajustes", AjustesEstado())
    @Test fun vigilancia360() = capturar("vigilancia", AjustesEstado(vigilanciaActiva = true, trabajoProgramado = true, limitadaPorBateria = true, avisosSinPermiso = true))
    @Test fun privacidad360() {
        paparazzi.snapshot("privacidad") { TemaQhawak { PrivacidadPantalla {} } }
    }
    @Test fun acerca360() {
        paparazzi.snapshot("acerca") { TemaQhawak { AcercaDePantalla("0.2.0") {} } }
    }

    @Test
    fun ajustes200() {
        paparazzi.unsafeUpdateConfig(deviceConfig = dispositivo(360, 640, 2f))
        capturar("ajustes_200", AjustesEstado())
    }

    private fun capturar(nombre: String, estado: AjustesEstado) {
        paparazzi.snapshot(nombre) { Marco(estado) }
    }
}

@Composable
private fun Marco(estado: AjustesEstado) {
    TemaQhawak {
        Column(Modifier.fillMaxSize()) {
            Column(Modifier.weight(1f)) {
                AjustesPantalla(estado, {}, {}, {}, {}, {}, {}, {}, {})
            }
            BarraNavegacion(listOf("Inicio", "Hallazgos", "Apps y accesos", "Ajustes"), 3) {}
        }
    }
}

private fun dispositivo(anchoDp: Int, altoDp: Int, fuente: Float): DeviceConfig =
    DeviceConfig.PIXEL_5.copy(
        screenWidth = anchoDp,
        screenHeight = altoDp,
        xdpi = 160,
        ydpi = 160,
        density = Density.MEDIUM,
        fontScale = fuente,
        softButtons = false,
    )
