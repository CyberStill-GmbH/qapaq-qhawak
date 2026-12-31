package pe.qapaq.qhawak

import android.content.Context
import android.os.SystemClock
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import pe.qapaq.qhawak.adaptadores.almacenamiento.RepositorioRevisionLocal
import pe.qapaq.qhawak.adaptadores.sistema.AlmacenesDeteccion
import pe.qapaq.qhawak.adaptadores.sistema.Recoleccion
import pe.qapaq.qhawak.adaptadores.sistema.RecolectorDeteccion
import pe.qapaq.qhawak.adaptadores.sistema.RecolectorObservacion
import pe.qapaq.qhawak.core.puente.CasosNucleo
import pe.qapaq.qhawak.core.puente.HallazgoPuente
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

    suspend fun guardarActual(revision: RepositorioRevisionLocal) = cerrojo.withLock {
        val (resumen, hallazgos) = PuenteNucleo.revisionActual()
        revision.guardar(resumen, hallazgos)
    }

    /** El núcleo no lo acepta si ya tiene algo igual de nuevo. */
    suspend fun restaurar(revision: RepositorioRevisionLocal): Pair<ResumenPuente, List<HallazgoPuente>>? =
        cerrojo.withLock {
            val guardada = revision.leer()
            val resumen = guardada.resumen ?: return null
            PuenteNucleo.restaurar(resumen.instanteEpochMs, guardada.hallazgos)
            resumen to guardada.hallazgos
        }

    /** Todo lo que Qhawak sabe del teléfono. Las preferencias no cambian. */
    suspend fun borrarDatos(contexto: Context, revision: RepositorioRevisionLocal) = cerrojo.withLock {
        CasosNucleo(AlmacenesDeteccion(contexto)).borrarTodo(SystemClock.elapsedRealtimeNanos())
        revision.borrar()
    }
}
