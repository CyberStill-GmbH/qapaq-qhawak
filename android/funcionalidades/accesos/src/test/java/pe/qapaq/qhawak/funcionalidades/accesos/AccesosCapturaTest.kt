package pe.qapaq.qhawak.funcionalidades.accesos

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
import pe.qapaq.qhawak.core.puente.HallazgoPuente
import pe.qapaq.qhawak.core.puente.ResumenPuente

class AccesosCapturaTest {
    @get:Rule
    val paparazzi = Paparazzi(deviceConfig = dispositivo(360, 640, 1f))

    @Test fun accesos360() = capturar("accesos", contenido())
    @Test fun nunca360() = capturar("nunca", AccesosEstado(cargando = false, nuncaRevisado = true))
    @Test fun error360() = capturar("error", AccesosEstado(cargando = false, error = "No se pudieron leer los accesos."))
    @Test fun categoria360() {
        paparazzi.snapshot("categoria") {
            TemaQhawak {
                ListaCategoriaPantalla(
                    ListaCategoriaEstado(
                        CategoriaAcceso.Accesibilidad,
                        cargando = false,
                        apps = contenido().appsDe(CategoriaAcceso.Accesibilidad),
                    ),
                    {}, {}, {}, {},
                )
            }
        }
    }

    @Test
    fun accesos200() {
        paparazzi.unsafeUpdateConfig(deviceConfig = dispositivo(360, 640, 2f))
        capturar("accesos_200", contenido())
    }

    @Test
    fun accesosHorizontal() {
        paparazzi.unsafeUpdateConfig(deviceConfig = dispositivo(640, 360, 1f))
        capturar("accesos_horizontal", contenido())
    }

    private fun capturar(nombre: String, estado: AccesosEstado) {
        paparazzi.snapshot(nombre) { Marco(estado) }
    }

    private fun contenido() = AccesosEstado(
        cargando = false,
        resumen = ResumenPuente(1, 1u, 0u, 0u, 1u, 0u, false, 1u, listOf("accesibilidad", "administracion")),
        hallazgos = listOf(
            HallazgoPuente("accesibilidad:uno", "acceso", "informativo", "informativa", "Lector", "detalle", "pe.lector", "Lector", false),
        ),
    )
}

@Composable
private fun Marco(estado: AccesosEstado) {
    TemaQhawak {
        Column(Modifier.fillMaxSize()) {
            Column(Modifier.weight(1f)) { AccesosPantalla(estado, {}, {}, {}) }
            BarraNavegacion(listOf("Inicio", "Hallazgos", "Apps y accesos", "Ajustes"), 2) {}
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
