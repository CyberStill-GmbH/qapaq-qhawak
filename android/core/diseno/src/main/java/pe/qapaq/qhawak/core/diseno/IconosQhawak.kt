package pe.qapaq.qhawak.core.diseno

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.dp

enum class IconoQhawak { Campana, Reloj, Triangulo, Apps, Advertencia, Escudo, Atras, Ajustes }

@Composable
fun IconoLinea(
    icono: IconoQhawak,
    color: Color,
    modifier: Modifier = Modifier,
) {
    Canvas(modifier.size(24.dp)) {
        val trazo = Stroke(width = 2.dp.toPx(), cap = StrokeCap.Round)
        when (icono) {
            IconoQhawak.Campana -> {
                drawArc(
                    color,
                    startAngle = 200f,
                    sweepAngle = 140f,
                    useCenter = false,
                    topLeft = Offset(size.width * 0.22f, size.height * 0.12f),
                    size = Size(size.width * 0.56f, size.height * 0.62f),
                    style = trazo,
                )
                drawLine(color, Offset(size.width * 0.28f, size.height * 0.68f), Offset(size.width * 0.72f, size.height * 0.68f), trazo.width, StrokeCap.Round)
                drawCircle(color, radius = size.minDimension * 0.06f, center = Offset(size.width * 0.5f, size.height * 0.82f))
            }
            IconoQhawak.Reloj -> {
                drawCircle(color, radius = size.minDimension * 0.36f, style = trazo)
                drawLine(color, center, Offset(center.x, center.y - size.minDimension * 0.18f), trazo.width, StrokeCap.Round)
                drawLine(color, center, Offset(center.x + size.minDimension * 0.14f, center.y), trazo.width, StrokeCap.Round)
            }
            IconoQhawak.Triangulo, IconoQhawak.Advertencia -> {
                val path = Path().apply {
                    moveTo(size.width * 0.5f, size.height * 0.12f)
                    lineTo(size.width * 0.88f, size.height * 0.84f)
                    lineTo(size.width * 0.12f, size.height * 0.84f)
                    close()
                }
                drawPath(path, color, style = trazo)
                drawLine(color, Offset(center.x, size.height * 0.38f), Offset(center.x, size.height * 0.62f), trazo.width, StrokeCap.Round)
                drawCircle(color, radius = size.minDimension * 0.045f, center = Offset(center.x, size.height * 0.74f))
            }
            IconoQhawak.Apps -> {
                val lado = size.minDimension * 0.22f
                val hueco = size.minDimension * 0.12f
                val origen = size.minDimension * 0.22f
                listOf(0, 1).forEach { fila ->
                    listOf(0, 1).forEach { col ->
                        drawRoundRect(
                            color,
                            topLeft = Offset(origen + col * (lado + hueco), origen + fila * (lado + hueco)),
                            size = Size(lado, lado),
                            cornerRadius = androidx.compose.ui.geometry.CornerRadius(3.dp.toPx()),
                            style = trazo,
                        )
                    }
                }
            }
            IconoQhawak.Escudo -> {
                val path = Path().apply {
                    moveTo(size.width * 0.5f, size.height * 0.12f)
                    lineTo(size.width * 0.82f, size.height * 0.28f)
                    lineTo(size.width * 0.74f, size.height * 0.62f)
                    quadraticTo(size.width * 0.5f, size.height * 0.9f, size.width * 0.26f, size.height * 0.62f)
                    lineTo(size.width * 0.18f, size.height * 0.28f)
                    close()
                }
                drawPath(path, color, style = trazo)
            }
            IconoQhawak.Atras -> {
                drawLine(color, Offset(size.width * 0.62f, size.height * 0.22f), Offset(size.width * 0.32f, size.height * 0.5f), trazo.width, StrokeCap.Round)
                drawLine(color, Offset(size.width * 0.32f, size.height * 0.5f), Offset(size.width * 0.62f, size.height * 0.78f), trazo.width, StrokeCap.Round)
            }
            IconoQhawak.Ajustes -> {
                drawCircle(color, radius = size.minDimension * 0.16f, style = trazo)
                drawCircle(color, radius = size.minDimension * 0.34f, style = trazo)
            }
        }
    }
}
