package pe.qapaq.qhawak.funcionalidades.ajustes

data class AjustesEstado(
    val vigilanciaActiva: Boolean = false,
    val trabajoProgramado: Boolean = false,
    val limitadaPorBateria: Boolean = false,
    val avisosSinPermiso: Boolean = false,
    val pedirConfirmacion: Boolean = false,
)
