package pe.qapaq.qhawak.deteccion.recolector

/** Por qué terminó la recolección. */
public enum class Final { COMPLETA, CANCELADA, TIEMPO_AGOTADO }

/** Qué cubrió una recolección. */
public data class Resumen(
    val final: Final,
    /** Todas las apps instaladas, o `null` si no se listaron todas o Android pudo ocultar alguna. Es el inventario que espera el motor. */
    val inventario: Set<String>?,
    /** Apps que no se llegaron a leer. Se pueden pedir en otra llamada. Nunca cuentan como revisadas. */
    val pendientes: Set<String>,
    /** Apps instaladas cuyo nombre no se puede enviar al motor. La interfaz debe avisar si no es cero. */
    val sinDescribir: Int,
    /** Paquetes que Android no describe y sin accesos a la vista, como las bibliotecas. No están en el inventario. */
    val sinFicha: Int,
)

/**
 * Lee el teléfono y las apps una a una.
 *
 * Bloquea: hay que llamarlo fuera del hilo principal. No guarda nada ni usa la red.
 */
public class Recolector(
    private val apps: FuenteDeApps,
    private val dispositivo: FuenteDeDispositivo,
    /** Reloj que nunca retrocede, en milisegundos. */
    private val reloj: () -> Long,
) {
    /**
     * Entrega cada observación a [receptor] en cuanto la tiene.
     *
     * [solo] limita la lectura a esos paquetes: los pendientes de una llamada anterior o una app recién instalada.
     * [primero] son los pendientes de una revisión anterior: se leen antes que nada, y después las que tienen un acceso
     * delicado en marcha. Así cortar siempre la revisión no esconde siempre a las mismas.
     *
     * [limiteMs] corta la recolección entre una app y la siguiente. Cuenta desde que se tiene la lista de apps, para que
     * un teléfono lento siempre avance.
     */
    @Throws(InventarioIlegible::class)
    public fun recolectar(
        receptor: Receptor,
        cancelacion: Cancelacion,
        limiteMs: Long,
        solo: Set<String>? = null,
        primero: Set<String> = emptySet(),
    ): Resumen {
        // Antes que las apps: si Android no entrega la lista, al menos queda el estado del teléfono.
        if (solo == null && !cancelacion.cancelada()) receptor.dispositivo(dispositivo.observar())
        val vista = apps.abrir(cancelacion, solo)
        val inicio = reloj()
        val elegidas = vista.paquetes.sortedWith(
            compareBy({ it !in primero }, { it !in vista.delicadas }, { it }),
        )
        val pendientes = elegidas.toMutableSet()
        val desinstaladas = mutableSetOf<String>()
        fun resumen(final: Final) =
            Resumen(
                final, (vista.paquetes - desinstaladas).takeIf { vista.completa }, pendientes.toSet(),
                vista.sinDescribir, vista.sinFicha,
            )

        if (cancelacion.cancelada()) return resumen(Final.CANCELADA)
        elegidas.forEachIndexed { indice, paquete ->
            if (cancelacion.cancelada()) return resumen(Final.CANCELADA)
            if (reloj() - inicio >= limiteMs) return resumen(Final.TIEMPO_AGOTADO)
            val observacion = vista.observar(paquete)
            pendientes -= paquete
            if (observacion == null) desinstaladas += paquete else receptor.app(observacion, indice + 1, elegidas.size)
        }
        return resumen(Final.COMPLETA)
    }
}
