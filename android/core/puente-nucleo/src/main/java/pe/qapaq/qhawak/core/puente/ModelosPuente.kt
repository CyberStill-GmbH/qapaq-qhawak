package pe.qapaq.qhawak.core.puente

/** Lo que recogió Android. Cada motor tiene la suya, y las pantallas no distinguen cuál es. */
sealed interface ObservacionPuente

/** Para el motor anterior. */
data class ObservacionActual(
    val instanteEpochMs: Long,
    val paquetePropio: String,
    val certificadoPropioSha256: String,
    val apps: List<AppPuente>,
    val accesibilidad: List<ServicioPuente>,
    val administradores: List<AdminPuente>,
    val depuracionUsb: LecturaPuente,
    val depuracionInalambrica: LecturaPuente,
    val api: UInt,
) : ObservacionPuente

/** Para el motor nuevo. Los documentos JSON son los del contrato v1 de `deteccion/`. */
data class ObservacionDeteccion(
    val instanteEpochMs: Long,
    /** Día en el teléfono, AAAA-MM-DD. */
    val hoy: String,
    /** Cuándo empezó, con un reloj que no retrocede. Una recolección más vieja no sustituye a otra más nueva. */
    val orden: Long,
    val dispositivo: String?,
    val apps: List<String>,
    /** `null` si Android no dio la lista completa. */
    val inventario: List<String>?,
    val pendientes: List<String>,
    val sinDescribir: Int,
    val almacen: AlmacenPuente,
) : ObservacionPuente

@Suppress("FunctionName", "LongParameterList")
fun ObservacionPuente(
    instanteEpochMs: Long,
    paquetePropio: String,
    certificadoPropioSha256: String,
    apps: List<AppPuente>,
    accesibilidad: List<ServicioPuente>,
    administradores: List<AdminPuente>,
    depuracionUsb: LecturaPuente,
    depuracionInalambrica: LecturaPuente,
    api: UInt,
): ObservacionPuente = ObservacionActual(
    instanteEpochMs, paquetePropio, certificadoPropioSha256, apps, accesibilidad, administradores, depuracionUsb,
    depuracionInalambrica, api,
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
    /** Lo que aconseja el motor nuevo. Hay que guardarlo: sin él, el núcleo daría un consejo general. */
    val consejo: ConsejoPuente? = null,
)

data class ConsejoPuente(
    val porQueImporta: String,
    val queHacer: String,
    val pasos: List<String>,
    val reconocible: Boolean,
    val abreFicha: Boolean,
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
