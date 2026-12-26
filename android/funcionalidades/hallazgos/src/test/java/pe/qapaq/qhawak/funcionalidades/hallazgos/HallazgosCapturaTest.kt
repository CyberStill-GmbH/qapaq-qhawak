package pe.qapaq.qhawak.funcionalidades.hallazgos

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
import pe.qapaq.qhawak.core.puente.DetallePuente
import pe.qapaq.qhawak.core.puente.GuiaPuente
import pe.qapaq.qhawak.core.puente.HallazgoPuente
import pe.qapaq.qhawak.core.puente.ResumenPuente

class HallazgosCapturaTest {
    @get:Rule
    val paparazzi = Paparazzi(deviceConfig = dispositivo(360, 640, 1f))

    @Test fun lista360() = capturarLista("lista", contenido())
    @Test fun nunca360() = capturarLista("nunca", HallazgosEstado(cargando = false, nuncaRevisado = true))
    @Test fun vacio360() = capturarLista(
        "vacio",
        HallazgosEstado(
            cargando = false,
            resumen = resumen().copy(hallazgosPorRevisar = 0u, hallazgosUrgentes = 0u, informativos = 0u),
            hallazgos = emptyList(),
        ),
    )
    @Test fun error360() = capturarLista("error", HallazgosEstado(cargando = false, error = "No se pudieron leer los hallazgos."))
    @Test fun detalle360() = capturarDetalle("detalle", detalle())
    @Test fun reconocido360() = capturarDetalle("reconocido", detalle(estado = "reconocido"))
    @Test fun guia360() = capturarGuia("guia", guia())
    @Test fun guiaSamsung360() = capturarGuia("guia_samsung", guia(sinVerificar = true, samsung = true), fabricante = 1)

    @Test
    fun lista412() {
        paparazzi.unsafeUpdateConfig(deviceConfig = dispositivo(412, 915, 1f))
        capturarLista("lista_412", contenido())
    }

    @Test
    fun lista200() {
        paparazzi.unsafeUpdateConfig(deviceConfig = dispositivo(360, 640, 2f))
        capturarLista("lista_200", contenido())
    }

    @Test
    fun detalle200() {
        paparazzi.unsafeUpdateConfig(deviceConfig = dispositivo(360, 640, 2f))
        capturarDetalle("detalle_200", detalle())
    }

    @Test
    fun guia200() {
        paparazzi.unsafeUpdateConfig(deviceConfig = dispositivo(360, 640, 2f))
        capturarGuia("guia_200", guia())
    }

    @Test
    fun listaHorizontal() {
        paparazzi.unsafeUpdateConfig(deviceConfig = dispositivo(640, 360, 1f))
        capturarLista("lista_horizontal", contenido())
    }

    private fun capturarLista(nombre: String, estado: HallazgosEstado) {
        paparazzi.snapshot(nombre) { MarcoLista(estado) }
    }

    private fun capturarDetalle(nombre: String, detalle: DetallePuente) {
        paparazzi.snapshot(nombre) {
            TemaQhawak {
                DetalleHallazgoPantalla(detalle, false, null, {}, {}, {}, {}, {})
            }
        }
    }

    private fun capturarGuia(nombre: String, guia: GuiaPuente, fabricante: Int = 0) {
        paparazzi.snapshot(nombre) {
            TemaQhawak {
                GuiaHallazgoPantalla(
                    guia, false, false, fabricante, null,
                    ResultadoComprobacion.Ninguno, null,
                    {}, {}, {}, {}, {},
                )
            }
        }
    }

    private fun contenido() = HallazgosEstado(
        cargando = false,
        resumen = resumen(),
        hallazgos = listOf(
            hallazgo("origen", "App de origen desconocido", "Podría ser riesgosa.", "alta", "por_revisar"),
            hallazgo("info", "Accesibilidad activa", "Una app tiene permisos de accesibilidad.", "informativa", "informativo"),
        ),
    )

    private fun detalle(estado: String = "por_revisar") = DetallePuente(
        hallazgo = hallazgo("origen", "App de origen desconocido", "evidencia", "alta", estado, "pe.ejemplo", "Ejemplo"),
        queHacer = "Abre la ficha de la app y comprueba si reconoces quién la instaló.",
        porQueImporta = "Una app instalada fuera de Google Play puede no haber pasado esa revisión.",
        evidencia = "instalador ausente",
    )

    private fun guia(sinVerificar: Boolean = false, samsung: Boolean = false) = GuiaPuente(
        titulo = "Revisar la aplicación",
        pasos = listOf(
            "Abre Ajustes en tu teléfono.",
            if (samsung) "Ve a Aplicaciones." else "Ve a Apps o Aplicaciones.",
            "Busca la app y comprueba si la reconoces. No la desinstales como primer paso.",
            "Si decides quitarla, hazlo desde esa ficha y confirma.",
        ),
        fabricanteSinVerificar = sinVerificar,
        paquete = "pe.ejemplo",
    )

    private fun resumen() = ResumenPuente(
        instanteEpochMs = 1,
        hallazgosPorRevisar = 1u,
        hallazgosUrgentes = 1u,
        reconocidos = 0u,
        informativos = 1u,
        noComprobables = 0u,
        incompleta = false,
        appsConAccesosSensibles = 1u,
    )

    private fun hallazgo(
        id: String,
        titulo: String,
        detalle: String,
        gravedad: String,
        estado: String,
        paquete: String? = null,
        nombre: String? = null,
    ) = HallazgoPuente(id, "app", estado, gravedad, titulo, detalle, paquete, nombre, false)
}

@Composable
private fun MarcoLista(estado: HallazgosEstado) {
    TemaQhawak {
        Column(Modifier.fillMaxSize()) {
            Column(Modifier.weight(1f)) {
                ListaHallazgosPantalla(estado, {}, {}, {}, {}, {}, {}, {})
            }
            BarraNavegacion(listOf("Inicio", "Hallazgos", "Apps y accesos", "Ajustes"), 1) {}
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
