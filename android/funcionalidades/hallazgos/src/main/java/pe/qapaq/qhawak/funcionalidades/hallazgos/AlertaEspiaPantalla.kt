package pe.qapaq.qhawak.funcionalidades.hallazgos

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import pe.qapaq.qhawak.core.diseno.BarraSuperior
import pe.qapaq.qhawak.core.diseno.BotonClaro
import pe.qapaq.qhawak.core.diseno.BotonContorno
import pe.qapaq.qhawak.core.diseno.ColorQhawak
import pe.qapaq.qhawak.core.diseno.MedidaQhawak
import pe.qapaq.qhawak.core.diseno.SinMovimiento

@Composable
fun AlertaEspiaPantalla(
    gestionada: Boolean,
    hayContacto: Boolean,
    alVolver: () -> Unit,
    alPedirAyuda: () -> Unit,
    alVerRecomendaciones: () -> Unit,
) {
    SinMovimiento {
        Column(
            Modifier
                .fillMaxSize()
                .background(ColorQhawak.fondoAlerta)
                .verticalScroll(rememberScrollState())
                .padding(MedidaQhawak.margen),
            verticalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            BarraSuperior("", alVolver)
            IconoEspia()
            Text(
                stringResource(R.string.alerta_titulo),
                color = ColorQhawak.textoPrincipal,
                style = MaterialTheme.typography.headlineSmall,
            )
            Text(stringResource(R.string.alerta_cuerpo), color = ColorQhawak.textoSecundario)
            Surface(
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(MedidaQhawak.radioTarjeta),
                color = ColorQhawak.superficiePeligro,
                border = BorderStroke(MedidaQhawak.borde, ColorQhawak.peligro),
            ) {
                Column(Modifier.padding(MedidaQhawak.relleno), verticalArrangement = Arrangement.spacedBy(MedidaQhawak.base)) {
                    Text(stringResource(R.string.alerta_importante), color = ColorQhawak.peligro)
                    Text(stringResource(R.string.alerta_desinstalar), color = ColorQhawak.textoPrincipal)
                    Text(
                        stringResource(
                            if (gestionada) R.string.alerta_ayuda_empresa else R.string.alerta_ayuda_confianza,
                        ),
                        color = ColorQhawak.textoPrincipal,
                    )
                }
            }
            if (hayContacto) {
                BotonClaro(stringResource(R.string.pedir_ayuda), alPulsar = alPedirAyuda)
            }
            BotonContorno(stringResource(R.string.ver_recomendaciones), alPulsar = alVerRecomendaciones)
        }
    }
}

@Composable
fun RecomendacionesPantalla(alVolver: () -> Unit) {
    SinMovimiento {
        Column(
            Modifier
                .fillMaxSize()
                .background(ColorQhawak.fondo)
                .verticalScroll(rememberScrollState())
                .padding(MedidaQhawak.margen),
            verticalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
        ) {
            BarraSuperior(stringResource(R.string.ver_recomendaciones), alVolver)
            Text(stringResource(R.string.rec_espia_titulo), color = ColorQhawak.textoPrincipal)
            Text(stringResource(R.string.rec_espia_cuerpo), color = ColorQhawak.textoSecundario)
            Text(stringResource(R.string.rec_troyano_titulo), color = ColorQhawak.textoPrincipal)
            Text(stringResource(R.string.rec_troyano_cuerpo), color = ColorQhawak.textoSecundario)
            Text(stringResource(R.string.rec_config_titulo), color = ColorQhawak.textoPrincipal)
            Text(stringResource(R.string.rec_config_cuerpo), color = ColorQhawak.textoSecundario)
        }
    }
}

@Composable
private fun IconoEspia() {
    Canvas(Modifier.size(96.dp)) {
        val color = ColorQhawak.peligro
        val trazo = Stroke(width = 3.dp.toPx(), cap = StrokeCap.Round)
        val margen = size.minDimension * 0.08f
        val largo = size.minDimension * 0.18f
        drawLine(color, Offset(margen, margen + largo), Offset(margen, margen), trazo.width, StrokeCap.Round)
        drawLine(color, Offset(margen, margen), Offset(margen + largo, margen), trazo.width, StrokeCap.Round)
        drawLine(color, Offset(size.width - margen - largo, margen), Offset(size.width - margen, margen), trazo.width, StrokeCap.Round)
        drawLine(color, Offset(size.width - margen, margen), Offset(size.width - margen, margen + largo), trazo.width, StrokeCap.Round)
        drawLine(color, Offset(margen, size.height - margen - largo), Offset(margen, size.height - margen), trazo.width, StrokeCap.Round)
        drawLine(color, Offset(margen, size.height - margen), Offset(margen + largo, size.height - margen), trazo.width, StrokeCap.Round)
        drawLine(color, Offset(size.width - margen - largo, size.height - margen), Offset(size.width - margen, size.height - margen), trazo.width, StrokeCap.Round)
        drawLine(color, Offset(size.width - margen, size.height - margen - largo), Offset(size.width - margen, size.height - margen), trazo.width, StrokeCap.Round)
        drawOval(
            color,
            topLeft = Offset(size.width * 0.28f, size.height * 0.28f),
            size = Size(size.width * 0.44f, size.height * 0.22f),
            style = trazo,
        )
        drawCircle(color, radius = size.minDimension * 0.07f, center = Offset(size.width * 0.40f, size.height * 0.58f), style = trazo)
        drawCircle(color, radius = size.minDimension * 0.07f, center = Offset(size.width * 0.60f, size.height * 0.58f), style = trazo)
        drawLine(color, Offset(size.width * 0.47f, size.height * 0.58f), Offset(size.width * 0.53f, size.height * 0.58f), trazo.width, StrokeCap.Round)
    }
}
