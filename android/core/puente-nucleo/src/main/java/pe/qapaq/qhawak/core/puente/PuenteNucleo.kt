package pe.qapaq.qhawak.core.puente

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import uniffi.qhawak.AdminFfi
import uniffi.qhawak.AppFfi
import uniffi.qhawak.ErrorPuente
import uniffi.qhawak.LecturaFfi
import uniffi.qhawak.ObservacionFfi
import uniffi.qhawak.RecoleccionFfi
import uniffi.qhawak.ServicioFfi
import uniffi.qhawak.clasificarPaquete
import uniffi.qhawak.ejecutarDeteccionFfi
import uniffi.qhawak.ejecutarRevisionFfi
import uniffi.qhawak.etapaRevisionFfi
import uniffi.qhawak.hallazgoSiguePresenteFfi
import uniffi.qhawak.listarHallazgosFfi
import uniffi.qhawak.obtenerDetalleFfi
import uniffi.qhawak.obtenerGuiaFfi
import uniffi.qhawak.obtenerResumenFfi
import uniffi.qhawak.reconocerHallazgoFfi
import uniffi.qhawak.restaurarRevisionFfi
import uniffi.qhawak.revisionActualFfi
import uniffi.qhawak.volverARevisarFfi

object PuenteNucleo {
    suspend fun ejecutarRevision(observacion: ObservacionPuente): ResumenPuente = enNucleo {
        when (observacion) {
            is ObservacionActual -> ejecutarRevisionFfi(observacion.aFfi())
            is ObservacionDeteccion -> ejecutarDeteccionFfi(observacion.aFfi(), observacion.almacen)
        }.aPuente()
    }

    /** Resumen y hallazgos del mismo momento, para guardarlos juntos. */
    suspend fun revisionActual(): Pair<ResumenPuente, List<HallazgoPuente>> = enNucleo {
        val revision = revisionActualFfi()
        revision.resumen.aPuente() to revision.hallazgos.map { it.aHallazgoPuente() }
    }

    suspend fun obtenerResumen(): ResumenPuente = enNucleo {
        obtenerResumenFfi().aPuente()
    }

    suspend fun listarHallazgos(): List<HallazgoPuente> = enNucleo {
        listarHallazgosFfi().map { it.aHallazgoPuente() }
    }

    suspend fun clasificar(paquete: String): UByte = enNucleo {
        clasificarPaquete(paquete)
    }

    /** Etapa real del núcleo: 0 inactiva, 1 evaluando, 2 guardando, 3 terminada. */
    fun etapaRevision(): UByte = etapaRevisionFfi()

    suspend fun restaurar(instanteEpochMs: Long, hallazgos: List<HallazgoPuente>) = enNucleo {
        restaurarRevisionFfi(instanteEpochMs, hallazgos.map { it.aHallazgoFfi() })
    }

    suspend fun obtenerDetalle(id: String): DetallePuente = enNucleo {
        val detalle = obtenerDetalleFfi(id)
        DetallePuente(
            hallazgo = detalle.hallazgo.aHallazgoPuente(),
            queHacer = detalle.queHacer,
            porQueImporta = detalle.porQueImporta,
            evidencia = detalle.evidencia,
        )
    }

    suspend fun obtenerGuia(id: String, fabricante: String): GuiaPuente = enNucleo {
        val guia = obtenerGuiaFfi(id, fabricante)
        GuiaPuente(guia.titulo, guia.pasos, guia.fabricanteSinVerificar, guia.paquete)
    }

    suspend fun siguePresente(id: String): Boolean = enNucleo {
        hallazgoSiguePresenteFfi(id)
    }

    suspend fun reconocer(id: String): ResumenPuente = enNucleo {
        reconocerHallazgoFfi(id).aPuente()
    }

    suspend fun volverARevisar(id: String): ResumenPuente = enNucleo {
        volverARevisarFfi(id).aPuente()
    }
}

/** Fuera del hilo principal y con el mensaje del núcleo tal cual, porque la pantalla lo enseña. */
internal suspend fun <T> enNucleo(accion: () -> T): T = withContext(Dispatchers.Default) {
    try {
        accion()
    } catch (error: ErrorPuente.Fallo) {
        throw FalloNucleo(error.mensaje)
    }
}

/** El núcleo no pudo hacer lo que se le pidió. El mensaje es para la persona. */
class FalloNucleo(mensaje: String) : Exception(mensaje)

private fun ObservacionDeteccion.aFfi() = RecoleccionFfi(
    instanteEpochMs = instanteEpochMs,
    hoy = hoy,
    orden = orden.toULong(),
    dispositivo = dispositivo,
    apps = apps,
    inventario = inventario,
    pendientes = pendientes,
    sinDescribir = sinDescribir.toUInt(),
)

private fun ObservacionActual.aFfi() = ObservacionFfi(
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
