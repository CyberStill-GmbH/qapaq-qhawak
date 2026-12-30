package pe.qapaq.qhawak.deteccion.recolector.modelo

/** Lo que puede hacer un servicio de accesibilidad. Los números son los de `AccessibilityServiceInfo`. */
public enum class CapacidadServicio(public val codigo: String, internal val marca: Int) {
    LEER_VENTANA("leer_ventana", 1),
    EXPLORACION_TACTIL("exploracion_tactil", 2),
    TECLAS("teclas", 8),
    AMPLIACION("ampliacion", 16),
    GESTOS("gestos", 32),
    HUELLA("huella", 64),
    CAPTURA("captura", 128),
    ;

    public companion object {
        public fun de(marcas: Int): Set<CapacidadServicio> =
            entries.filterTo(mutableSetOf()) { marcas and it.marca != 0 }
    }
}

/** `FLAG_INPUT_METHOD_EDITOR`, desde Android 13. No exige ninguna capacidad. */
private const val COMO_TECLADO = 1 shl 15

/**
 * Avisos que recibe un servicio de accesibilidad, agrupados, y si actúa como teclado. Los números son los de
 * `AccessibilityEvent`.
 */
public enum class EventoServicio(public val codigo: String, private val marcas: Int) {
    TEXTO("texto", 0x10 or 0x2000),
    ESCRITURA("escritura", 0),
    NOTIFICACION("notificacion", 0x40),
    VENTANA("ventana", 0x20 or 0x800 or 0x400000),
    OTROS("otros", (0x10 or 0x2000 or 0x40 or 0x20 or 0x800 or 0x400000).inv()),
    ;

    public companion object {
        /** [opciones] son las `flags` del servicio. */
        public fun de(marcas: Int, opciones: Int = 0): Set<EventoServicio> = entries.filterTo(mutableSetOf()) {
            marcas and it.marcas != 0 || it == ESCRITURA && opciones and COMO_TECLADO != 0
        }
    }
}

/** De qué apps recibe avisos un servicio. */
public sealed interface Objetivo {
    public data object Todas : Objetivo

    public data class Concretas(
        val total: Int,
        val instaladas: Lectura<Int>,
        /** No comprobable si no caben. */
        val paquetes: Lectura<Set<String>>,
    ) : Objetivo

    public companion object {
        /** El contrato admite 200. */
        private const val MAXIMO = 200

        /**
         * Separa la lista del manifiesto como Android: por comas, sin los espacios que las rodean. No usa su expresión
         * regular, que con miles de espacios seguidos tarda minutos.
         */
        public fun separar(texto: String): List<String> {
            val partes = texto.split(',')
            if (partes.size == 1) return partes
            return partes
                .mapIndexed { i, parte ->
                    val sinInicio = if (i == 0) parte else parte.trimStart(::esEspacio)
                    if (i == partes.lastIndex) sinInicio else sinInicio.trimEnd(::esEspacio)
                }
                .dropLastWhile(String::isEmpty)
        }

        private fun esEspacio(letra: Char) = letra == ' ' || letra in '\t'..'\r'

        /**
         * Android trata una lista vacía igual que ninguna: el servicio recibe avisos de todas. Un nombre imposible no
         * coincide con ninguna app, así que no cuenta.
         */
        public fun de(nombres: Collection<String?>?, instaladas: Lectura<Set<String>>): Objetivo {
            if (nombres.isNullOrEmpty()) return Todas
            val validos = nombres.filterNotNull().filterTo(mutableSetOf(), ::esPaquete)
            return Concretas(
                validos.size,
                instaladas.transformar { lista -> validos.count(lista::contains) },
                if (validos.size > MAXIMO) SIN_LISTA else Lectura.Presente(validos),
            )
        }
    }
}

/** La lista era demasiado larga. */
internal val SIN_LISTA = Lectura.NoComprobable(Motivo.ERROR_LECTURA)

public data class ConfiguracionServicio(
    val capacidades: Set<CapacidadServicio>,
    val eventos: Set<EventoServicio>,
    val objetivo: Lectura<Objetivo>,
    /** `isAccessibilityTool`. Lo dice la propia app. */
    val herramienta: Valor,
)

public data class ServicioAccesibilidad(
    val autorizado: Valor,
    /** Lo que declara la app. */
    val manifiesto: Lectura<ConfiguracionServicio>,
    /** Lo que usa ahora. Ausente si no está en marcha. */
    val enlazada: Lectura<ConfiguracionServicio>,
)

public data class DetalleAccesibilidad(
    val servicios: List<ServicioAccesibilidad>,
    /** Servicios sin autorizar que no cupieron. */
    val omitidos: Int = 0,
)

