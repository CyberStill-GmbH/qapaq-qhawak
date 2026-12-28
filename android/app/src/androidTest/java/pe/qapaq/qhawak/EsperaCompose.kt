package pe.qapaq.qhawak

import android.os.ParcelFileDescriptor
import androidx.compose.ui.test.ComposeTimeoutException
import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.printToString
import androidx.test.platform.app.InstrumentationRegistry

fun ComposeTestRule.esperarHasta(timeoutMs: Long = 5_000, condicion: () -> Boolean) {
    try {
        waitUntil(timeoutMs, condicion)
    } catch (tiempo: ComposeTimeoutException) {
        val arbol = try {
            onRoot(useUnmergedTree = true).printToString()
        } catch (error: Throwable) {
            error.toString()
        }
        throw AssertionError("La pantalla no llegó al estado esperado.\n$arbol\n${logcatReciente()}", tiempo)
    }
}

fun logcatReciente(): String {
    val salida = InstrumentationRegistry.getInstrumentation().uiAutomation
        .executeShellCommand("logcat -d -t 160")
    return ParcelFileDescriptor.AutoCloseInputStream(salida).bufferedReader().use { lector ->
        lector.readText()
            .lineSequence()
            .filter { linea ->
                linea.contains("Qhawak") ||
                    linea.contains("AndroidRuntime") ||
                    linea.contains("DataStore") ||
                    linea.contains("Exception") ||
                    linea.contains("qhawak")
            }
            .joinToString("\n")
    }
}
