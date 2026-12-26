package pe.qapaq.qhawak.laboratorio

import android.app.Activity
import android.app.Instrumentation
import android.os.Build
import android.os.Bundle
import android.os.Debug
import android.os.SystemClock
import java.io.File
import pe.qapaq.qhawak.deteccion.recolector.Final
import pe.qapaq.qhawak.deteccion.recolector.Receptor
import pe.qapaq.qhawak.deteccion.recolector.android.recolectorAndroid
import pe.qapaq.qhawak.deteccion.recolector.contrato.escribirObservacionApp
import pe.qapaq.qhawak.deteccion.recolector.contrato.escribirObservacionDispositivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.Capacidad
import pe.qapaq.qhawak.deteccion.recolector.modelo.Lectura
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionApp
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionDispositivo

/**
 * Escribe `files/medicion.jsonl` con lo necesario para medir falsos positivos. Se lanza a mano:
 *
 * `adb shell am instrument -w pe.qapaq.qhawak.laboratorio/.ExportarMedicion`
 *
 * No exporta el inventario. Solo salen las apps con accesibilidad, lectura de notificaciones o administración sin
 * descartar, las que instalaron a otras y las que se nombren con `-e paquetes a.b,c.d`. De las demás solo sale cuántas
 * son.
 *
 * Es una [Instrumentation] sin UiAutomation, porque UiAutomation detiene los servicios de accesibilidad que se miden.
 */
class ExportarMedicion : Instrumentation() {
    private var pedidas = emptySet<String>()

    override fun onCreate(argumentos: Bundle?) {
        super.onCreate(argumentos)
        pedidas = argumentos?.getString("paquetes").orEmpty().split(',').filter { it.isNotBlank() }.toSet()
        start()
    }

    override fun onStart() {
        super.onStart()
        val resultado = Bundle()
        val codigo = try {
            resultado.putString(REPORT_KEY_STREAMRESULT, "\n" + exportar() + "\n")
            Activity.RESULT_OK
        } catch (error: Exception) {
            // El mensaje podría citar una app: solo se informa el tipo.
            resultado.putString(REPORT_KEY_STREAMRESULT, "\nFalló: ${error.javaClass.simpleName}\n")
            Activity.RESULT_CANCELED
        }
        finish(codigo, resultado)
    }

    private fun exportar(): String {
        val archivo = File(targetContext.filesDir, "medicion.jsonl")
        archivo.delete()
        val antes = memoria()
        val primera = Pasada()
        val despues = memoria()
        val siguientes = List(REPETICIONES) { Pasada().total }
        if (primera.final != Final.COMPLETA) return "Falló: la recolección no terminó"

        val instaladoras = primera.apps.flatMapTo(mutableSetOf()) {
            listOfNotNull(it.origen.instalador.dato(), it.origen.iniciador.dato())
        }
        val elegidas = primera.apps.filter { it.paquete in pedidas || it.paquete in instaladoras || it.interesa() }
        // Si fallaran las lecturas globales, casi ninguna app quedaría descartada y saldría el inventario.
        if (elegidas.size > MAXIMO_EXPORTADAS) return "Falló: demasiadas apps sin descartar, no se exporta nada"
        val tiempos = primera.tiempos.sorted()
        // Todos los valores son números o constantes, así que no hay nada que escapar.
        val medicion = """{"contrato":1,"tipo":"medicion","entorno":"${if (esEmulador()) "emulador" else "telefono"}",""" +
            """"apps":${primera.apps.size},"exportadas":${elegidas.size},"inventario_completo":${primera.completo},""" +
            """"ms_primera":${primera.total},"ms_siguientes":$siguientes,""" +
            """"ms_app_mediana":${tiempos[tiempos.size / 2]},"ms_app_p95":${tiempos[tiempos.size * 95 / 100]},""" +
            """"ms_app_maximo":${tiempos.last()},"kb_monticulo_maximo":${primera.monticuloKb},""" +
            """"kb_pss":[${antes.totalPss},${despues.totalPss}],""" +
            """"kb_propios":[${antes.totalPrivateDirty},${despues.totalPrivateDirty}]}"""
        val lineas = listOf(medicion, escribirObservacionDispositivo(primera.telefono)) +
            elegidas.map(::escribirObservacionApp)
        archivo.writeText(lineas.joinToString("\n", postfix = "\n"))
        return "$medicion\nEscrito files/medicion.jsonl con ${elegidas.size} de ${primera.apps.size} apps"
    }

    /** Una recolección completa, con sus medidas. */
    private inner class Pasada : Receptor {
        val apps = mutableListOf<ObservacionApp>()
        val tiempos = mutableListOf<Long>()
        lateinit var telefono: ObservacionDispositivo
        var monticuloKb = 0L
        private val inicio = SystemClock.elapsedRealtime()
        private var anterior = inicio
        private val resumen = recolectorAndroid(targetContext).recolectar(this, { false }, LIMITE_MS)
        val total = SystemClock.elapsedRealtime() - inicio
        val final = resumen.final
        val completo = resumen.inventario != null

        override fun dispositivo(observacion: ObservacionDispositivo) {
            telefono = observacion
            anterior = SystemClock.elapsedRealtime()
        }

        override fun app(observacion: ObservacionApp, avance: Int, total: Int) {
            val ahora = SystemClock.elapsedRealtime()
            tiempos += ahora - anterior
            anterior = ahora
            val entorno = Runtime.getRuntime()
            monticuloKb = maxOf(monticuloKb, (entorno.totalMemory() - entorno.freeMemory()) / 1024)
            apps += observacion
        }
    }

    private fun ObservacionApp.interesa(): Boolean =
        listOf(Capacidad.ACCESIBILIDAD, Capacidad.NOTIFICACIONES, Capacidad.ADMINISTRADOR)
            .map(capacidades::getValue)
            .any { it.declarado !is Lectura.Ausente && it.activo !is Lectura.Ausente }

    private fun Lectura<String>.dato(): String? = (this as? Lectura.Presente)?.valor

    /** El PSS incluye los recursos de otras apps, que Android puede soltar. Los propios no. */
    private fun memoria() = Debug.MemoryInfo().also(Debug::getMemoryInfo)

    private fun esEmulador() = Build.HARDWARE == "ranchu" || Build.HARDWARE == "goldfish"

    private companion object {
        const val REPETICIONES = 4
        const val MAXIMO_EXPORTADAS = 60
        const val LIMITE_MS = 120_000L
    }
}
