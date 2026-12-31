package pe.qapaq.qhawak.adaptadores.almacenamiento

import pe.qapaq.qhawak.core.puente.ConsejoPuente
import pe.qapaq.qhawak.core.puente.HallazgoPuente
import pe.qapaq.qhawak.core.puente.ResumenPuente

data class RevisionGuardada(
    val resumen: ResumenPuente?,
    val hallazgos: List<HallazgoPuente>,
)

/** Una línea por fila, con los campos separados por barras. `null` si no hay nada que se entienda. */
internal fun leerRevision(texto: String): RevisionGuardada? = try {
    leerLineas(texto.lineSequence().filter { it.isNotBlank() }.toList())
} catch (_: NumberFormatException) {
    null
}

private fun leerLineas(lineas: List<String>): RevisionGuardada? {
    val r = lineas.firstOrNull()?.split("|") ?: return null
    if (r[0] != "R" || r.size < 8) return null
    val hallazgos = lineas.drop(1).mapNotNull { linea -> leerHallazgo(linea.split("|").map(::sinEscapar)) }
    val resumen = ResumenPuente(
        instanteEpochMs = r[1].toLong(),
        hallazgosPorRevisar = r[2].toUInt(),
        hallazgosUrgentes = r[3].toUInt(),
        reconocidos = r[4].toUInt(),
        informativos = r[5].toUInt(),
        noComprobables = r[6].toUInt(),
        incompleta = r[7] == "1",
        appsConAccesosSensibles = if (r.size >= 9) r[8].toUInt() else contarAppsConAccesos(hallazgos),
        categoriasAccesosComprobadas = if (r.size >= 10) {
            r[9].split(",").filter { it.isNotBlank() }
        } else {
            listOf("accesibilidad", "administracion")
        },
    )
    return RevisionGuardada(resumen, hallazgos)
}

private fun leerHallazgo(c: List<String>): HallazgoPuente? {
    if (c.size < 10 || c[0] != "H") return null
    return HallazgoPuente(
        id = c[1], tipo = c[2], estado = c[3], gravedad = c[4], titulo = c[5], detalle = c[6],
        paquete = c[7].ifBlank { null }, nombreApp = c[8].ifBlank { null },
        abreAlertaEspia = c[9] == "1",
        // Las revisiones del motor anterior no lo llevan.
        consejo = if (c.size < 14) {
            null
        } else {
            ConsejoPuente(
                porQueImporta = c[10], queHacer = c[11], reconocible = c[12] == "1", abreFicha = c[13] == "1",
                pasos = c.drop(14),
            )
        },
    )
}

internal fun escribirRevision(revision: RevisionGuardada): String = buildString {
    revision.resumen?.run {
        fila(
            "R", "$instanteEpochMs", "$hallazgosPorRevisar", "$hallazgosUrgentes", "$reconocidos", "$informativos",
            "$noComprobables", marca(incompleta), "$appsConAccesosSensibles",
            categoriasAccesosComprobadas.joinToString(","),
        )
    }
    for (h in revision.hallazgos) {
        val consejo = h.consejo?.run {
            listOf(porQueImporta, queHacer, marca(reconocible), marca(abreFicha)) + pasos
        }
        fila(
            "H", h.id, h.tipo, h.estado, h.gravedad, h.titulo, h.detalle, h.paquete.orEmpty(), h.nombreApp.orEmpty(),
            marca(h.abreAlertaEspia), *consejo.orEmpty().toTypedArray(),
        )
    }
}

private fun marca(valor: Boolean) = if (valor) "1" else "0"

private fun StringBuilder.fila(vararg campos: String) {
    campos.joinTo(this, "|", transform = ::escapar)
    append('\n')
}

/** Los nombres de las apps los elige su autor: ninguno puede abrir otro campo ni otra línea. */
private fun escapar(valor: String) =
    valor.replace("\\", "\\\\").replace("|", "\\p").replace("\n", "\\n").replace("\r", "\\r")

private val ESCAPE = Regex("""\\([\\pnr])""")

private fun sinEscapar(valor: String) = ESCAPE.replace(valor) {
    when (it.groupValues[1]) {
        "p" -> "|"
        "n" -> "\n"
        "r" -> "\r"
        else -> "\\"
    }
}

private fun contarAppsConAccesos(hallazgos: List<HallazgoPuente>): UInt =
    hallazgos
        .filter { it.tipo == "acceso" && it.estado != "correcto" }
        .mapNotNull { it.paquete }
        .toSet()
        .size
        .toUInt()
