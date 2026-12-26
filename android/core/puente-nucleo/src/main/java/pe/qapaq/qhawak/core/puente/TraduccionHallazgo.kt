package pe.qapaq.qhawak.core.puente

/**
 * Único lugar que traduce un hallazgo del puente.
 * El motor nuevo reemplazará esta traducción.
 */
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
)
