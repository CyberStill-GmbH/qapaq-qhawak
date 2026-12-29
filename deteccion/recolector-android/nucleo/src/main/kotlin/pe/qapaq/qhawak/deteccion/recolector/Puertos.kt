package pe.qapaq.qhawak.deteccion.recolector

import java.io.IOException
import pe.qapaq.qhawak.deteccion.recolector.modelo.AccionSistema
import pe.qapaq.qhawak.deteccion.recolector.modelo.Apertura
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionApp
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionDispositivo

/** De dónde salen las apps. */
public fun interface FuenteDeApps {
    /**
     * Toma una vista del momento. Lanza [InventarioIlegible] si Android no entrega la lista.
     *
     * Con [solo], la vista tiene esos paquetes y nunca es completa. Si se cancela a mitad, tampoco lo es.
     */
    public fun abrir(cancelacion: Cancelacion, solo: Set<String>?): VistaDeApps
}

/** Las apps instaladas en un momento dado. */
public interface VistaDeApps {
    public val paquetes: Set<String>

    /** Apps instaladas cuyo nombre no se puede enviar al motor. Hay que avisar: puede ser deliberado. */
    public val sinDescribir: Int

    /**
     * Paquetes instalados que Android no describe y sin accesos a la vista. Suelen ser bibliotecas compartidas, y casi
     * siempre hay alguna. También las apps que oculta la administración.
     */
    public val sinFicha: Int

    /** Las que tienen en marcha un acceso delicado, como la accesibilidad. Se leen antes. */
    public val delicadas: Set<String>

    /** `false` si Android pudo ocultar alguna app. Con una lista parcial no se borra nada de la línea base. */
    public val completa: Boolean

    /** Lee una app. `null` si se desinstaló mientras tanto. No lanza excepciones por fallos de lectura. */
    public fun observar(paquete: String): ObservacionApp?
}

/** Android no entregó la lista de apps. */
public class InventarioIlegible : Exception("no se pudo leer la lista de apps")

/** Lee el estado del teléfono. No lanza excepciones por fallos de lectura. */
public fun interface FuenteDeDispositivo {
    public fun observar(): ObservacionDispositivo
}

/** Recibe los resultados a medida que se obtienen, en el hilo de la recolección. */
public interface Receptor {
    public fun dispositivo(observacion: ObservacionDispositivo)

    /** [avance] es cuántas apps se han leído de las [total]. */
    public fun app(observacion: ObservacionApp, avance: Int, total: Int)
}

/** Se consulta entre una app y la siguiente. Una llamada a Android que ya empezó no se puede interrumpir. */
public fun interface Cancelacion {
    public fun cancelada(): Boolean
}

/**
 * Guarda los bytes de la línea base. Su formato es del núcleo en Rust, que es quien decide si están dañados.
 */
public interface AlmacenLineaBase {
    /** `null` si nunca se guardó o se borró. Un fallo pasajero lanza [IOException] y no autoriza a reemplazarla. */
    @Throws(IOException::class)
    public fun leer(): ByteArray?

    /** Reemplaza todo el contenido, o no cambia nada. */
    @Throws(IOException::class)
    public fun guardar(contenido: ByteArray)

    @Throws(IOException::class)
    public fun borrar()
}

/** Abre pantallas de Android. Nunca desinstala, quita un acceso ni pulsa nada: eso lo hace la persona. */
public fun interface AbridorDeAjustes {
    /** Hay que llamarla justo después de que la persona confirme el paso. [paquete] es la app del paso. */
    public fun abrir(accion: AccionSistema, paquete: String): Apertura
}
