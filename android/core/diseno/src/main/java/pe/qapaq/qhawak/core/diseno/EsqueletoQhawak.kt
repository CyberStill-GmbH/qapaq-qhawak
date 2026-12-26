package pe.qapaq.qhawak.core.diseno

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import kotlinx.coroutines.delay

@Composable
fun EsqueletoTarjeta(modifier: Modifier = Modifier) {
    Box(
        modifier
            .fillMaxWidth()
            .height(MedidaQhawak.botonAlto + MedidaQhawak.relleno)
            .clip(RoundedCornerShape(MedidaQhawak.radioTarjeta))
            .background(ColorQhawak.superficie),
    )
}

/** El esqueleto aparece solo si la espera supera 300 ms. */
@Composable
fun esperaSuperaEsqueleto(cargando: Boolean): Boolean {
    var visible by remember { mutableStateOf(false) }
    LaunchedEffect(cargando) {
        if (!cargando) {
            visible = false
            return@LaunchedEffect
        }
        delay(MovimientoQhawak.esperaEsqueletoMs.toLong())
        visible = true
    }
    return cargando && visible
}
