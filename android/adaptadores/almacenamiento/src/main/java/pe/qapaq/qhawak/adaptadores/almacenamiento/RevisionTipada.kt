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

data class RevisionGuardada(
    val resumen: ResumenPuente?,
    val hallazgos: List<HallazgoPuente>,
)

private object RevisionSerializer : Serializer<RevisionGuardada> {
    override val defaultValue = RevisionGuardada(null, emptyList())

    override suspend fun readFrom(input: InputStream): RevisionGuardada {
        val texto = input.readBytes().toString(Charsets.UTF_8)
        if (texto.isBlank()) return defaultValue
        val lineas = texto.lineSequence().filter { it.isNotBlank() }.toList()
        if (lineas.isEmpty() || !lineas[0].startsWith("R|")) return defaultValue
        val r = lineas[0].split("|")
        if (r.size < 8) return defaultValue
        val hallazgos = lineas.drop(1).mapNotNull { linea ->
            val c = linea.split("|")
            if (c.size < 10 || c[0] != "H") null
            else HallazgoPuente(
                id = c[1], tipo = c[2], estado = c[3], gravedad = c[4],
                titulo = c[5], detalle = c[6].replace("\\n", "\n"),
                paquete = c[7].ifBlank { null }, nombreApp = c[8].ifBlank { null },
                abreAlertaEspia = c[9] == "1",
            )
        }
        val apps = if (r.size >= 9) r[8].toUInt() else contarAppsConAccesos(hallazgos)
        val categorias = if (r.size >= 10 && r[9].isNotBlank()) {
            r[9].split(",").filter { it.isNotBlank() }
        } else {
            listOf("accesibilidad", "administracion")
        }
        val resumen = ResumenPuente(
            instanteEpochMs = r[1].toLong(),
            hallazgosPorRevisar = r[2].toUInt(),
            hallazgosUrgentes = r[3].toUInt(),
            reconocidos = r[4].toUInt(),
            informativos = r[5].toUInt(),
            noComprobables = r[6].toUInt(),
            incompleta = r[7] == "1",
            appsConAccesosSensibles = apps,
            categoriasAccesosComprobadas = categorias,
        )
        return RevisionGuardada(resumen, hallazgos)
    }

    override suspend fun writeTo(t: RevisionGuardada, output: OutputStream) {
        val resumen = t.resumen
        val sb = StringBuilder()
        if (resumen != null) {
            sb.append("R|${resumen.instanteEpochMs}|${resumen.hallazgosPorRevisar}|${resumen.hallazgosUrgentes}|")
            sb.append("${resumen.reconocidos}|${resumen.informativos}|${resumen.noComprobables}|")
            sb.append(if (resumen.incompleta) "1" else "0").append('|')
            sb.append(resumen.appsConAccesosSensibles).append('|')
            sb.append(resumen.categoriasAccesosComprobadas.joinToString(",")).append('\n')
        }
        for (h in t.hallazgos) {
            sb.append("H|${h.id}|${h.tipo}|${h.estado}|${h.gravedad}|")
            sb.append("${san(h.titulo)}|${san(h.detalle)}|${h.paquete.orEmpty()}|${h.nombreApp.orEmpty()}|")
            sb.append(if (h.abreAlertaEspia) "1" else "0").append('\n')
        }
        output.write(sb.toString().toByteArray(Charsets.UTF_8))
    }

    private fun san(valor: String) = valor.replace("|", "/").replace("\n", "\\n")

    private fun contarAppsConAccesos(hallazgos: List<HallazgoPuente>): UInt =
        hallazgos
            .filter { it.tipo == "acceso" && it.estado != "correcto" }
            .mapNotNull { it.paquete }
            .toSet()
            .size
            .toUInt()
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
