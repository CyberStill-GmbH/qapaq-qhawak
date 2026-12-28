package pe.qapaq.qhawak.funcionalidades.bienvenida

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import pe.qapaq.qhawak.core.diseno.ColorQhawak

@Composable
fun EscudoMarca(modifier: Modifier = Modifier, lado: Dp = 96.dp, escalaLupa: Float = 1f) {
    Canvas(modifier.size(lado)) {
        val trazo = Stroke(width = size.minDimension * 0.045f, cap = StrokeCap.Round)
        val escudo = Path().apply {
            moveTo(size.width * 0.50f, size.height * 0.08f)
            lineTo(size.width * 0.86f, size.height * 0.24f)
            lineTo(size.width * 0.78f, size.height * 0.62f)
            quadraticTo(size.width * 0.50f, size.height * 0.94f, size.width * 0.22f, size.height * 0.62f)
            lineTo(size.width * 0.14f, size.height * 0.24f)
            close()
        }
        drawPath(escudo, ColorQhawak.textoPrincipal, style = trazo)
        val acento = Path().apply {
            moveTo(size.width * 0.62f, size.height * 0.16f)
            lineTo(size.width * 0.86f, size.height * 0.24f)
            lineTo(size.width * 0.82f, size.height * 0.40f)
            close()
        }
        drawPath(acento, ColorQhawak.primario)
        val centro = Offset(size.width * 0.46f, size.height * 0.46f)
        val radio = size.minDimension * 0.16f * escalaLupa
        drawCircle(ColorQhawak.textoPrincipal, radio, centro, style = trazo)
        drawLine(
            ColorQhawak.textoPrincipal,
            Offset(centro.x + radio * 0.7f, centro.y + radio * 0.7f),
            Offset(centro.x + radio * 1.55f, centro.y + radio * 1.55f),
            trazo.width,
            StrokeCap.Round,
        )
        drawOval(
            ColorQhawak.textoPrincipal,
            topLeft = Offset(centro.x - radio * 0.55f, centro.y - radio * 0.28f),
            size = Size(radio * 1.1f, radio * 0.56f),
            style = trazo,
        )
        drawCircle(ColorQhawak.textoPrincipal, radio * 0.16f, centro)
    }
}
