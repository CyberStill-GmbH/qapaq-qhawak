package pe.qapaq.qhawak

/** Los recuentos describen el inventario visible del perfil actual, no todo el dispositivo. */
data class Cobertura(
    val appsVisibles: Int?,
    val appsCotejadas: Int?,
    val catalogoConsultado: Boolean
)

data class Revision(val secciones: List<Seccion>, val cobertura: Cobertura)

internal fun describirCobertura(cobertura: Cobertura): String = buildString {
    val visibles = cobertura.appsVisibles
    append(if (visibles == null) "Inventario visible: no se pudo verificar."
        else "Apps visibles consultadas: $visibles.")
    append("\n")
    val cotejadas = cobertura.appsCotejadas
    append(if (cotejadas == null) "Cotejo del inventario con el catálogo: sin verificar."
        else "Apps del inventario cotejadas con el catálogo: $cotejadas.")
    append("\nOtros perfiles y las apps que Android no muestra quedan fuera. No podemos contar las apps ocultas.")
}

internal fun estadoDeRevision(resumen: Resumen, cobertura: Cobertura): String = when {
    resumen.pendientes > 0 ->
        "Señales para revisar: ${resumen.pendientes} · Resultados sin verificar: ${resumen.sinVerificar}"
    cobertura.appsCotejadas == null || cobertura.appsCotejadas == 0 ||
        cobertura.appsCotejadas != cobertura.appsVisibles ->
        "No se detectaron señales en las comprobaciones realizadas. Cobertura de apps incompleta."
    resumen.sinVerificar > 0 ->
        "No se detectaron señales para revisar · Resultados sin verificar: ${resumen.sinVerificar}"
    else -> "Sin hallazgos en las apps y comprobaciones revisadas."
}
