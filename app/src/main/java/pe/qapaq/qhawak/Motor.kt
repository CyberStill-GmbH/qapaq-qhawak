package pe.qapaq.qhawak

/** Puente JNI con el clasificador Rust (native/src/lib.rs). Una llamada por lote no vacío (NFN-03). */
internal object Motor {
    init {
        System.loadLibrary("qhawak")
    }

    private external fun procesar(entrada: ByteArray): ByteArray

    fun clasificar(paquetes: List<String>): IntArray {
        if (paquetes.isEmpty()) return IntArray(0)
        return decodificarMarcas(paquetes.size, procesar(codificarLote(paquetes)))
    }

    /** Asocia cada paquete único con su marca. */
    fun clasificarPorPaquete(paquetes: List<String>): Map<String, Int> {
        val unicos = paquetes.distinct()
        return asociarMarcas(unicos, clasificar(unicos))
    }
}

/*
 * Formato del lote, separado del objeto Motor para probarlo en la JVM sin cargar la biblioteca nativa.
 * Un identificador de paquete Android solo admite letras ASCII, dígitos, '_' y '.', de modo que el byte
 * cero nunca aparece dentro de un identificador válido.
 */

internal fun codificarLote(paquetes: List<String>): ByteArray {
    require(paquetes.none { '\u0000' in it }) { "Un identificador contiene el separador del lote" }
    return paquetes.joinToString("\u0000").toByteArray(Charsets.UTF_8)
}

internal fun decodificarMarcas(esperadas: Int, marcas: ByteArray): IntArray {
    check(marcas.size == esperadas) { "El motor devolvió ${marcas.size} marcas para $esperadas paquetes" }
    return IntArray(marcas.size) { i ->
        (marcas[i].toInt() and 0xFF).also { marca ->
            check(marca and Marca.CONOCIDAS.inv() == 0) { "Marca fuera del contrato: $marca" }
        }
    }
}

internal fun asociarMarcas(paquetes: List<String>, marcas: IntArray): Map<String, Int> {
    check(paquetes.size == marcas.size) { "Cardinalidad distinta entre paquetes y marcas" }
    return paquetes.indices.associate { paquetes[it] to marcas[it] }
}
