package pe.qapaq.qhawak.deteccion.recolector.contrato

/** Escribe JSON en ASCII. Las cadenas pueden venir de una app hostil. */
internal class EscritorJson {
    private val salida = StringBuilder()
    private var separar = false

    fun objeto(contenido: EscritorJson.() -> Unit) = bloque('{', '}', contenido)

    fun lista(contenido: EscritorJson.() -> Unit) = bloque('[', ']', contenido)

    fun campo(nombre: String, contenido: EscritorJson.() -> Unit) {
        texto(nombre)
        salida.append(':')
        separar = false
        contenido()
    }

    fun campo(nombre: String, valor: String) = campo(nombre) { texto(valor) }

    fun campo(nombre: String, valor: Long) = campo(nombre) { numero(valor) }

    fun campo(nombre: String, valor: Boolean) = campo(nombre) { crudo(valor.toString()) }

    fun numero(valor: Long) = crudo(valor.toString())

    fun texto(valor: String) = crudo(
        buildString(valor.length + 2) {
            append('"')
            for (c in valor) {
                when {
                    c == '"' || c == '\\' -> append('\\').append(c)
                    c in ' '..'~' -> append(c)
                    else -> append("\\u").append(c.code.toString(16).padStart(4, '0'))
                }
            }
            append('"')
        },
    )

    override fun toString(): String = salida.toString()

    private fun crudo(texto: String) {
        if (separar) salida.append(',')
        salida.append(texto)
        separar = true
    }

    private fun bloque(abre: Char, cierra: Char, contenido: EscritorJson.() -> Unit) {
        if (separar) salida.append(',')
        salida.append(abre)
        separar = false
        contenido()
        salida.append(cierra)
        separar = true
    }
}
