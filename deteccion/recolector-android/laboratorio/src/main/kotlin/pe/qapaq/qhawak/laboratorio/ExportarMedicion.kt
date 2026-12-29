package pe.qapaq.qhawak.laboratorio

import android.app.Activity
import android.app.Instrumentation
import android.os.Build
import android.os.Bundle
import android.os.Debug
import android.os.SystemClock
import java.io.File
import java.io.IOException
import java.io.RandomAccessFile
import pe.qapaq.qhawak.deteccion.recolector.Cancelacion
import pe.qapaq.qhawak.deteccion.recolector.Final
import pe.qapaq.qhawak.deteccion.recolector.Receptor
import pe.qapaq.qhawak.deteccion.recolector.Resumen
import pe.qapaq.qhawak.deteccion.recolector.android.AjustesAndroid
import pe.qapaq.qhawak.deteccion.recolector.android.archivosDeApp
import pe.qapaq.qhawak.deteccion.recolector.android.observarQhawak
import pe.qapaq.qhawak.deteccion.recolector.android.observarRetirada
import pe.qapaq.qhawak.deteccion.recolector.android.recolectorAndroid
import pe.qapaq.qhawak.deteccion.recolector.contrato.escribirObservacionApp
import pe.qapaq.qhawak.deteccion.recolector.contrato.escribirObservacionDispositivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.AccionSistema
import pe.qapaq.qhawak.deteccion.recolector.modelo.Lectura
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionApp
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionDispositivo

/**
 * Escribe `files/medicion.jsonl` con lo necesario para medir falsos positivos. Se lanza a mano:
 *
 * `adb shell am instrument -w pe.qapaq.qhawak.laboratorio/.ExportarMedicion`
 *
 * No exporta el inventario. Solo salen las apps que elige [seleccionar], entre ellas las que se nombren con
 * `-e paquetes a.b,c.d`. De las demás solo sale cuántas son.
 *
 * Con `-e etiquetas no` repite la revisión sin leer nombres, como debe hacer la app si una anterior se cerró a mitad. Con
 * `-e prueba cancelacion` no exporta nada: comprueba que se puede cancelar en cualquier momento y seguir después. Con
 * `-e prueba archivos` cuenta cuántas apps dejan leer sus archivos, y con `-e prueba propia` dice qué ve de sí misma.
 * `-e prueba iconos` escribe `files/iconos.jsonl` con el nombre y el icono reducido de cada app, solo en un emulador.
 * `-e prueba retirada` mira qué quedó de la primera app pedida; `-e prueba ajustes`, qué pantalla abriría cada paso, y
 * `-e prueba abrir -e accion x` abre una.
 *
 * Es una [Instrumentation] sin UiAutomation, porque UiAutomation detiene los servicios de accesibilidad que se miden.
 */
class ExportarMedicion : Instrumentation() {
    private var pedidas = emptySet<String>()
    private var etiquetas = true
    private var prueba: String? = null
    private var accion: String? = null

    override fun onCreate(argumentos: Bundle?) {
        super.onCreate(argumentos)
        pedidas = argumentos?.getString("paquetes").orEmpty().split(',').filter { it.isNotBlank() }.toSet()
        etiquetas = argumentos?.getString("etiquetas") != "no"
        prueba = argumentos?.getString("prueba")
        accion = argumentos?.getString("accion")
        start()
    }

    override fun onStart() {
        super.onStart()
        val resultado = Bundle()
        val codigo = try {
            resultado.putString(REPORT_KEY_STREAMRESULT, "\n" + ejecutar() + "\n")
            Activity.RESULT_OK
        } catch (error: Exception) {
            // El mensaje podría citar una app: solo se informa el tipo.
            resultado.putString(REPORT_KEY_STREAMRESULT, "\nFalló: ${error.javaClass.simpleName}\n")
            Activity.RESULT_CANCELED
        }
        finish(codigo, resultado)
    }

