package pe.qapaq.qhawak.funcionalidades.bienvenida

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import pe.qapaq.qhawak.core.diseno.BotonPrincipal
import pe.qapaq.qhawak.core.diseno.ColorQhawak
import pe.qapaq.qhawak.core.diseno.LogoFinancieraDecorativo
import pe.qapaq.qhawak.core.diseno.MedidaQhawak
import pe.qapaq.qhawak.core.diseno.MovimientoQhawak
import pe.qapaq.qhawak.core.diseno.especificacionMovimiento
import pe.qapaq.qhawak.core.diseno.movimientoReducido

@Composable
fun SplashPantalla(error: String?, alReintentar: () -> Unit) {
    val reducido = movimientoReducido()
    var animar by remember { mutableStateOf(false) }
    LaunchedEffect(Unit) { animar = true }
    val escala by animateFloatAsState(
        targetValue = if (reducido || animar) 1f else 0.86f,
        animationSpec = especificacionMovimiento(MovimientoQhawak.splashMaxMs, reducido),
        label = "lupa",
    )
    Column(
        Modifier.fillMaxSize().background(ColorQhawak.fondo).padding(MedidaQhawak.margen),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.SpaceBetween,
    ) {
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            EscudoMarca(escalaLupa = escala, modifier = Modifier.padding(top = MedidaQhawak.margen))
            Text(
                stringResource(R.string.marca),
                color = ColorQhawak.textoPrincipal,
                style = MaterialTheme.typography.displaySmall,
                textAlign = TextAlign.Center,
                modifier = Modifier.padding(top = MedidaQhawak.relleno),
            )
            Text(
                stringResource(R.string.splash_subtitulo),
                color = ColorQhawak.textoSecundario,
                style = MaterialTheme.typography.bodyMedium,
                textAlign = TextAlign.Center,
                modifier = Modifier.padding(top = MedidaQhawak.base).fillMaxWidth(),
            )
            if (error != null) {
                Text(
                    error,
                    color = ColorQhawak.peligro,
                    textAlign = TextAlign.Center,
                    modifier = Modifier.padding(top = MedidaQhawak.relleno),
                )
                BotonPrincipal(stringResource(R.string.reintentar), alPulsar = alReintentar)
            }
        }
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            OndaMarca(Modifier.fillMaxWidth().height(48.dp))
            LogoFinancieraDecorativo(
                Modifier.padding(top = MedidaQhawak.relleno, bottom = MedidaQhawak.base).height(MedidaQhawak.logoFinancieraAlto),
            )
        }
    }
}

@Composable
private fun OndaMarca(modifier: Modifier) {
    Canvas(modifier) {
        val onda = Path().apply {
            moveTo(0f, size.height * 0.72f)
            quadraticTo(size.width * 0.28f, size.height * 0.18f, size.width * 0.52f, size.height * 0.48f)
            quadraticTo(size.width * 0.76f, size.height * 0.82f, size.width, size.height * 0.28f)
        }
        drawPath(
            onda,
            ColorQhawak.primario,
            style = Stroke(width = 2.dp.toPx(), cap = StrokeCap.Round),
        )
    }
}
