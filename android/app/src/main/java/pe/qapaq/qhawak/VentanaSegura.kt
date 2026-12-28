package pe.qapaq.qhawak

import android.app.Dialog
import android.view.Window
import android.view.WindowManager

/** Aplica o retira FLAG_SECURE en la ventana de la actividad o de un diálogo. */
fun Window.aplicarVentanaSegura(activa: Boolean) {
    if (activa) {
        addFlags(WindowManager.LayoutParams.FLAG_SECURE)
    } else {
        clearFlags(WindowManager.LayoutParams.FLAG_SECURE)
    }
}

fun Dialog.aplicarVentanaSegura(activa: Boolean) {
    window?.aplicarVentanaSegura(activa)
}

fun Window.tieneVentanaSegura(): Boolean =
    attributes.flags and WindowManager.LayoutParams.FLAG_SECURE != 0
