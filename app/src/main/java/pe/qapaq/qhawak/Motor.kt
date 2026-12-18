package pe.qapaq.qhawak

internal object Motor {
    init {
        System.loadLibrary("qhawak")
    }

    private external fun procesar(entrada: ByteArray): ByteArray

    fun clasificar(paquetes: List<String>): IntArray {
        if (paquetes.isEmpty()) return IntArray(0)
        val marcas = procesar(paquetes.joinToString("\u0000").toByteArray(Charsets.UTF_8))
        check(marcas.size == paquetes.size)
        return IntArray(marcas.size) { marcas[it].toInt() }
    }
}
