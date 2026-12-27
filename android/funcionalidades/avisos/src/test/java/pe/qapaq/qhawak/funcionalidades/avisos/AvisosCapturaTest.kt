package pe.qapaq.qhawak.funcionalidades.avisos

import app.cash.paparazzi.DeviceConfig
import app.cash.paparazzi.Paparazzi
import com.android.resources.Density
import org.junit.Rule
import org.junit.Test
import pe.qapaq.qhawak.core.diseno.TemaQhawak

class AvisosCapturaTest {
    @get:Rule
    val paparazzi = Paparazzi(deviceConfig = DeviceConfig.PIXEL_5.copy(
        screenWidth = 360,
        screenHeight = 640,
        xdpi = 160,
        ydpi = 160,
        density = Density.MEDIUM,
        fontScale = 1f,
        softButtons = false,
    ))

    @Test fun vacio360() {
        paparazzi.snapshot("avisos_vacio") {
            TemaQhawak { AvisosPantalla(emptyList(), FiltroAvisos.Todos, {}, {}) }
        }
    }
}
