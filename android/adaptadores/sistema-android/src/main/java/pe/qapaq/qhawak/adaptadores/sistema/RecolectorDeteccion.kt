package pe.qapaq.qhawak.adaptadores.sistema

import android.content.Context
import android.os.SystemClock
import java.io.File
import java.io.IOException
import java.time.Instant
import java.time.ZoneId
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.isActive
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import pe.qapaq.qhawak.core.puente.AlmacenPuente
import pe.qapaq.qhawak.core.puente.ObservacionDeteccion
import pe.qapaq.qhawak.deteccion.recolector.Cancelacion
import pe.qapaq.qhawak.deteccion.recolector.InventarioIlegible
import pe.qapaq.qhawak.deteccion.recolector.Receptor
import pe.qapaq.qhawak.deteccion.recolector.Recolector
import pe.qapaq.qhawak.deteccion.recolector.android.recolectorAndroid
import pe.qapaq.qhawak.deteccion.recolector.contrato.escribirObservacionApp
import pe.qapaq.qhawak.deteccion.recolector.contrato.escribirObservacionDispositivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionApp
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionDispositivo

/** Recoge lo que revisa el motor nuevo. Hay una sola recolección a la vez en el proceso. */
class RecolectorDeteccion internal constructor(
    private val carpeta: File,
    private val almacen: AlmacenPuente,
    private val relojNs: () -> Long,
    private val recolector: (etiquetas: Boolean) -> Recolector,
) : Recoleccion {
    constructor(contexto: Context) : this(
        contexto.applicationContext.noBackupFilesDir,
        AlmacenesDeteccion(contexto),
        SystemClock::elapsedRealtimeNanos,
        { etiquetas -> recolectorAndroid(contexto, etiquetas) },
    )

    override suspend fun recolectar(ahoraEpochMs: Long): ObservacionDeteccion = UNA_A_LA_VEZ.withLock {
        withContext(Dispatchers.IO) {
            val cancelacion = Cancelacion { !isActive }
            val orden = relojNs()
            val apps = mutableListOf<String>()
            var telefono: String? = null
            val receptor = object : Receptor {
                override fun dispositivo(observacion: ObservacionDispositivo) {
                    telefono = escribirObservacionDispositivo(observacion)
                }

                override fun app(observacion: ObservacionApp, avance: Int, total: Int) {
                    apps += escribirObservacionApp(observacion)
                }
            }
            val resumen = conMarca { etiquetas ->
                try {
                    recolector(etiquetas).recolectar(receptor, cancelacion, LIMITE_MS, primero = pendientes)
                } catch (_: InventarioIlegible) {
                    throw SinListaDeApps()
                }
            }
            ensureActive()
            pendientes = resumen.pendientes
            ObservacionDeteccion(
                instanteEpochMs = ahoraEpochMs,
                hoy = Instant.ofEpochMilli(ahoraEpochMs).atZone(ZoneId.systemDefault()).toLocalDate().toString(),
                orden = orden,
                dispositivo = telefono,
                apps = apps,
                inventario = resumen.inventario?.toList(),
                pendientes = resumen.pendientes.toList(),
                sinDescribir = resumen.sinDescribir,
                almacen = almacen,
            )
        }
    }

    /**
     * Una app puede cerrar Qhawak con un nombre enorme. Si la marca de la vez anterior sigue ahí, esta vez no se leen los
     * nombres.
     */
    private inline fun <T> conMarca(accion: (etiquetas: Boolean) -> T): T {
        val marca = File(carpeta, "revision-en-curso")
        val nueva = try {
            marca.createNewFile()
        } catch (_: IOException) {
            true
        }
        try {
            return accion(nueva)
        } finally {
            marca.delete()
        }
    }

    companion object {
        private const val LIMITE_MS = 45_000L
        private val UNA_A_LA_VEZ = Mutex()

        /** Las que no dio tiempo a leer. Van primero la próxima vez. Solo se usa con el cerrojo. */
        private var pendientes = emptySet<String>()

        /** Son nombres de apps: se van con los demás datos. */
        suspend fun olvidarPendientes() = UNA_A_LA_VEZ.withLock { pendientes = emptySet() }
    }
}

/** El mensaje lo ve la persona. */
class SinListaDeApps :
    Exception("Android no dio la lista de apps y no se revisó nada. El resultado anterior no cambió. Vuelve a revisar.")
