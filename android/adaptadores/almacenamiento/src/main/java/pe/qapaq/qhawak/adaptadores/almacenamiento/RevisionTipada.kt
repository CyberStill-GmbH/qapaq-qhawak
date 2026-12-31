package pe.qapaq.qhawak.adaptadores.almacenamiento

import android.content.Context
import androidx.datastore.core.DataStore
import androidx.datastore.core.Serializer
import androidx.datastore.dataStore
import kotlinx.coroutines.flow.first
import pe.qapaq.qhawak.core.puente.HallazgoPuente
import pe.qapaq.qhawak.core.puente.ResumenPuente
import java.io.InputStream
import java.io.OutputStream

private object RevisionSerializer : Serializer<RevisionGuardada> {
    override val defaultValue = RevisionGuardada(null, emptyList())

    override suspend fun readFrom(input: InputStream): RevisionGuardada =
        leerRevision(input.readBytes().toString(Charsets.UTF_8)) ?: defaultValue

    override suspend fun writeTo(t: RevisionGuardada, output: OutputStream) {
        output.write(escribirRevision(t).toByteArray(Charsets.UTF_8))
    }
}

private val Context.revisionStore: DataStore<RevisionGuardada> by dataStore("revision_qhawak", RevisionSerializer)

class RepositorioRevisionLocal(private val contexto: Context) {
    suspend fun guardar(resumen: ResumenPuente, hallazgos: List<HallazgoPuente>) {
        contexto.revisionStore.updateData { RevisionGuardada(resumen, hallazgos) }
    }

    suspend fun leer(): RevisionGuardada = contexto.revisionStore.data.first()

    suspend fun borrar() {
        contexto.revisionStore.updateData { RevisionGuardada(null, emptyList()) }
    }
}