    private fun ejecutar() = when (prueba) {
        "cancelacion" -> cancelar()
        "archivos" -> archivos()
        "propia" -> propia()
        "retirada" -> retirada()
        "iconos" -> iconos()
        "ajustes" -> ajustes()
        "abrir" -> AjustesAndroid(targetContext).abrir(AccionSistema.entries.first { it.nombre == accion }, pedidas.first()).name
        else -> exportar()
    }

    /** Lee el principio y el final de cada archivo, que es donde el motor empieza. */
    private fun archivos(): String {
        val paquetes = targetContext.packageManager
        val nombres = Pasada().apps.map { it.paquete }
        val inicio = SystemClock.elapsedRealtime()
        var legibles = 0
        var bytes = 0L
        var iguales = true
        for (nombre in nombres) {
            val app = archivosDeApp(paquetes, nombre) ?: continue
            val leidos = app.archivos.all { (ruta, _) ->
                try {
                    RandomAccessFile(ruta, "r").use { archivo ->
                        archivo.seek(maxOf(0, archivo.length() - 22))
                        archivo.read() >= 0
                    }
                } catch (_: IOException) {
                    false
                }
            }
            if (leidos) legibles++
            bytes += app.archivos.sumOf { it.second }
            iguales = iguales && app == archivosDeApp(paquetes, nombre)
        }
        return """{"apps":${nombres.size},"legibles":$legibles,"iguales":$iguales,"mb":${bytes shr 20},""" +
            """"ms":${SystemClock.elapsedRealtime() - inicio}}"""
    }

    /** Los nombres de las demás apps no salen: solo si está una de las pedidas. */
    private fun propia(): String {
        val propia = observarQhawak(targetContext, null)
        fun pedida(lectura: Lectura<Set<String>>) =
            (lectura as? Lectura.Presente)?.valor.orEmpty().any(pedidas::contains)
        return """{"depurable":"${estado(propia.depurable)}","depurador":"${estado(propia.depurador)}",""" +
            """"certificados":"${estado(propia.certificados)}","ventana":"${estado(propia.ventanaTapada)}",""" +
            """"en_marcha":${pedida(propia.accesibilidadEnMarcha)},"autorizada":${pedida(propia.accesibilidadAutorizada)}}"""
    }

    private fun estado(lectura: Lectura<*>) = when (lectura) {
        is Lectura.Presente -> "presente"
        Lectura.Ausente -> "ausente"
        is Lectura.NoComprobable -> "no_comprobable"
    }

    /** Para medir cuánto se parecen dos iconos cualesquiera. Es un inventario: nunca en el teléfono de una persona. */
    private fun iconos(): String {
        if (!esEmulador()) return "Falló: solo en un emulador"
        val lineas = mutableListOf<String>()
        val receptor = object : Receptor {
            override fun dispositivo(observacion: ObservacionDispositivo) = Unit
            override fun app(observacion: ObservacionApp, avance: Int, total: Int) {
                if (observacion.visible?.icono is Lectura.Presente) lineas += escribirObservacionApp(observacion)
            }
        }
        val inicio = SystemClock.elapsedRealtime()
        recolectorAndroid(targetContext, iconos = true).recolectar(receptor, { false }, LIMITE_MS)
        File(targetContext.filesDir, "iconos.jsonl").writeText(lineas.joinToString("\n", postfix = "\n"))
        return """{"iconos":${lineas.size},"ms":${SystemClock.elapsedRealtime() - inicio}}"""
    }

    private fun retirada(): String {
        val vista = observarRetirada(targetContext, pedidas.first())
        return """{"archivada":"${estado(vista.archivada)}","con_accesos":"${estado(vista.conAccesos)}",""" +
            """"con_dueno":"${estado(vista.conDueno)}","otro_perfil":"${estado(vista.otroPerfil)}"}"""
    }

    /** Una línea por acción, con la pantalla del sistema que la atiende. */
    private fun ajustes(): String {
        val ajustes = AjustesAndroid(targetContext)
        return AccionSistema.entries.joinToString("\n") {
            "${it.nombre} ${ajustes.pantalla(it, pedidas.first())?.flattenToShortString() ?: "ninguna"}"
        }
    }

