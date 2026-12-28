package pe.qapaq.qhawak.funcionalidades.hallazgos

import app.cash.paparazzi.DeviceConfig
import app.cash.paparazzi.Paparazzi
import com.android.resources.Density
import org.junit.Rule
import org.junit.Test
import pe.qapaq.qhawak.core.diseno.TemaQhawak

class AlertaCapturaTest {
    @get:Rule
    val paparazzi = Paparazzi(deviceConfig = dispositivo(360, 640, 1f))

    @Test fun alertaPersonal360() {
        paparazzi.snapshot("alerta_personal") {
            TemaQhawak { AlertaEspiaPantalla(gestionada = false, hayContacto = false, {}, {}, {}) }
        }
    }

    @Test fun alertaGestionada360() {
        paparazzi.snapshot("alerta_gestionada") {
            TemaQhawak { AlertaEspiaPantalla(gestionada = true, hayContacto = false, {}, {}, {}) }
        }
    }

    @Test fun recomendaciones360() {
        paparazzi.snapshot("recomendaciones") {
            TemaQhawak { RecomendacionesPantalla {} }
        }
    }

    @Test
    fun alerta200() {
        paparazzi.unsafeUpdateConfig(deviceConfig = dispositivo(360, 640, 2f))
        paparazzi.snapshot("alerta_200") {
            TemaQhawak { AlertaEspiaPantalla(gestionada = false, hayContacto = false, {}, {}, {}) }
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
