package pe.qapaq.qhawak

/** Motivos cerrados: el reporte nunca serializa el texto libre de un hallazgo. */
enum class MotivoAlerta(val evidencia: String, val paso: String) {
    ACCESIBILIDAD(
        "Servicio de accesibilidad activo fuera del catálogo local.",
        "Si no autorizaste el servicio, revísalo en Accesibilidad antes de usar la app."),
    NOTIFICACIONES(
        "Acceso a notificaciones activo; puede leer su contenido.",
        "Si no reconoces ese acceso, revísalo en Acceso a notificaciones."),
    ADMINISTRACION(
        "La app tiene un componente de administración del dispositivo activo.",
        "Confirma con Seguridad si ese administrador está autorizado antes de desactivarlo."),
    CONTROL_REMOTO(
        "El identificador coincide con una herramienta de control remoto del catálogo local.",
        "Si no reconoces la app, no la abras y consulta con Seguridad."),
    ORIGEN(
        "El instalador registrado por Android no es Google Play.",
        "Confirma si la app procede de una fuente autorizada; si no la reconoces, consulta con Seguridad.")
}

data class AlertaApp(val paquete: String, val motivo: MotivoAlerta)

internal const val AVISO_SENAL = "Una señal no confirma que la app sea maliciosa."

private val ID_PAQUETE = Regex("[a-zA-Z][a-zA-Z0-9_]*(\\.[a-zA-Z][a-zA-Z0-9_]*)+")
private val VERSION_CATALOGO = Regex("[0-9a-f]{16}")

/** Único contenido que puede salir: una señal, para un paquete, más la versión del catálogo. */
internal class ReporteSeguridad private constructor(
    val paquete: String,
    val motivo: MotivoAlerta,
    val versionCatalogo: String,
    val catalogoConsultado: Boolean
) {
    val texto: String get() = buildString {
        appendLine("Qapaq Qhawak | Reporte para Seguridad")
        appendLine("App (paquete): $paquete")
        appendLine("Señal: ${motivo.evidencia}")
        appendLine("Catálogo incluido: $versionCatalogo")
        if (!catalogoConsultado) appendLine("No se pudo consultar el catálogo en esta revisión.")
        append(AVISO_SENAL)
    }

    companion object {
        fun crear(hallazgo: Hallazgo, version: String, catalogoConsultado: Boolean): ReporteSeguridad? {
            val alerta = hallazgo.alertaApp ?: return null
            if (hallazgo.estado != Estado.REVISAR || alerta.paquete.length > 255 ||
                !ID_PAQUETE.matches(alerta.paquete) || !VERSION_CATALOGO.matches(version)) return null
            return ReporteSeguridad(alerta.paquete, alerta.motivo, version, catalogoConsultado)
        }
    }
}
