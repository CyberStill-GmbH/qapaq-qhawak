package pe.qapaq.qhawak.funcionalidades.hallazgos

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import pe.qapaq.qhawak.core.diseno.BarraSuperior
import pe.qapaq.qhawak.core.diseno.BloqueExplicacion
import pe.qapaq.qhawak.core.diseno.BotonContorno
import pe.qapaq.qhawak.core.diseno.BotonPrincipal
import pe.qapaq.qhawak.core.diseno.ColorQhawak
import pe.qapaq.qhawak.core.diseno.EstadoError
import pe.qapaq.qhawak.core.diseno.EsqueletoTarjeta
import pe.qapaq.qhawak.core.diseno.IconoLinea
import pe.qapaq.qhawak.core.diseno.IconoQhawak
import pe.qapaq.qhawak.core.diseno.MedidaQhawak
import pe.qapaq.qhawak.core.diseno.TarjetaEstado
import pe.qapaq.qhawak.core.diseno.TonoTarjeta
import pe.qapaq.qhawak.core.diseno.esperaSuperaEsqueleto
import pe.qapaq.qhawak.core.puente.DetallePuente

@Composable
fun DetalleHallazgoPantalla(
    detalle: DetallePuente?,
    cargando: Boolean,
    error: String?,
    alVolver: () -> Unit,
    alResolver: () -> Unit,
    alReconocer: () -> Unit,
    alVolverAMarcar: () -> Unit,
    alReintentar: () -> Unit,
    iconoApp: @Composable (String?) -> Unit = { IconoGenericoApp() },
) {
    var evidencia by remember { mutableStateOf(false) }
    var confirmar by remember { mutableStateOf(false) }
    val esqueleto = esperaSuperaEsqueleto(cargando)
    Column(
        Modifier.fillMaxSize().background(ColorQhawak.fondo).verticalScroll(rememberScrollState()).padding(MedidaQhawak.margen),
        verticalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
    ) {
        BarraSuperior(stringResource(R.string.titulo_detalle), alVolver)
        when {
            cargando && esqueleto -> EsqueletoTarjeta()
            cargando -> Unit
            error != null -> EstadoError(error, stringResource(R.string.reintentar), alReintentar)
            detalle != null -> {
                val tono = when (detalle.hallazgo.gravedad) {
                    "alta" -> TonoTarjeta.Urgente
                    else -> TonoTarjeta.Neutra
                }
                TarjetaEstado(
                    detalle.hallazgo.titulo,
                    textoGravedad(detalle.hallazgo.gravedad),
                    tono,
                    icono = {
                        IconoLinea(
                            if (detalle.hallazgo.gravedad == "alta") IconoQhawak.Triangulo else IconoQhawak.Advertencia,
                            if (detalle.hallazgo.gravedad == "alta") ColorQhawak.peligro else ColorQhawak.advertencia,
                        )
                    },
                )
                detalle.hallazgo.nombreApp?.let { nombre ->
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
                    ) {
                        iconoApp(detalle.hallazgo.paquete)
                        Text(nombre, color = ColorQhawak.textoSecundario)
                    }
                }
                BloqueExplicacion(stringResource(R.string.que_hacer), detalle.queHacer)
                Text(
                    stringResource(R.string.por_que_importa),
                    color = ColorQhawak.advertencia,
                    style = MaterialTheme.typography.titleMedium,
                )
                Text(detalle.porQueImporta, color = ColorQhawak.textoSecundario)
                Text(
                    stringResource(if (evidencia) R.string.ocultar_evidencia else R.string.mostrar_evidencia),
                    color = ColorQhawak.primario,
                    modifier = Modifier.heightIn(min = MedidaQhawak.tactil).clickable { evidencia = !evidencia },
                )
                if (evidencia) {
                    BloqueExplicacion(stringResource(R.string.evidencia_tecnica), detalle.evidencia)
                }
                if (detalle.hallazgo.estado == "reconocido") {
                    BotonContorno(stringResource(R.string.volver_a_marcar), alPulsar = alVolverAMarcar)
                } else {
                    BotonPrincipal(stringResource(R.string.resolver), alPulsar = alResolver)
                    BotonContorno(
                        stringResource(if (detalle.hallazgo.paquete != null) R.string.reconocer else R.string.reconocer_hallazgo),
                        alPulsar = { confirmar = true },
                    )
                }
            }
        }
    }
    if (confirmar) {
        AlertDialog(
            onDismissRequest = { confirmar = false },
            text = { Text(stringResource(R.string.confirmar_reconocer)) },
            confirmButton = {
                TextButton(onClick = {
                    confirmar = false
                    alReconocer()
                }) { Text(stringResource(R.string.confirmar)) }
            },
            dismissButton = {
                TextButton(onClick = { confirmar = false }) { Text(stringResource(R.string.cancelar)) }
            },
        )
    }
}

@Composable
private fun textoGravedad(gravedad: String): String = stringResource(
    when (gravedad) {
        "alta" -> R.string.gravedad_alta
        "media" -> R.string.gravedad_media
        else -> R.string.gravedad_informativa
    },
)
