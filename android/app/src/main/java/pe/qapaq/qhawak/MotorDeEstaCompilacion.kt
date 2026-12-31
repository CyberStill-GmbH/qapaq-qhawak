package pe.qapaq.qhawak

import android.content.Context
import android.os.SystemClock
import java.io.IOException
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import pe.qapaq.qhawak.adaptadores.almacenamiento.RepositorioRevisionLocal
import pe.qapaq.qhawak.adaptadores.sistema.AlmacenesDeteccion
import pe.qapaq.qhawak.adaptadores.sistema.Recoleccion
import pe.qapaq.qhawak.adaptadores.sistema.RecolectorDeteccion
import pe.qapaq.qhawak.adaptadores.sistema.RecolectorObservacion
import pe.qapaq.qhawak.core.puente.CasosNucleo
import pe.qapaq.qhawak.core.puente.FalloNucleo
import pe.qapaq.qhawak.core.puente.HallazgoPuente
import pe.qapaq.qhawak.core.puente.ObservacionPuente
import pe.qapaq.qhawak.core.puente.PuenteNucleo
import pe.qapaq.qhawak.core.puente.ResumenPuente

/**
 * El único sitio que elige motor, porque el de la observación es el que la revisa. La publicada sigue con el anterior
 * hasta que se apruebe el cambio: ver el ADR 0012.
 */
fun recoleccionDeEstaCompilacion(contexto: Context): Recoleccion =
    if (BuildConfig.DEBUG) RecolectorDeteccion(contexto) else RecolectorObservacion(contexto)

/**
 * Une la memoria del núcleo con lo guardado. La pantalla y la revisión periódica no se pisan: siempre se guarda lo último
 * que tiene el núcleo, no lo que tenía cada una.
 */
object SecuenciaRevision {
    private val cerrojo = Mutex()

    /** Evalúa y guarda de una vez. Entre medias, otra pantalla enseñaría el resultado con la revisión aún en marcha. */
    suspend fun revisar(observacion: ObservacionPuente, revision: RepositorioRevisionLocal): ResumenPuente =
        withContext(NonCancellable) {
            cerrojo.withLock { PuenteNucleo.ejecutarRevision(observacion).also { guardar(revision) } }
        }

    suspend fun guardarActual(revision: RepositorioRevisionLocal) = cerrojo.withLock { guardar(revision) }

    /**
     * Si el teléfono no deja escribir, por ejemplo por falta de espacio, no falla: lo encontrado tiene que verse igual. Una
     * app podría llenar el almacenamiento para que no se vea.
     */
    private suspend fun guardar(revision: RepositorioRevisionLocal) {
        val (resumen, hallazgos) = PuenteNucleo.revisionActual()
        try {
            revision.guardar(resumen, hallazgos)
        } catch (_: IOException) {
            // Sigue en la memoria del núcleo, y de ahí la toma `restaurar`.
        }
    }

    /**
     * Lo que tiene el núcleo. Lo guardado solo se usa si está vacío, porque nada más lo escribe. `null` si no hay ninguna
     * revisión, o la guardada no se entiende.
     */
    suspend fun restaurar(revision: RepositorioRevisionLocal): Pair<ResumenPuente, List<HallazgoPuente>>? =
        cerrojo.withLock {
            try {
                val guardada = revision.leer()
                guardada.resumen?.let { PuenteNucleo.restaurar(it.instanteEpochMs, guardada.hallazgos) }
            } catch (_: IOException) {
                // Puede haber una en memoria.
            } catch (_: FalloNucleo) {
                // La escribió otra versión de la app.
            }
            try {
                PuenteNucleo.revisionActual()
            } catch (_: FalloNucleo) {
                null
            }
        }

    /** Todo lo que Qhawak sabe del teléfono. Las preferencias no cambian. */
    suspend fun borrarDatos(contexto: Context, revision: RepositorioRevisionLocal) = cerrojo.withLock {
        CasosNucleo(AlmacenesDeteccion(contexto)).borrarTodo(SystemClock.elapsedRealtimeNanos())
        RecolectorDeteccion.olvidarPendientes()
        revision.borrar()
    }
}
