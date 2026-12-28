package pe.qapaq.qhawak.core.diseno

import androidx.compose.animation.core.animateIntAsState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue

/** Anima un conteo desde el valor anterior. No cuenta desde cero. */
@Composable
fun conteoSuave(valor: Int): Int {
    val reducido = movimientoReducido()
    var visto by remember { mutableIntStateOf(valor) }
    val mostrado by animateIntAsState(
        targetValue = valor,
        animationSpec = especificacionMovimiento(MovimientoQhawak.normalMs, reducido),
        label = "conteo",
    )
    if (reducido) {
        visto = valor
        return valor
    }
    visto = mostrado
    return mostrado
}

fun textoConteoVisible(valor: String, animado: Int): String =
    if (valor.all { it.isDigit() }) animado.toString() else valor
