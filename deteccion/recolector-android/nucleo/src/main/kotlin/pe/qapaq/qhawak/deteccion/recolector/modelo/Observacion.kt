package pe.qapaq.qhawak.deteccion.recolector.modelo

import java.security.MessageDigest

/** Certificados que firman hoy una app, en hexadecimal minúsculo. */
public data class Certificados(
    val sha256: List<String>,
    /** Solo para comparar con la fuente pública. */
    val sha1: List<String>,
) {
    public companion object {
        /** El contrato admite 16. Recortar la lista ocultaría una firma, así que con más no hay dato. */
        private const val MAXIMO = 16

        /** `null` si no hay ninguno o hay demasiados. */
        public fun de(codificados: List<ByteArray>): Certificados? {
            val distintos = codificados.distinctBy { huella("SHA-256", it) }
            if (distintos.isEmpty() || distintos.size > MAXIMO) return null
            return Certificados(distintos.map { huella("SHA-256", it) }, distintos.map { huella("SHA-1", it) })
        }

        private fun huella(algoritmo: String, datos: ByteArray): String =
            MessageDigest.getInstance(algoritmo).digest(datos).joinToString("") { "%02x".format(it) }
    }
}

/** Quién instaló la app. */
public data class Origen(
    /** Instalador registrado. ADB puede falsearlo. */
    val instalador: Lectura<String>,
    /** App que pidió la instalación. La fija el sistema desde API 30. */
    val iniciador: Lectura<String>,
    val certificadosIniciador: Lectura<Certificados>,
    val iniciadorDelSistema: Valor,
) {
    public companion object {
        public fun noComprobable(motivo: Motivo): Origen {
            val lectura = Lectura.NoComprobable(motivo)
            return Origen(lectura, lectura, lectura, lectura)
        }
    }
}

/** Cuándo llegó la app, según el reloj del teléfono, y si está activada en Ajustes. */
public data class Instalacion(
    /** Segundos desde 1970. */
    val instalada: Lectura<Long>,
    val actualizada: Lectura<Long>,
    val habilitada: Lectura<Boolean>,
) {
    public companion object {
        /** Año 3000. El contrato no admite más. */
        private const val MAXIMO = 32_503_680_000L

        public fun noComprobable(motivo: Motivo): Instalacion =
            Lectura.NoComprobable(motivo).let { Instalacion(it, it, it) }

        /** Android da milisegundos. Una fecha imposible sale de un reloj mal puesto: no es un dato. */
        public fun segundos(milisegundos: Long): Lectura<Long> = Math.floorDiv(milisegundos, 1000L).let {
            if (it in 0 until MAXIMO) Lectura.Presente(it) else Lectura.NoComprobable(Motivo.ERROR_LECTURA)
        }
    }
}

/** Nombre e icono de su actividad en el lanzador, que pueden no ser los de la app. Son de un desconocido. */
public data class Visible(
    /** Recortado con [recortarEtiqueta]. Ausente si no está en el lanzador. */
    val nombre: Lectura<String>,
    /** 32 × 32 puntos en grises, por filas, con dos cifras hexadecimales cada uno. Ausente si no tiene uno propio. */
    val icono: Lectura<String>,
) {
    public companion object {
        public const val LADO: Int = 32

        /** Convierte colores ARGB, ya sin transparencia, en grises. */
        public fun grises(colores: IntArray): String = buildString(colores.size * 2) {
            for (color in colores) {
                val gris = ((color shr 16 and 0xff) * 299 + (color shr 8 and 0xff) * 587 + (color and 0xff) * 114) / 1000
                append(CIFRAS[gris shr 4]).append(CIFRAS[gris and 0xf])
            }
        }

        private const val CIFRAS = "0123456789abcdef"
    }
}

