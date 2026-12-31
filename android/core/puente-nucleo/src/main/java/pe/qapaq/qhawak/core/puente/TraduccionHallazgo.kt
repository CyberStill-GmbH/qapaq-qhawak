package pe.qapaq.qhawak.core.puente

/** Único lugar que traduce un hallazgo del puente. */
fun uniffi.qhawak.HallazgoFfi.aHallazgoPuente() = HallazgoPuente(
    id = id,
    tipo = tipo,
    estado = estado,
    gravedad = gravedad,
    titulo = titulo,
    detalle = detalle,
    paquete = paquete,
    nombreApp = nombreApp,
    abreAlertaEspia = abreAlertaEspia,
    consejo = consejo?.run { ConsejoPuente(porQueImporta, queHacer, pasos, reconocible, abreFicha) },
)

fun HallazgoPuente.aHallazgoFfi() = uniffi.qhawak.HallazgoFfi(
    id = id,
    tipo = tipo,
    estado = estado,
    gravedad = gravedad,
    titulo = titulo,
    detalle = detalle,
    paquete = paquete,
    nombreApp = nombreApp,
    abreAlertaEspia = abreAlertaEspia,
    consejo = consejo?.run { uniffi.qhawak.ConsejoFfi(porQueImporta, queHacer, pasos, reconocible, abreFicha) },
)
