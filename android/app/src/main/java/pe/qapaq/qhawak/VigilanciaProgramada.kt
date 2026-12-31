package pe.qapaq.qhawak

import android.content.Context
import android.os.PowerManager
import androidx.work.Constraints
import androidx.work.CoroutineWorker
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkInfo
import androidx.work.WorkManager
import androidx.work.WorkerParameters
import pe.qapaq.qhawak.adaptadores.almacenamiento.RepositorioRevisionLocal
import pe.qapaq.qhawak.core.puente.PuenteNucleo
import java.util.concurrent.TimeUnit
import kotlinx.coroutines.CancellationException

object VigilanciaProgramada {
    const val NOMBRE = "vigilancia_qhawak"

    fun programar(contexto: Context) {
        val pedido = PeriodicWorkRequestBuilder<RevisionPeriodicaWorker>(15, TimeUnit.MINUTES)
            .setConstraints(
                Constraints.Builder()
                    .setRequiresBatteryNotLow(true)
                    .build(),
            )
            .build()
        WorkManager.getInstance(contexto).enqueueUniquePeriodicWork(
            NOMBRE,
            ExistingPeriodicWorkPolicy.UPDATE,
            pedido,
        )
    }

    fun cancelar(contexto: Context) {
        WorkManager.getInstance(contexto).cancelUniqueWork(NOMBRE)
    }

    fun estaProgramada(contexto: Context): Boolean {
        val trabajos = WorkManager.getInstance(contexto).getWorkInfosForUniqueWork(NOMBRE).get()
        return trabajos.any { it.state == WorkInfo.State.ENQUEUED || it.state == WorkInfo.State.RUNNING }
    }

    fun bateriaBaja(contexto: Context): Boolean {
        val energia = contexto.getSystemService(PowerManager::class.java) ?: return false
        return energia.isPowerSaveMode
    }
}

class RevisionPeriodicaWorker(
    contexto: Context,
    parametros: WorkerParameters,
) : CoroutineWorker(contexto, parametros) {
    override suspend fun doWork(): Result {
        return try {
            val revision = RepositorioRevisionLocal(applicationContext)
            SecuenciaRevision.restaurar(revision)
            val recolector = recoleccionDeEstaCompilacion(applicationContext)
            PuenteNucleo.ejecutarRevision(recolector.recolectar(System.currentTimeMillis()))
            SecuenciaRevision.guardarActual(revision)
            Result.success()
        } catch (cancelada: CancellationException) {
            throw cancelada
        } catch (_: Exception) {
            Result.retry()
        }
    }
}
