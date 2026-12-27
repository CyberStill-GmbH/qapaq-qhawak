package pe.qapaq.qhawak.core.navegacion

object Rutas {
    const val SPLASH = "splash"
    const val BIENVENIDA = "bienvenida"
    const val GESTIONADA = "bienvenida-gestionada"
    const val INICIO = "inicio"
    const val HALLAZGOS = "hallazgos"
    const val ACCESOS = "accesos"
    const val AJUSTES = "ajustes"
    const val PROVISIONAL = "provisional/{titulo}"
    const val DETALLE = "detalle/{id}"
    const val GUIA = "guia/{id}"
    const val ALERTA = "alerta"
    const val RECOMENDACIONES = "recomendaciones"
    const val AVISOS = "avisos"
    const val CATEGORIA = "categoria/{id}"
    const val AJUSTES_AVISOS = "ajustes/avisos"
    const val RECONOCIDAS = "ajustes/reconocidas"
    const val PRIVACIDAD = "ajustes/privacidad"
    const val ACERCA = "ajustes/acerca"

    fun provisional(titulo: String) = "provisional/$titulo"
    fun detalle(id: String) = "detalle/${java.net.URLEncoder.encode(id, Charsets.UTF_8.name())}"
    fun guia(id: String) = "guia/${java.net.URLEncoder.encode(id, Charsets.UTF_8.name())}"
    fun categoria(id: String) = "categoria/${java.net.URLEncoder.encode(id, Charsets.UTF_8.name())}"
    fun idDesdeRuta(valor: String) = java.net.URLDecoder.decode(valor, Charsets.UTF_8.name())

    val pestanas = listOf(INICIO, HALLAZGOS, ACCESOS, AJUSTES)
}
