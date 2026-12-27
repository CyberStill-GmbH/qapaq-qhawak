package pe.qapaq.qhawak.funcionalidades.bienvenida

import androidx.compose.runtime.Composable
import app.cash.paparazzi.DeviceConfig
import app.cash.paparazzi.Paparazzi
import com.android.resources.Density
import org.junit.Rule
import org.junit.Test
import pe.qapaq.qhawak.core.diseno.SinMovimiento
import pe.qapaq.qhawak.core.diseno.TemaQhawak

class BienvenidaCapturaTest {
    @get:Rule
    val paparazzi = Paparazzi(deviceConfig = dispositivo(360, 640, 1f))

    @Test fun splash360() = captura("splash") { SplashPantalla(null) {} }
    @Test fun splashError360() = captura("splash_error") { SplashPantalla("No se pudo abrir la app.") {} }
    @Test fun bienvenidaPersonal360() = captura("bienvenida_personal") { BienvenidaPantalla(false, null) {} }
    @Test fun bienvenidaGestionada360() = captura("bienvenida_gestionada") { BienvenidaPantalla(true, null) {} }
    @Test fun gestionada360() = captura("gestionada") { GestionadaPantalla(null, {}, {}) }
    @Test fun gestionadaError360() = captura("gestionada_error") { GestionadaPantalla("No se pudo guardar la bienvenida.", {}, {}) }

    @Test
    fun splash200() {
        paparazzi.unsafeUpdateConfig(deviceConfig = dispositivo(360, 640, 2f))
        captura("splash_200") { SplashPantalla(null) {} }
    }

    @Test
    fun bienvenida200() {
        paparazzi.unsafeUpdateConfig(deviceConfig = dispositivo(360, 640, 2f))
        captura("bienvenida_200") { BienvenidaPantalla(false, null) {} }
    }

    @Test
    fun splashHorizontal() {
        paparazzi.unsafeUpdateConfig(deviceConfig = dispositivo(640, 360, 1f))
        captura("splash_horizontal") { SplashPantalla(null) {} }
    }

    private fun captura(nombre: String, contenido: @Composable () -> Unit) {
        paparazzi.snapshot(nombre) {
            TemaQhawak { SinMovimiento(contenido) }
        }
    }
}

private fun dispositivo(ancho: Int, alto: Int, fuente: Float) = DeviceConfig.PIXEL_5.copy(
    screenWidth = ancho,
    screenHeight = alto,
    xdpi = 160,
    ydpi = 160,
    density = Density.MEDIUM,
    fontScale = fuente,
    softButtons = false,
)