/** Lo que se vio de una app instalada. */
public data class ObservacionApp(
    val paquete: String,
    val versionCodigo: Lectura<Long>,
    /** Nombre visible, ya recortado con [recortarEtiqueta]. Es texto de un desconocido. */
    val etiqueta: Lectura<String>,
    val certificados: Lectura<Certificados>,
    /** Los que tuvo antes y autorizaron el cambio de clave. Ausente si no consta ninguno. */
    val certificadosAnteriores: Lectura<Certificados>,
    val origen: Origen,
    val capacidades: Map<Capacidad, EstadoCapacidad>,
    val rasgos: Map<Rasgo, Valor>,
    val detalle: DetalleAccesos,
    val instalacion: Instalacion,
    /** Solo si se pidió. */
    val visible: Visible? = null,
) {
    /**
     * Para una app que se actualizó mientras se leía: sus datos son de dos momentos. Lo que se vio, se vio. Todo lo
     * demás queda en duda, también lo que pareció ausente.
     */
    public fun deDosMomentos(): ObservacionApp {
        val vacia = noComprobable(paquete, Motivo.ERROR_LECTURA)
        fun Valor.oDuda(): Valor = if (this is Lectura.Ausente) Lectura.NoComprobable(Motivo.ERROR_LECTURA) else this
        return vacia.copy(
            etiqueta = etiqueta,
            capacidades = capacidades.mapValues { (_, c) ->
                EstadoCapacidad(c.declarado.oDuda(), c.concedido.oDuda(), c.activo.oDuda())
            },
            // Estos dos tranquilizan: solo valen si son seguros.
            rasgos = rasgos.mapValues { (rasgo, v) ->
                if (rasgo in TRANQUILIZAN) Lectura.NoComprobable(Motivo.ERROR_LECTURA) else v.oDuda()
            },
        )
    }

    public companion object {
        private val TRANQUILIZAN = setOf(Rasgo.APP_DEL_SISTEMA, Rasgo.INICIADOR_DEL_SISTEMA, Rasgo.GESTIONADA_POR_MDM)

        /** Una app que está instalada y no se pudo leer. */
        public fun noComprobable(paquete: String, motivo: Motivo): ObservacionApp {
            val lectura = Lectura.NoComprobable(motivo)
            return ObservacionApp(
                paquete, lectura, lectura, lectura, lectura, Origen.noComprobable(motivo),
                Capacidad.entries.associateWith { EstadoCapacidad(lectura, lectura, lectura) },
                Rasgo.entries.associateWith { lectura },
                DetalleAccesos.noComprobable(motivo),
                Instalacion.noComprobable(motivo),
            )
        }
    }
}

/** Lo que se vio del teléfono. No incluye modelo, número de serie ni otro identificador. */
public data class ObservacionDispositivo(
    val nivelApi: Int,
    val parcheSeguridad: Lectura<String>,
    val senales: Map<SenalDispositivo, Valor>,
)

private val PAQUETE = Regex("[0-9_.]*[A-Za-z][A-Za-z0-9_.]*")

/**
 * Admite todo nombre que Android pueda instalar, aunque sea raro, como `a..b`. Con otro, el motor rechazaría la
 * observación entera.
 */
public fun esPaquete(texto: String): Boolean = texto.length <= 255 && PAQUETE.matches(texto)

private const val ETIQUETA_MAXIMA = 200

/**
 * Recorta a 200 caracteres sin partir ninguno. Sustituye las mitades sueltas, que no se pueden escribir en UTF-8. Quita los
 * invisibles, salvo los que cambian el sentido de lectura: 200 delante del nombre lo dejarían fuera.
 */
public fun recortarEtiqueta(texto: String): String = buildString {
    var i = 0
    var caracteres = 0
    while (i < texto.length && caracteres < ETIQUETA_MAXIMA) {
        val codigo = texto.codePointAt(i)
        i += Character.charCount(codigo)
        // Los que unen un emoji o dos letras se quedan, uno cada vez.
        val une = codigo in UNEN && isNotEmpty() && last().code !in UNEN
        if (invisible(codigo) && !une) continue
        appendCodePoint(if (codigo in 0xD800..0xDFFF) 0xFFFD else codigo)
        caracteres++
    }
}

private val UNEN = 0x200C..0x200D

private fun invisible(codigo: Int): Boolean = codigo == 0xAD || codigo == 0x34F || codigo == 0x3164 || codigo == 0xFEFF ||
    codigo == 0xFFA0 || codigo in 0x115F..0x1160 || codigo in 0x200B..0x200F || codigo in 0x2060..0x2064 || codigo in 0xE0000..0xE0FFF
