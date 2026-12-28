package pe.qapaq.qhawak.core.diseno

import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally

/**
 * Transiciones de navegación. El elemento compartido de tarjeta a detalle
 * no se usa: en Compose BOM 2024.10.01 esa API sigue experimental.
 */
object TransicionesQhawak {
    fun entradaPestana(reducido: Boolean): EnterTransition =
        if (reducido) EnterTransition.None else fadeIn(
            animationSpec = especificacionMovimiento(MovimientoQhawak.rapidoMs, false),
        )

    fun salidaPestana(reducido: Boolean): ExitTransition =
        if (reducido) ExitTransition.None else fadeOut(
            animationSpec = especificacionMovimiento(MovimientoQhawak.rapidoMs, false),
        )

    fun entradaDetalle(reducido: Boolean): EnterTransition =
        if (reducido) {
            EnterTransition.None
        } else {
            slideInHorizontally(
                animationSpec = especificacionMovimiento(MovimientoQhawak.normalMs, false),
            ) { ancho -> ancho / 8 } + fadeIn(
                animationSpec = especificacionMovimiento(MovimientoQhawak.normalMs, false),
            )
        }

    fun salidaDetalle(reducido: Boolean): ExitTransition =
        if (reducido) {
            ExitTransition.None
        } else {
            slideOutHorizontally(
                animationSpec = especificacionMovimiento(MovimientoQhawak.normalMs, false),
            ) { ancho -> -ancho / 12 } + fadeOut(
                animationSpec = especificacionMovimiento(MovimientoQhawak.rapidoMs, false),
            )
        }

    fun entradaAlVolver(reducido: Boolean): EnterTransition =
        if (reducido) {
            EnterTransition.None
        } else {
            slideInHorizontally(
                animationSpec = especificacionMovimiento(MovimientoQhawak.normalMs, false),
            ) { ancho -> -ancho / 8 } + fadeIn(
                animationSpec = especificacionMovimiento(MovimientoQhawak.normalMs, false),
            )
        }

    fun salidaAlVolver(reducido: Boolean): ExitTransition =
        if (reducido) {
            ExitTransition.None
        } else {
            slideOutHorizontally(
                animationSpec = especificacionMovimiento(MovimientoQhawak.normalMs, false),
            ) { ancho -> ancho / 8 } + fadeOut(
                animationSpec = especificacionMovimiento(MovimientoQhawak.rapidoMs, false),
            )
        }

    fun entradaSinMovimiento(): EnterTransition = EnterTransition.None

    fun salidaSinMovimiento(): ExitTransition = ExitTransition.None
}
