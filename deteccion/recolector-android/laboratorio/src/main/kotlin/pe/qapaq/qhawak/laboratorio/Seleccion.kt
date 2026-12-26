package pe.qapaq.qhawak.laboratorio

import pe.qapaq.qhawak.deteccion.recolector.modelo.Capacidad
import pe.qapaq.qhawak.deteccion.recolector.modelo.Lectura
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionApp

/** Más apps que estas no son una medición, sino un inventario. */
internal const val MAXIMO_EXPORTADAS = 60

/** Los accesos que miran las reglas por medir. */
private val RELEVANTES = listOf(Capacidad.ACCESIBILIDAD, Capacidad.NOTIFICACIONES, Capacidad.ADMINISTRADOR)

/** Qué se exporta. */
internal data class Seleccion(
    val apps: List<ObservacionApp>,
    /** Apps de las que no se pudo leer ningún acceso relevante. No se exportan, pero se dice cuántas hay. */
    val sinLeer: Int,
)

/**
 * Elige las apps con accesibilidad, lectura de notificaciones o administración en uso, las [pedidas] y las que instalaron
 * a cualquiera de ellas. `null` si son más de [MAXIMO_EXPORTADAS]: recortar daría una medida engañosa.
 */
internal fun seleccionar(todas: List<ObservacionApp>, pedidas: Set<String>): Seleccion? {
    val elegidas = todas.filter { it.paquete in pedidas || it.esRelevante() }
    val instaladoras = elegidas.flatMapTo(mutableSetOf()) {
        listOfNotNull(it.origen.instalador.dato(), it.origen.iniciador.dato())
    }
    val nombres = elegidas.mapTo(mutableSetOf()) { it.paquete }
    val apps = todas.filter { it.paquete in nombres || it.paquete in instaladoras }
    if (apps.size > MAXIMO_EXPORTADAS) return null
    return Seleccion(apps, todas.count { it.paquete !in nombres && it.esIlegible() })
}

/** Lo usa, o lo declara y no se pudo saber si lo usa. */
private fun ObservacionApp.esRelevante(): Boolean = RELEVANTES.map(capacidades::getValue).any {
    it.activo is Lectura.Presente || it.activo is Lectura.NoComprobable && it.declarado is Lectura.Presente
}

private fun ObservacionApp.esIlegible(): Boolean =
    RELEVANTES.map(capacidades::getValue).any { it.activo is Lectura.NoComprobable && it.declarado is Lectura.NoComprobable }

private fun Lectura<String>.dato(): String? = (this as? Lectura.Presente)?.valor
