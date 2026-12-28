package pe.qapaq.qhawak.funcionalidades.bienvenida

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import pe.qapaq.qhawak.core.diseno.BarraSuperior
import pe.qapaq.qhawak.core.diseno.BotonPrincipal
import pe.qapaq.qhawak.core.diseno.ColorQhawak
import pe.qapaq.qhawak.core.diseno.IconoLinea
import pe.qapaq.qhawak.core.diseno.IconoQhawak
import pe.qapaq.qhawak.core.diseno.IndicadorPaginas
import pe.qapaq.qhawak.core.diseno.MedidaQhawak

@Composable
fun BienvenidaPantalla(
    gestionada: Boolean,
    error: String?,
    alContinuar: () -> Unit,
) {
    Column(
        Modifier
            .fillMaxSize()
            .background(ColorQhawak.fondo)
            .padding(MedidaQhawak.margen)
            .pointerInput(alContinuar) {
                detectHorizontalDragGestures { _, arrastre ->
                    if (arrastre < -24f) alContinuar()
                }
            },
    ) {
        Column(
            Modifier.weight(1f).verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            IlustracionTelefono()
            Text(
                stringResource(R.string.bienvenida_titulo),
                color = ColorQhawak.textoPrincipal,
                style = MaterialTheme.typography.headlineSmall,
                textAlign = TextAlign.Center,
            )
            FilaBienvenida(IconoQhawak.Advertencia, R.string.que_revisa, stringResource(R.string.que_revisa_detalle))
            FilaBienvenida(IconoQhawak.Apps, R.string.que_no_ve, stringResource(R.string.que_no_ve_detalle))
            FilaBienvenida(
                IconoQhawak.Escudo,
                R.string.tus_datos,
                stringResource(if (gestionada) R.string.tus_datos_gestionada else R.string.tus_datos_personal),
            )
            if (error != null) {
                Text(error, color = ColorQhawak.peligro, textAlign = TextAlign.Center)
            }
        }
        if (gestionada) {
            Box(Modifier.fillMaxWidth().padding(vertical = MedidaQhawak.entreTarjetas), contentAlignment = Alignment.Center) {
                IndicadorPaginas(3, 0)
            }
        }
        BotonPrincipal(stringResource(R.string.continuar), alPulsar = alContinuar)
    }
}

@Composable
fun GestionadaPantalla(error: String?, alContinuar: () -> Unit, alVolver: () -> Unit) {
    Column(
        Modifier
            .fillMaxSize()
            .background(ColorQhawak.fondo)
            .padding(MedidaQhawak.margen)
            .pointerInput(alVolver) {
                detectHorizontalDragGestures { _, arrastre ->
                    if (arrastre > 24f) alVolver()
                }
            },
        verticalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
    ) {
        Column(
            Modifier.weight(1f).verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(MedidaQhawak.base),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            BarraSuperior("", alVolver)
            IlustracionOrganizacion()
            Text(
                stringResource(R.string.gestionada_titulo),
                color = ColorQhawak.textoPrincipal,
                style = MaterialTheme.typography.headlineSmall,
                textAlign = TextAlign.Center,
            )
            Text(
                stringResource(R.string.gestionada_cuerpo),
                color = ColorQhawak.textoSecundario,
                textAlign = TextAlign.Center,
            )
            Column(
                Modifier
                    .fillMaxWidth()
                    .background(ColorQhawak.superficie, RoundedCornerShape(MedidaQhawak.radioTarjeta))
                    .border(MedidaQhawak.borde, ColorQhawak.borde, RoundedCornerShape(MedidaQhawak.radioTarjeta))
                    .padding(MedidaQhawak.relleno),
                verticalArrangement = Arrangement.spacedBy(MedidaQhawak.base),
            ) {
                Text(stringResource(R.string.que_se_enviara), color = ColorQhawak.textoPrincipal)
                CamposEnvioOrganizacion.campos.forEach { campo ->
                    Text("• ${stringResource(campo)}", color = ColorQhawak.textoSecundario)
                }
            }
        }
        if (error != null) {
            Text(error, color = ColorQhawak.peligro, textAlign = TextAlign.Center, modifier = Modifier.fillMaxWidth())
        }
        Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
            IndicadorPaginas(3, 2)
        }
        BotonPrincipal(stringResource(R.string.continuar), alPulsar = alContinuar)
    }
}

/** Contrato de campos que P12 reutilizará. Hoy el adaptador no envía ninguno. */
object CamposEnvioOrganizacion {
    val campos = listOf(
        R.string.envio_hallazgos,
        R.string.envio_riesgos,
        R.string.envio_dispositivo,
    )
    const val VERSION_AVISO = "1"
}

@Composable
private fun FilaBienvenida(icono: IconoQhawak, titulo: Int, detalle: String) {
    Row(
        Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            Modifier.size(MedidaQhawak.tactil).background(ColorQhawak.superficie, CircleShape),
            contentAlignment = Alignment.Center,
        ) {
            IconoLinea(icono, ColorQhawak.primario)
        }
        Column(Modifier.weight(1f)) {
            Text(stringResource(titulo), color = ColorQhawak.textoPrincipal, style = MaterialTheme.typography.titleSmall)
            Text(detalle, color = ColorQhawak.textoSecundario, style = MaterialTheme.typography.bodyMedium)
        }
    }
}

@Composable
private fun IlustracionTelefono() {
    Box(
        Modifier
            .size(width = 88.dp, height = 128.dp)
            .border(MedidaQhawak.borde, ColorQhawak.borde, RoundedCornerShape(MedidaQhawak.radioTarjeta))
            .background(ColorQhawak.superficie, RoundedCornerShape(MedidaQhawak.radioTarjeta)),
        contentAlignment = Alignment.Center,
    ) {
        IconoLinea(IconoQhawak.Escudo, ColorQhawak.primario)
    }
}

@Composable
private fun IlustracionOrganizacion() {
    Box(
        Modifier.size(width = 96.dp, height = 56.dp),
        contentAlignment = Alignment.Center,
    ) {
        Box(
            Modifier
                .size(width = 56.dp, height = 72.dp)
                .align(Alignment.CenterStart)
                .background(ColorQhawak.superficie, RoundedCornerShape(MedidaQhawak.base))
                .border(MedidaQhawak.borde, ColorQhawak.borde, RoundedCornerShape(MedidaQhawak.base)),
        )
        IconoLinea(IconoQhawak.Escudo, ColorQhawak.primario, Modifier.align(Alignment.CenterEnd))
    }
}
