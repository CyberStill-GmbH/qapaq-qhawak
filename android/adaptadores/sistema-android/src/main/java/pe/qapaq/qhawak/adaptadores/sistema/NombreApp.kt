package pe.qapaq.qhawak.adaptadores.sistema

/** Los nombres de apps no son confiables. El núcleo vuelve a validarlos. */
fun sanitizarNombreApp(etiqueta: String, paquete: String): String {
    val primera = etiqueta.lineSequence().firstOrNull().orEmpty()
    val limpia = primera
        .filter { caracter -> !caracter.isISOControl() && !esMarcaDireccion(caracter) }
        .take(MAX_ETIQUETA)
        .trim()
    return limpia.ifEmpty { paquete }
}

private const val MAX_ETIQUETA = 100

private fun esMarcaDireccion(caracter: Char): Boolean = caracter in MARCAS

private val MARCAS = setOf(
    '\u061C', '\u200E', '\u200F',
    '\u202A', '\u202B', '\u202C', '\u202D', '\u202E',
    '\u2066', '\u2067', '\u2068', '\u2069',
)
