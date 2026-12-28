package pe.qapaq.qhawak.core.navegacion

object Rutas {
    const val INICIO = "inicio"
    const val HALLAZGOS = "hallazgos"
    const val ACCESOS = "accesos"
    const val AJUSTES = "ajustes"
    const val PROVISIONAL = "provisional/{titulo}"
    const val DETALLE = "detalle/{id}"
    const val GUIA = "guia/{id}"

    fun provisional(titulo: String) = "provisional/$titulo"
    fun detalle(id: String) = "detalle/${java.net.URLEncoder.encode(id, Charsets.UTF_8.name())}"
    fun guia(id: String) = "guia/${java.net.URLEncoder.encode(id, Charsets.UTF_8.name())}"
    fun idDesdeRuta(valor: String) = java.net.URLDecoder.decode(valor, Charsets.UTF_8.name())

    val pestanas = listOf(INICIO, HALLAZGOS, ACCESOS, AJUSTES)
}
