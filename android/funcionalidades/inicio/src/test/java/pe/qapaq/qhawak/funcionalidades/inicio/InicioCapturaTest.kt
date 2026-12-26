package pe.qapaq.qhawak.funcionalidades.inicio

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
import pe.qapaq.qhawak.core.puente.ResumenPuente
import java.time.ZoneId
import java.util.Locale

class InicioCapturaTest {
    @get:Rule
    val paparazzi = Paparazzi(deviceConfig = dispositivo(360, 640, 1f))

    @Test fun nunca360() = capturar("nunca", nunca())
    @Test fun revisando360() = capturar("revisando", InicioEstado(cargando = true))
    @Test fun urgente360() = capturar("urgente", urgente())
    @Test fun sinUrgentes360() = capturar("sin_urgentes", InicioEstado(resumen = resumen()))
    @Test fun incompleta360() = capturar("incompleta", incompleta())
    @Test fun error360() = capturar("error", error())

    @Test
    fun urgente412() {
        paparazzi.unsafeUpdateConfig(deviceConfig = dispositivo(412, 915, 1f))
        capturar("urgente_412", urgente())
    }

    @Test
    fun nunca412() {
        paparazzi.unsafeUpdateConfig(deviceConfig = dispositivo(412, 915, 1f))
        capturar("nunca_412", nunca())
    }

    @Test
    fun revisando412() {
        paparazzi.unsafeUpdateConfig(deviceConfig = dispositivo(412, 915, 1f))
        capturar("revisando_412", InicioEstado(cargando = true))
    }

    @Test
    fun sinUrgentes412() {
        paparazzi.unsafeUpdateConfig(deviceConfig = dispositivo(412, 915, 1f))
        capturar("sin_urgentes_412", InicioEstado(resumen = resumen()))
    }

    @Test
    fun incompleta412() {
        paparazzi.unsafeUpdateConfig(deviceConfig = dispositivo(412, 915, 1f))
        capturar("incompleta_412", incompleta())
    }

    @Test
    fun error412() {
        paparazzi.unsafeUpdateConfig(deviceConfig = dispositivo(412, 915, 1f))
        capturar("error_412", error())
    }

    @Test
    fun nunca200() {
        paparazzi.unsafeUpdateConfig(deviceConfig = dispositivo(360, 640, 2f))
        capturar("nunca_200", nunca())
    }

    @Test
    fun revisando200() {
        paparazzi.unsafeUpdateConfig(deviceConfig = dispositivo(360, 640, 2f))
        capturar("revisando_200", InicioEstado(cargando = true))
    }

    @Test
    fun urgente200() {
        paparazzi.unsafeUpdateConfig(deviceConfig = dispositivo(360, 640, 2f))
        capturar("urgente_200", urgente())
    }

    @Test
    fun sinUrgentes200() {
        paparazzi.unsafeUpdateConfig(deviceConfig = dispositivo(360, 640, 2f))
        capturar("sin_urgentes_200", InicioEstado(resumen = resumen()))
    }

    @Test
    fun incompleta200() {
        paparazzi.unsafeUpdateConfig(deviceConfig = dispositivo(360, 640, 2f))
        capturar("incompleta_200", incompleta())
    }

    @Test
    fun error200() {
        paparazzi.unsafeUpdateConfig(deviceConfig = dispositivo(360, 640, 2f))
        capturar("error_200", error())
    }

    private fun capturar(nombre: String, estado: InicioEstado) {
        paparazzi.snapshot(nombre) { MarcoInicio(estado) }
    }

    private fun nunca() = InicioEstado()
    private fun urgente() = InicioEstado(resumen = resumen(urgentes = 1u, porRevisar = 1u, apps = 7u))
    private fun incompleta() = InicioEstado(resumen = resumen(incompleta = true, noComprobables = 1u))
    private fun error() = InicioEstado(error = "No se pudo completar la revisión.", resumen = resumen(urgentes = 1u, porRevisar = 1u, apps = 7u))

    private fun resumen(
        urgentes: UInt = 0u,
        porRevisar: UInt = 0u,
        apps: UInt = 0u,
        incompleta: Boolean = false,
        noComprobables: UInt = 0u,
    ) = ResumenPuente(
        instanteEpochMs = INSTANTE,
        hallazgosPorRevisar = porRevisar,
        hallazgosUrgentes = urgentes,
        reconocidos = 0u,
        informativos = 0u,
        noComprobables = noComprobables,
        incompleta = incompleta,
        appsConAccesosSensibles = apps,
    )

    companion object {
        private const val INSTANTE = 1_797_432_060_000L
    }
}

@Composable
private fun MarcoInicio(estado: InicioEstado) {
    TemaQhawak {
        Column(Modifier.fillMaxSize()) {
            Column(Modifier.weight(1f)) {
                InicioPantalla(
                    estado,
                    AccionesInicio(),
                    ahoraEpochMs = 1_797_432_060_000L,
                    zona = ZoneId.of("America/Lima"),
                    locale = Locale("es", "PE"),
                )
            }
            BarraNavegacion(listOf("Inicio", "Hallazgos", "Apps y accesos", "Ajustes"), 0) {}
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
