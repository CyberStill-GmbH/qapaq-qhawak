package pe.qapaq.qhawak.deteccion.recolector.android

import pe.qapaq.qhawak.deteccion.recolector.modelo.Lectura
import pe.qapaq.qhawak.deteccion.recolector.modelo.Motivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.Valor
import pe.qapaq.qhawak.deteccion.recolector.modelo.valor

/**
 * Ejecuta una lectura. `null` significa que Android respondió que no hay valor.
 *
 * Android lanza aquí muchas excepciones distintas, y algunas dependen de datos de la app leída. Ninguna debe detener
 * la recolección ni pasar por una respuesta.
 */
internal inline fun <T : Any> leer(lectura: () -> T?): Lectura<T> = leerLectura {
    lectura()?.let { Lectura.Presente(it) } ?: Lectura.Ausente
}

/** Igual que [leer], para lecturas que ya distinguen sus estados. */
internal inline fun <T> leerLectura(lectura: () -> Lectura<T>): Lectura<T> = try {
    lectura()
} catch (_: SecurityException) {
    Lectura.NoComprobable(Motivo.RESTRINGIDO_POR_SISTEMA)
} catch (_: Exception) {
    Lectura.NoComprobable(Motivo.ERROR_LECTURA)
} catch (_: OutOfMemoryError) {
    // La etiqueta de otra app se carga en este proceso y puede ser enorme a propósito.
    Lectura.NoComprobable(Motivo.ERROR_LECTURA)
} catch (_: StackOverflowError) {
    Lectura.NoComprobable(Motivo.ERROR_LECTURA)
}

/** Encadena una lectura que depende de otra. */
internal inline fun <T, R> Lectura<T>.leerDe(lectura: (T) -> Lectura<R>): Lectura<R> = when (this) {
    is Lectura.Presente -> leerLectura { lectura(this.valor) }
    Lectura.Ausente -> Lectura.Ausente
    is Lectura.NoComprobable -> this
}

/** Para datos que toda app tiene: si no está, no se pudo comprobar. */
internal inline fun <T, R : Any> Lectura<T>.dato(lectura: (T) -> R?): Lectura<R> = when (this) {
    is Lectura.Presente -> leerLectura {
        lectura(this.valor)?.let { Lectura.Presente(it) } ?: Lectura.NoComprobable(Motivo.ERROR_LECTURA)
    }
    Lectura.Ausente -> Lectura.NoComprobable(Motivo.ERROR_LECTURA)
    is Lectura.NoComprobable -> this
}

/** Una lista ilegible deja la duda, salvo que esté en otra. */
internal fun estaEnAlguna(listas: List<Lectura<Set<String>>>, paquete: String): Valor = when {
    listas.any { it is Lectura.Presente && paquete in it.valor } -> valor(true)
    else -> listas.firstNotNullOfOrNull { it as? Lectura.NoComprobable } ?: valor(false)
}