    private fun exportar(): String {
        val archivo = File(targetContext.filesDir, "medicion.jsonl")
        archivo.delete()
        val antes = memoria()
        val primera = Pasada()
        val despues = memoria()
        val siguientes = List(REPETICIONES) { Pasada().total }
        if (primera.final != Final.COMPLETA) return "Falló: la recolección no terminó"

        val seleccion = seleccionar(primera.apps, pedidas)
            ?: return "Falló: más de $MAXIMO_EXPORTADAS apps relevantes, no se exporta nada"
        val elegidas = seleccion.apps
        val tiempos = primera.tiempos.sorted()
        // Todos los valores son números o constantes, así que no hay nada que escapar.
        val medicion = """{"contrato":1,"tipo":"medicion","entorno":"${if (esEmulador()) "emulador" else "telefono"}",""" +
            """"apps":${primera.apps.size},"exportadas":${elegidas.size},"sin_leer":${seleccion.sinLeer},"inventario_completo":${primera.completo},""" +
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
        private val resumen = recolectorAndroid(targetContext, etiquetas).recolectar(this, { false }, LIMITE_MS)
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

    /** Cancela antes de empezar, mientras se lista y entre dos apps. Después pide solo lo que faltó. */
    private fun cancelar(): String {
        val recolector = recolectorAndroid(targetContext)
        val leidas = mutableListOf<String>()
        val receptor = object : Receptor {
            override fun dispositivo(observacion: ObservacionDispositivo) = Unit
            override fun app(observacion: ObservacionApp, avance: Int, total: Int) {
                leidas += observacion.paquete
            }
        }
        var consultas = 0
        var pedida = 0L
        /** Dice que sí desde que se cumple [cuando], y anota el momento. */
        fun cancelaSi(cuando: () -> Boolean) = Cancelacion {
            consultas++
            val cancela = pedida != 0L || cuando()
            if (cancela && pedida == 0L) pedida = SystemClock.elapsedRealtime()
            cancela
        }
        fun probar(cuando: () -> Boolean): Pair<Resumen, Long> {
            consultas = 0
            pedida = 0L
            leidas.clear()
            val resumen = recolector.recolectar(receptor, cancelaSi(cuando), LIMITE_MS)
            return resumen to SystemClock.elapsedRealtime() - pedida
        }
        fun Resumen.cancelada() = final == Final.CANCELADA && inventario == null
        val (antes, msAntes) = probar { true }
        val antesBien = antes.cancelada() && leidas.isEmpty()
        // Las primeras miles de consultas se hacen al listar, antes de leer ninguna app.
        val (listando, msListando) = probar { consultas > 500 }
        val listandoBien = listando.cancelada() && leidas.isEmpty()
        val (leyendo, msLeyendo) = probar { leidas.size >= 5 }
        val leyendoBien = leyendo.final == Final.CANCELADA && leidas.size == 5 && leyendo.pendientes.none(leidas::contains)
        val esperadas = leidas.size + leyendo.pendientes.size
        val resto = recolector.recolectar(receptor, { false }, LIMITE_MS, solo = leyendo.pendientes)
        val seguirBien = resto.final == Final.COMPLETA && leidas.size == esperadas && leidas.toSet().size == esperadas
        return """{"antes":$antesBien,"listando":$listandoBien,"leyendo":$leyendoBien,"seguir":$seguirBien,""" +
            """"ms":[$msAntes,$msListando,$msLeyendo],"apps":$esperadas}"""
    }

    /** El PSS incluye los recursos de otras apps, que Android puede soltar. Los propios no. */
    private fun memoria() = Debug.MemoryInfo().also(Debug::getMemoryInfo)

    private fun esEmulador() = Build.HARDWARE == "ranchu" || Build.HARDWARE == "goldfish"

    private companion object {
        const val REPETICIONES = 4
        const val LIMITE_MS = 120_000L
    }
}
