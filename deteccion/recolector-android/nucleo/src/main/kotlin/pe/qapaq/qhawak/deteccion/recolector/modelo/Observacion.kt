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
) {
    public companion object {
        /** Una app que está instalada y no se pudo leer. */
        public fun noComprobable(paquete: String, motivo: Motivo): ObservacionApp {
            val lectura = Lectura.NoComprobable(motivo)
            return ObservacionApp(
                paquete, lectura, lectura, lectura, lectura, Origen.noComprobable(motivo),
                Capacidad.entries.associateWith { EstadoCapacidad(lectura, lectura, lectura) },
                Rasgo.entries.associateWith { lectura },
                DetalleAccesos.noComprobable(motivo),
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

/** Recorta a 200 caracteres sin partir ninguno. Sustituye las mitades sueltas, que no se pueden escribir en UTF-8. */
public fun recortarEtiqueta(texto: String): String = buildString {
    var i = 0
    var caracteres = 0
    while (i < texto.length && caracteres < ETIQUETA_MAXIMA) {
        val codigo = texto.codePointAt(i)
        appendCodePoint(if (codigo in 0xD800..0xDFFF) 0xFFFD else codigo)
        i += Character.charCount(codigo)
        caracteres++
    }
}
