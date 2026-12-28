package pe.qapaq.qhawak.core.puente

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import uniffi.qhawak.AdminFfi
import uniffi.qhawak.AppFfi
import uniffi.qhawak.LecturaFfi
import uniffi.qhawak.ObservacionFfi
import uniffi.qhawak.ServicioFfi
import uniffi.qhawak.clasificarPaquete
import uniffi.qhawak.ejecutarRevisionFfi
import uniffi.qhawak.etapaRevisionFfi
import uniffi.qhawak.hallazgoSiguePresenteFfi
import uniffi.qhawak.listarHallazgosFfi
import uniffi.qhawak.obtenerDetalleFfi
import uniffi.qhawak.obtenerGuiaFfi
import uniffi.qhawak.obtenerResumenFfi
import uniffi.qhawak.reconocerHallazgoFfi
import uniffi.qhawak.restaurarRevisionFfi
import uniffi.qhawak.volverARevisarFfi

object PuenteNucleo {
    suspend fun ejecutarRevision(observacion: ObservacionPuente): ResumenPuente = withContext(Dispatchers.Default) {
        ejecutarRevisionFfi(observacion.aFfi()).aPuente()
    }

    suspend fun obtenerResumen(): ResumenPuente = withContext(Dispatchers.Default) {
        obtenerResumenFfi().aPuente()
    }

    suspend fun listarHallazgos(): List<HallazgoPuente> = withContext(Dispatchers.Default) {
        listarHallazgosFfi().map { it.aHallazgoPuente() }
    }

    suspend fun clasificar(paquete: String): UByte = withContext(Dispatchers.Default) {
        clasificarPaquete(paquete)
    }

    /** Etapa real del núcleo: 0 inactiva, 1 evaluando, 2 guardando, 3 terminada. */
    fun etapaRevision(): UByte = etapaRevisionFfi()

    suspend fun restaurar(instanteEpochMs: Long, hallazgos: List<HallazgoPuente>) = withContext(Dispatchers.Default) {
        restaurarRevisionFfi(instanteEpochMs, hallazgos.map { it.aHallazgoFfi() })
    }

    suspend fun obtenerDetalle(id: String): DetallePuente = withContext(Dispatchers.Default) {
        val detalle = obtenerDetalleFfi(id)
        DetallePuente(
            hallazgo = detalle.hallazgo.aHallazgoPuente(),
            queHacer = detalle.queHacer,
            porQueImporta = detalle.porQueImporta,
            evidencia = detalle.evidencia,
        )
    }

    suspend fun obtenerGuia(id: String, fabricante: String): GuiaPuente = withContext(Dispatchers.Default) {
        val guia = obtenerGuiaFfi(id, fabricante)
        GuiaPuente(guia.titulo, guia.pasos, guia.fabricanteSinVerificar, guia.paquete)
    }

    suspend fun siguePresente(id: String): Boolean = withContext(Dispatchers.Default) {
        hallazgoSiguePresenteFfi(id)
    }

    suspend fun reconocer(id: String): ResumenPuente = withContext(Dispatchers.Default) {
        reconocerHallazgoFfi(id).aPuente()
    }

    suspend fun volverARevisar(id: String): ResumenPuente = withContext(Dispatchers.Default) {
        volverARevisarFfi(id).aPuente()
    }
}

private fun ObservacionPuente.aFfi() = ObservacionFfi(
    instanteEpochMs = instanteEpochMs,
    paquetePropio = paquetePropio,
    certificadoPropioSha256 = certificadoPropioSha256,
    apps = apps.map {
        AppFfi(it.paquete, it.etiqueta, it.sistema, it.instalador, it.certificadoSha256)
    },
    accesibilidad = accesibilidad.map { ServicioFfi(it.paquete, it.componente, it.etiqueta) },
    administradores = administradores.map { AdminFfi(it.paquete, it.componente, it.etiqueta) },
    depuracionUsb = depuracionUsb.aFfi(),
    depuracionInalambrica = depuracionInalambrica.aFfi(),
    api = api,
)

private fun LecturaPuente.aFfi() = when (this) {
    LecturaPuente.ACTIVADA -> LecturaFfi.ACTIVADA
    LecturaPuente.DESACTIVADA -> LecturaFfi.DESACTIVADA
    LecturaPuente.NO_COMPROBABLE -> LecturaFfi.NO_COMPROBABLE
    LecturaPuente.NO_APLICA -> LecturaFfi.NO_APLICA
}

private fun uniffi.qhawak.ResumenFfi.aPuente() = ResumenPuente(
    instanteEpochMs = instanteEpochMs,
    hallazgosPorRevisar = hallazgosPorRevisar,
    hallazgosUrgentes = hallazgosUrgentes,
    reconocidos = reconocidos,
    informativos = informativos,
    noComprobables = noComprobables,
    incompleta = incompleta,
    appsConAccesosSensibles = appsConAccesosSensibles,
    categoriasAccesosComprobadas = categoriasAccesosComprobadas,
)