/** Lo que la app declara de sus tarjetas. Android no comprueba que sea cierto. */
public enum class CategoriaNfc(public val codigo: String) { PAGO("pago"), OTROS("otros") }

public data class DetalleNfc(
    /** Pide el permiso `NFC`, con el que se pueden leer tarjetas. */
    val permiso: Valor,
    /** Ausente si no emula tarjetas. No incluye las que la app registre en marcha: Android no las muestra. */
    val categorias: Lectura<Set<CategoriaNfc>>,
    val elegidaParaPagar: Valor,
)

/** Describe los accesos con más detalle. Ninguna regla lo usa. */
public data class DetalleAccesos(
    /** Ausente si no tiene servicios de accesibilidad. */
    val accesibilidad: Lectura<DetalleAccesibilidad>,
    val nfc: DetalleNfc,
) {
    public companion object {
        public fun noComprobable(motivo: Motivo): DetalleAccesos {
            val lectura = Lectura.NoComprobable(motivo)
            return DetalleAccesos(lectura, DetalleNfc(lectura, lectura, lectura))
        }
    }
}

/** Servicios que se leen de una app, además de los autorizados. El contrato admite los mismos. */
public const val SERVICIOS_MAXIMO: Int = 32

/**
 * Hace sitio según [cabe]. Una app puede declarar miles de servicios y apps vigiladas para que se rechace su
 * observación o se pierda el servicio que importa.
 *
 * Se quitan, en este orden, las listas de apps y los servicios sin autorizar. Si los autorizados tampoco caben, se
 * unen: lo que pueden hacer nunca se pierde.
 */
internal fun DetalleAccesibilidad.recortado(cabe: (DetalleAccesibilidad) -> Boolean): DetalleAccesibilidad {
    fun vale(detalle: DetalleAccesibilidad) = detalle.servicios.size <= SERVICIOS_MAXIMO && cabe(detalle)
    if (vale(this)) return this
    val sinListas = servicios.map { it.copy(manifiesto = it.manifiesto.sinLista(), enlazada = it.enlazada.sinLista()) }
    val (otros, importan) = sinListas.partition { it.autorizado is Lectura.Ausente }
    val fijos = if (vale(DetalleAccesibilidad(importan, omitidos + otros.size))) importan else unidos(importan)
    var quedan = minOf(otros.size, SERVICIOS_MAXIMO)
    while (true) {
        val detalle = DetalleAccesibilidad(fijos + otros.take(quedan), omitidos + otros.size - quedan)
        if (quedan == 0 || vale(detalle)) return detalle
        quedan--
    }
}

private fun Lectura<ConfiguracionServicio>.sinLista() = transformar { configuracion ->
    configuracion.copy(
        objetivo = configuracion.objetivo.transformar {
            if (it is Objetivo.Concretas) it.copy(paquetes = SIN_LISTA) else it
        },
    )
}

/** Un resumen por cada combinación de lo que se sabe, para no mezclar lo leído con lo que no se pudo leer. */
private fun unidos(servicios: List<ServicioAccesibilidad>): List<ServicioAccesibilidad> = servicios
    .groupBy { Triple(it.autorizado, it.manifiesto.transformar { }, it.enlazada.transformar { }) }
    .map { (clase, grupo) ->
        val declarado = unir(grupo.map { it.manifiesto })
        ServicioAccesibilidad(
            clase.first,
            // Unidos ya no se sabe si alguno cambió en marcha. Con un objetivo sin comprobar, nadie dirá que no.
            if (grupo.size == 1) declarado else declarado.transformar { it.copy(objetivo = SIN_LISTA) },
            unir(grupo.map { it.enlazada }),
        )
    }

private fun unir(lecturas: List<Lectura<ConfiguracionServicio>>): Lectura<ConfiguracionServicio> {
    val leidas = lecturas.mapNotNull { (it as? Lectura.Presente)?.valor }
    if (leidas.isEmpty()) return lecturas.first()
    val objetivos = leidas.map { it.objetivo }
    val herramientas = leidas.map { it.herramienta }
    return Lectura.Presente(
        ConfiguracionServicio(
            leidas.flatMapTo(mutableSetOf()) { it.capacidades },
            leidas.flatMapTo(mutableSetOf()) { it.eventos },
            objetivos.firstOrNull { it is Lectura.Presente && it.valor is Objetivo.Todas }
                ?: objetivos.distinct().singleOrNull()
                ?: SIN_LISTA,
            // Solo si lo dicen todas.
            herramientas.firstOrNull { it is Lectura.Ausente } ?: herramientas.firstOrNull { it is Lectura.NoComprobable }
                ?: valor(true),
        ),
    )
}
