package pe.qapaq.qhawak.deteccion.recolector.modelo

/** Por qué no se pudo comprobar un dato. Los códigos son los del contrato v1. */
public enum class Motivo(public val codigo: String) {
    /** Esta versión de Android no lo ofrece. */
    VERSION_ANDROID("version_android"),

    /** Android no deja que una app corriente lo lea. */
    RESTRINGIDO_POR_SISTEMA("restringido_por_sistema"),

    /** Falta un permiso en la app que recolecta. */
    PERMISO_FALTANTE("permiso_faltante"),

    /** La lectura falló. */
    ERROR_LECTURA("error_lectura"),
}

/** Resultado de leer un dato. Lo que no se pudo comprobar nunca equivale a que no exista. */
public sealed interface Lectura<out T> {
    /** Android respondió con un valor. */
    public data class Presente<T>(val valor: T) : Lectura<T>

    /** Android respondió que no hay valor. */
    public data object Ausente : Lectura<Nothing>

    /** No se sabe. */
    public data class NoComprobable(val motivo: Motivo) : Lectura<Nothing>
}

/** Una señal no lleva más dato que su estado. */
public typealias Valor = Lectura<Unit>

/** Convierte una respuesta de sí o no. */
public fun valor(presente: Boolean): Valor = if (presente) Lectura.Presente(Unit) else Lectura.Ausente

/** Transforma el valor y conserva los otros dos estados. */
public inline fun <T, R> Lectura<T>.transformar(accion: (T) -> R): Lectura<R> = when (this) {
    is Lectura.Presente -> Lectura.Presente(accion(valor))
    Lectura.Ausente -> Lectura.Ausente
    is Lectura.NoComprobable -> this
}
