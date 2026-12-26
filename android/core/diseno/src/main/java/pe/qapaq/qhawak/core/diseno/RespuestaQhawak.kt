package pe.qapaq.qhawak.core.diseno

import androidx.compose.runtime.Composable
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback

/** Vibración ligera solo al confirmar o al terminar. P11 y las guías no la usan. */
@Composable
fun recordarConfirmacionHaptica(permitida: Boolean = true): () -> Unit {
    val haptica = LocalHapticFeedback.current
    val reducido = movimientoReducido()
    return {
        if (permitida && !reducido) {
            haptica.performHapticFeedback(HapticFeedbackType.TextHandleMove)
        }
    }
}
