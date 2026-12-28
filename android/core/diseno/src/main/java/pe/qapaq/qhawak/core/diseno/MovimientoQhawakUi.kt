package pe.qapaq.qhawak.core.diseno

import android.provider.Settings
import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.Easing
import androidx.compose.animation.core.FiniteAnimationSpec
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.platform.LocalContext

private val LocalMovimientoForzado = staticCompositionLocalOf<Boolean?> { null }

/** P11 y las guías de emergencia cambian al instante, sin animación. */
@Composable
fun SinMovimiento(contenido: @Composable () -> Unit) {
    CompositionLocalProvider(LocalMovimientoForzado provides true, content = contenido)
}

/** Curvas de Material 3. Las pantallas no definen duraciones sueltas. */
object CurvaQhawak {
    val estandar: Easing = CubicBezierEasing(0.2f, 0f, 0f, 1f)
    val estandarDesacelera: Easing = CubicBezierEasing(0f, 0f, 0f, 1f)
    val estandarAcelera: Easing = CubicBezierEasing(0.3f, 0f, 1f, 1f)
    val enfatizada: Easing = CubicBezierEasing(0.2f, 0f, 0f, 1f)
}

fun animacionesDelSistemaActivas(escalaAnimador: Float): Boolean = escalaAnimador > 0f

@Composable
fun movimientoReducido(): Boolean {
    LocalMovimientoForzado.current?.let { return it }
    val contexto = LocalContext.current
    return remember(contexto) {
        val escala = Settings.Global.getFloat(
            contexto.contentResolver,
            Settings.Global.ANIMATOR_DURATION_SCALE,
            1f,
        )
        !animacionesDelSistemaActivas(escala)
    }
}

fun <T> especificacionMovimiento(
    duracionMs: Int,
    reducido: Boolean,
    curva: Easing = CurvaQhawak.estandar,
): FiniteAnimationSpec<T> = if (reducido || duracionMs <= 0) {
    snap()
} else {
    tween(durationMillis = duracionMs, easing = curva)
}
