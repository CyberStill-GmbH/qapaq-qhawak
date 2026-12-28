package pe.qapaq.qhawak.core.navegacion

object Rutas {
    const val INICIO = "inicio"
    const val HALLAZGOS = "hallazgos"
    const val ACCESOS = "accesos"
    const val AJUSTES = "ajustes"
    const val PROVISIONAL = "provisional/{titulo}"

    fun provisional(titulo: String) = "provisional/$titulo"

    val pestanas = listOf(INICIO, HALLAZGOS, ACCESOS, AJUSTES)
}
