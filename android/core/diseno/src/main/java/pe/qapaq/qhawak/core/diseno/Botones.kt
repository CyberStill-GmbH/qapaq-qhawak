package pe.qapaq.qhawak.core.diseno

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color

private val forma = RoundedCornerShape(MedidaQhawak.radioBoton)

@Composable
fun BotonPrincipal(texto: String, modifier: Modifier = Modifier, habilitado: Boolean = true, alPulsar: () -> Unit) {
    Button(
        onClick = alPulsar,
        enabled = habilitado,
        modifier = modifier.fillMaxWidth().height(MedidaQhawak.botonAlto),
        shape = forma,
        colors = ButtonDefaults.buttonColors(
            containerColor = ColorQhawak.primario,
            contentColor = ColorQhawak.sobrePrimario,
        ),
    ) { Text(texto) }
}

@Composable
fun BotonContorno(texto: String, modifier: Modifier = Modifier, alPulsar: () -> Unit) {
    OutlinedButton(
        onClick = alPulsar,
        modifier = modifier.fillMaxWidth().height(MedidaQhawak.botonAlto),
        shape = forma,
        border = BorderStroke(MedidaQhawak.borde, ColorQhawak.primario),
        colors = ButtonDefaults.outlinedButtonColors(contentColor = ColorQhawak.primario),
    ) { Text(texto) }
}

@Composable
fun BotonClaro(texto: String, modifier: Modifier = Modifier, alPulsar: () -> Unit) {
    Button(
        onClick = alPulsar,
        modifier = modifier.fillMaxWidth().height(MedidaQhawak.botonAlto),
        shape = forma,
        colors = ButtonDefaults.buttonColors(containerColor = Color.White, contentColor = ColorQhawak.fondo),
    ) { Text(texto) }
}

@Composable
fun BotonPeligroContorno(texto: String, modifier: Modifier = Modifier, alPulsar: () -> Unit) {
    OutlinedButton(
        onClick = alPulsar,
        modifier = modifier.fillMaxWidth().height(MedidaQhawak.botonAlto),
        shape = forma,
        border = BorderStroke(MedidaQhawak.borde, ColorQhawak.peligro),
        colors = ButtonDefaults.outlinedButtonColors(contentColor = ColorQhawak.peligro),
    ) { Text(texto) }
}
