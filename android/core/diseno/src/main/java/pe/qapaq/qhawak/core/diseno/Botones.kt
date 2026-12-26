package pe.qapaq.qhawak.core.diseno

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer

private val forma = RoundedCornerShape(MedidaQhawak.radioBoton)

@Composable
private fun Modifier.respuestaAlPulsar(interaccion: MutableInteractionSource): Modifier {
    val reducido = movimientoReducido()
    val pulsado by interaccion.collectIsPressedAsState()
    val escala by animateFloatAsState(
        targetValue = if (pulsado && !reducido) 0.98f else 1f,
        animationSpec = especificacionMovimiento(MovimientoQhawak.rapidoMs, reducido),
        label = "pulsacion",
    )
    return graphicsLayer {
        scaleX = escala
        scaleY = escala
    }
}

@Composable
fun BotonPrincipal(texto: String, modifier: Modifier = Modifier, habilitado: Boolean = true, alPulsar: () -> Unit) {
    val interaccion = remember { MutableInteractionSource() }
    Button(
        onClick = alPulsar,
        enabled = habilitado,
        modifier = modifier.fillMaxWidth().height(MedidaQhawak.botonAlto).respuestaAlPulsar(interaccion),
        shape = forma,
        interactionSource = interaccion,
        colors = ButtonDefaults.buttonColors(
            containerColor = ColorQhawak.primario,
            contentColor = ColorQhawak.sobrePrimario,
        ),
    ) { Text(texto) }
}

@Composable
fun BotonContorno(texto: String, modifier: Modifier = Modifier, habilitado: Boolean = true, alPulsar: () -> Unit) {
    val interaccion = remember { MutableInteractionSource() }
    OutlinedButton(
        onClick = alPulsar,
        enabled = habilitado,
        modifier = modifier.fillMaxWidth().height(MedidaQhawak.botonAlto).respuestaAlPulsar(interaccion),
        shape = forma,
        interactionSource = interaccion,
        border = BorderStroke(MedidaQhawak.borde, ColorQhawak.primario),
        colors = ButtonDefaults.outlinedButtonColors(contentColor = ColorQhawak.primario),
    ) { Text(texto) }
}

@Composable
fun BotonClaro(texto: String, modifier: Modifier = Modifier, alPulsar: () -> Unit) {
    val interaccion = remember { MutableInteractionSource() }
    Button(
        onClick = alPulsar,
        modifier = modifier.fillMaxWidth().height(MedidaQhawak.botonAlto).respuestaAlPulsar(interaccion),
        shape = forma,
        interactionSource = interaccion,
        colors = ButtonDefaults.buttonColors(containerColor = Color.White, contentColor = ColorQhawak.fondo),
    ) { Text(texto) }
}

@Composable
fun BotonPeligroContorno(texto: String, modifier: Modifier = Modifier, alPulsar: () -> Unit) {
    val interaccion = remember { MutableInteractionSource() }
    OutlinedButton(
        onClick = alPulsar,
        modifier = modifier.fillMaxWidth().height(MedidaQhawak.botonAlto).respuestaAlPulsar(interaccion),
        shape = forma,
        interactionSource = interaccion,
        border = BorderStroke(MedidaQhawak.borde, ColorQhawak.peligro),
        colors = ButtonDefaults.outlinedButtonColors(contentColor = ColorQhawak.peligro),
    ) { Text(texto) }
}
