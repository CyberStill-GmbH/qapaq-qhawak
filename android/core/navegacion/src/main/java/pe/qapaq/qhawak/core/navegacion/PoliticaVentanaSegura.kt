package pe.qapaq.qhawak.core.navegacion

/**
 * P04, P11 y P13 no deben aparecer en capturas ni en la vista de apps recientes.
 * El resto de rutas deja la ventana normal.
 */
object PoliticaVentanaSegura {
    const val SESION = "sesion"
    const val ALERTA = "alerta"
    const val VINCULAR = "vincular"

    fun requiere(ruta: String?): Boolean {
        val base = ruta?.substringBefore("/")?.substringBefore("?") ?: return false
        return base == SESION || base == ALERTA || base == VINCULAR
    }
}
