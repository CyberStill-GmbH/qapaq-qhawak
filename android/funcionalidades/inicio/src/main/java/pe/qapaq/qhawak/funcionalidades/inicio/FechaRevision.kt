package pe.qapaq.qhawak.funcionalidades.inicio

import java.time.Instant
import java.time.LocalDate
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.util.Locale

fun formatearUltimaRevision(
    instanteEpochMs: Long,
    ahoraEpochMs: Long,
    zona: ZoneId,
    locale: Locale,
    hoyTexto: String,
    ayerTexto: String,
): String {
    val instante = Instant.ofEpochMilli(instanteEpochMs).atZone(zona)
    val hoy = Instant.ofEpochMilli(ahoraEpochMs).atZone(zona).toLocalDate()
    val fecha = instante.toLocalDate()
    val hora = instante.format(DateTimeFormatter.ofPattern("HH:mm", locale))
    val dia = fecha.format(DateTimeFormatter.ofPattern("d MMM yyyy", locale))
    val prefijo = when (fecha) {
        hoy -> hoyTexto.format(dia)
        hoy.minusDays(1) -> ayerTexto.format(dia)
        else -> dia
    }
    return "$prefijo · $hora"
}

internal fun esHoy(instanteEpochMs: Long, ahoraEpochMs: Long, zona: ZoneId): Boolean {
    val fecha = Instant.ofEpochMilli(instanteEpochMs).atZone(zona).toLocalDate()
    val hoy = Instant.ofEpochMilli(ahoraEpochMs).atZone(zona).toLocalDate()
    return fecha == hoy
}

internal fun fechaLocal(instanteEpochMs: Long, zona: ZoneId): LocalDate =
    Instant.ofEpochMilli(instanteEpochMs).atZone(zona).toLocalDate()
