package pe.qapaq.qhawak

import androidx.compose.ui.test.ComposeTimeoutException
import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.printToString

fun ComposeTestRule.esperarHasta(timeoutMs: Long = 5_000, condicion: () -> Boolean) {
    try {
        waitUntil(timeoutMs, condicion)
    } catch (tiempo: ComposeTimeoutException) {
        val arbol = try {
            onRoot(useUnmergedTree = true).printToString()
        } catch (error: Throwable) {
            error.toString()
        }
        throw AssertionError("La pantalla no llegó al estado esperado.\n$arbol", tiempo)
    }
}
