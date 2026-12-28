package pe.qapaq.qhawak.core.puente

data class ObservacionPuente(
    val instanteEpochMs: Long,
    val paquetePropio: String,
    val certificadoPropioSha256: String,
    val apps: List<AppPuente>,
    val accesibilidad: List<ServicioPuente>,
    val administradores: List<AdminPuente>,
    val depuracionUsb: LecturaPuente,
    val depuracionInalambrica: LecturaPuente,
    val api: UInt,
)

data class AppPuente(
    val paquete: String,
    val etiqueta: String,
    val sistema: Boolean,
    val instalador: String?,
    val certificadoSha256: String?,
)

data class ServicioPuente(val paquete: String, val componente: String, val etiqueta: String)
data class AdminPuente(val paquete: String, val componente: String, val etiqueta: String)

enum class LecturaPuente { ACTIVADA, DESACTIVADA, NO_COMPROBABLE, NO_APLICA }

data class ResumenPuente(
    val instanteEpochMs: Long,
    val hallazgosPorRevisar: UInt,
    val hallazgosUrgentes: UInt,
    val reconocidos: UInt,
    val informativos: UInt,
    val noComprobables: UInt,
    val incompleta: Boolean,
    val appsConAccesosSensibles: UInt,
    val categoriasAccesosComprobadas: List<String> = listOf("accesibilidad", "administracion"),
)

data class HallazgoPuente(
    val id: String,
    val tipo: String,
    val estado: String,
    val gravedad: String,
    val titulo: String,
    val detalle: String,
    val paquete: String?,
    val nombreApp: String?,
    val abreAlertaEspia: Boolean,
)

data class DetallePuente(
    val hallazgo: HallazgoPuente,
    val queHacer: String,
    val porQueImporta: String,
    val evidencia: String,
)

data class GuiaPuente(
    val titulo: String,
    val pasos: List<String>,
    val fabricanteSinVerificar: Boolean,
    val paquete: String?,
)
