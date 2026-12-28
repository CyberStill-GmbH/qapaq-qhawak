package pe.qapaq.qhawak.core.diseno

import app.cash.paparazzi.DeviceConfig
import app.cash.paparazzi.Paparazzi
import org.junit.Rule
import org.junit.Test

class DisenoCapturaTest {
    @get:Rule
    val paparazzi = Paparazzi(deviceConfig = DeviceConfig.PIXEL_5)

    @Test
    fun botones() {
        paparazzi.snapshot { PreviaBotones() }
    }

    @Test
    fun tarjetas() {
        paparazzi.snapshot { PreviaTarjetas() }
    }
}
