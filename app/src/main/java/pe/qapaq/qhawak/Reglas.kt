package pe.qapaq.qhawak

import android.provider.Settings

/*
 * Reglas de interpretación del informe. Este archivo solo depende de constantes del SDK, que el compilador
 * incorpora como literales. Así las reglas se prueban en la JVM sin dispositivo (app/src/test).
 */

enum class Estado { CORRECTO, REVISAR, DESCONOCIDO, INFORMATIVO }

data class Destino(val accion: String, val paquete: String? = null)
data class Hallazgo(
    val titulo: String,
    val detalle: String,
    val estado: Estado,
    val destino: Destino? = null,
    val alertaApp: AlertaApp? = null
)
data class Seccion(val titulo: String, val elementos: List<Hallazgo>)

/** Marcas que devuelve el clasificador nativo. Deben coincidir con las constantes de native/src/lib.rs. */
internal object Marca {
    const val NINGUNA = 0
    const val CONTROL_REMOTO = 1
    const val ACCESIBILIDAD = 2
    /** Unión de las marcas definidas. Cualquier otro bit indica un desacuerdo con el motor. */
    const val CONOCIDAS = CONTROL_REMOTO or ACCESIBILIDAD
}

internal const val INSTALADOR_PLAY = "com.android.vending"

/** Primer nivel de API en el que Android puede devolver cero para ADB_ENABLED aunque esté activo. */
internal const val API_ADB_ENMASCARADO = 37

internal val DESARROLLO = Destino(Settings.ACTION_APPLICATION_DEVELOPMENT_SETTINGS)
internal val ACCESIBILIDAD = Destino(Settings.ACTION_ACCESSIBILITY_SETTINGS)
internal val SEGURIDAD = Destino(Settings.ACTION_SECURITY_SETTINGS)
internal val APLICACIONES = Destino(Settings.ACTION_MANAGE_APPLICATIONS_SETTINGS)
internal val INSTALACION_DESCONOCIDA = Destino(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES)
internal val NOTIFICACIONES = Destino(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS)
internal val VPN = Destino(Settings.ACTION_VPN_SETTINGS)

internal fun detallesDe(paquete: String) = Destino(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, paquete)

/** NFN-04: el botón de cada hallazgo nombra la pantalla que abre. */
internal fun nombreDestino(destino: Destino): String = when (destino.accion) {
    Settings.ACTION_APPLICATION_DEVELOPMENT_SETTINGS -> "Abrir Opciones de desarrollador"
    Settings.ACTION_ACCESSIBILITY_SETTINGS -> "Abrir Accesibilidad"
    Settings.ACTION_SECURITY_SETTINGS -> "Abrir Seguridad"
    Settings.ACTION_MANAGE_APPLICATIONS_SETTINGS -> "Abrir Aplicaciones"
    Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES -> "Revisar permiso de instalación"
    Settings.ACTION_APPLICATION_DETAILS_SETTINGS -> "Abrir información de la app"
    Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS -> "Abrir Acceso a notificaciones"
    Settings.ACTION_VPN_SETTINGS -> "Abrir VPN"
    else -> "Abrir Ajustes"
}

/** FN-01: un cero solo es fiable cuando la versión de Android lo informa sin enmascarar. */
internal fun ceroUsbFiable(sdk: Int) = sdk < API_ADB_ENMASCARADO

/** FN-01 y FN-02: interpreta el valor textual de un interruptor de depuración. */
internal fun interruptor(titulo: String, valor: String?, ceroVisible: Boolean): Hallazgo = when {
    valor == "1" -> Hallazgo(titulo, "Activada. Puedes desactivarla en Opciones de desarrollador.",
        Estado.REVISAR, DESARROLLO)
    valor == "0" && ceroVisible -> Hallazgo(titulo, "Desactivada según el ajuste del sistema.", Estado.CORRECTO)
    else -> Hallazgo(titulo,
        "Android limita la lectura de este ajuste. Comprueba el interruptor en Opciones de desarrollador.",
        Estado.DESCONOCIDO, DESARROLLO)
}

/** FN-09: las Opciones de desarrollador habilitan la depuración. Comparte la regla de cero de ADB. */
internal fun opcionesDesarrollador(valor: String?, ceroVisible: Boolean): Hallazgo {
    val titulo = "Opciones de desarrollador"
    return when {
        valor == "1" -> Hallazgo(titulo,
            "Activadas. Si no las usas, desactívalas con el interruptor superior de Opciones de desarrollador.",
            Estado.REVISAR, DESARROLLO)
        valor == "0" && ceroVisible -> Hallazgo(titulo, "Desactivadas según el ajuste del sistema.", Estado.CORRECTO)
        else -> Hallazgo(titulo,
            "Android limita la lectura de este ajuste. Comprueba en Ajustes si aparecen las Opciones de desarrollador.",
            Estado.DESCONOCIDO, DESARROLLO)
    }
}

/** FN-10: sin bloqueo de pantalla, quien tenga el teléfono en la mano puede instalar o autorizar apps. */
internal fun bloqueoPantalla(seguro: Boolean?): Hallazgo = when (seguro) {
    true -> Hallazgo("Bloqueo de pantalla",
        "Android informa de que el teléfono está protegido con PIN, patrón o contraseña.", Estado.CORRECTO)
    false -> Hallazgo("Bloqueo de pantalla",
        "El teléfono se desbloquea sin PIN, patrón ni contraseña. Configura uno en Seguridad.",
        Estado.REVISAR, SEGURIDAD)
    null -> indeterminado(SEGURIDAD).single().copy(titulo = "Bloqueo de pantalla")
}

/**
 * FN-11: interpreta `Settings.Secure.ENABLED_NOTIFICATION_LISTENERS`, una lista de componentes separados por
 * `:`. Acepta la forma abreviada `paquete/.Clase`. Un valor ausente equivale a una lista vacía.
 */
internal fun componentesHabilitados(valor: String?): List<Pair<String, String>> =
    valor.orEmpty().split(':').mapNotNull { entrada ->
        val partes = entrada.trim().split('/')
        if (partes.size != 2 || partes[0].isBlank() || partes[1].isBlank()) return@mapNotNull null
        val (paquete, clase) = partes
        paquete to if (clase.startsWith('.')) paquete + clase else clase
    }.distinct()

/** FN-11: una app con acceso a notificaciones lee su contenido, incluidos códigos de verificación. */
internal fun oyenteNotificaciones(nombre: String, paquete: String, clase: String, delSistema: Boolean,
                                  marca: Int?): Hallazgo {
    val (estado, texto) = when {
        marca != null && esControlRemoto(marca) ->
            Estado.REVISAR to "Herramienta de control remoto del catálogo con acceso a tus notificaciones."
        delSistema -> Estado.INFORMATIVO to "Componente preinstalado. Confirma que reconoces este acceso."
        else -> Estado.REVISAR to "Puede leer tus notificaciones, incluidos los códigos de verificación. " +
            "Revisa si lo autorizaste."
    }
    return Hallazgo(nombre, "$paquete/$clase\n$texto", estado, NOTIFICACIONES,
        if (estado == Estado.REVISAR) AlertaApp(paquete, MotivoAlerta.NOTIFICACIONES) else null)
}

/** FN-12: una VPN activa puede observar el tráfico del teléfono. */
internal fun vpn(activa: Boolean?): Hallazgo = when (activa) {
    false -> Hallazgo("VPN", "La red activa no pasa por una VPN.", Estado.CORRECTO)
    true -> Hallazgo("VPN",
        "La red activa pasa por una VPN. Comprueba en Ajustes qué app la proporciona y si la reconoces.",
        Estado.REVISAR, VPN)
    null -> indeterminado(VPN).single().copy(titulo = "VPN")
}

/** FN-02: antes de Android 11 no existe la vinculación inalámbrica. */
internal fun wifiNoDisponible() = Hallazgo("Depuración inalámbrica",
    "El ajuste de vinculación por Wi-Fi requiere Android 11 o posterior.", Estado.INFORMATIVO)

/** FN-03: un servicio activo es informativo si su paquete figura en el catálogo de accesibilidad. */
internal fun servicioAccesibilidad(nombre: String, paquete: String, componente: String, marca: Int?): Hallazgo {
    val (estado, texto) = when {
        marca == null -> Estado.DESCONOCIDO to "Servicio activo. El catálogo local está indisponible."
        marca and Marca.ACCESIBILIDAD != 0 ->
            Estado.INFORMATIVO to "Identificador incluido en el catálogo. Confirma que reconoces este servicio."
        else -> Estado.REVISAR to "Servicio activo fuera del catálogo. Puede leer o interactuar con la pantalla."
    }
    return Hallazgo(nombre, "$paquete/$componente\n$texto", estado, ACCESIBILIDAD,
        if (estado == Estado.REVISAR) AlertaApp(paquete, MotivoAlerta.ACCESIBILIDAD) else null)
}

/** FN-04: cada administrador activo se revisa en Seguridad. */
internal fun administrador(nombre: String, componente: String, paquete: String = componente.substringBefore('/')) =
    Hallazgo(nombre, "$componente\nTiene capacidades de administración del dispositivo.",
        Estado.REVISAR, SEGURIDAD, AlertaApp(paquete, MotivoAlerta.ADMINISTRACION))

/** FN-05: la instalación de un paquete del catálogo de control remoto requiere revisión. */
internal fun esControlRemoto(marca: Int) = marca and Marca.CONTROL_REMOTO != 0

internal fun controlRemoto(nombre: String, paquete: String) = Hallazgo(nombre,
    "$paquete\nSu identificador coincide con una herramienta de control remoto del catálogo. No indica que esté en uso.",
    Estado.REVISAR, detallesDe(paquete), AlertaApp(paquete, MotivoAlerta.CONTROL_REMOTO))

/** FN-06: devuelve null si el instalador registrado es Google Play. */
internal fun origen(nombre: String, paquete: String, instalador: String?): Hallazgo? {
    if (instalador == INSTALADOR_PLAY) return null
    val (estado, detalle) = if (instalador.isNullOrBlank()) {
        Estado.DESCONOCIDO to "Android no indica el instalador. El origen queda sin verificar."
    } else {
        Estado.REVISAR to "Android identifica a $instalador como instalador registrado, fuera de Google Play."
    }
    return Hallazgo(nombre, "$paquete\n$detalle", estado, detallesDe(paquete),
        if (estado == Estado.REVISAR) AlertaApp(paquete, MotivoAlerta.ORIGEN) else null)
}

internal fun origenSinHallazgos(consultadas: Int) = sinHallazgos(
    "Aplicaciones de usuario visibles: $consultadas. Todas las consultadas indican Google Play como instalador.")

/** NFN-05: una lectura fallida deja la sección sin verificar y con un acceso a Ajustes. */
internal fun indeterminado(destino: Destino) = listOf(Hallazgo("Lectura incompleta",
    "No se pudo completar la comprobación. Puedes revisarla en Ajustes.", Estado.DESCONOCIDO, destino))

internal fun sinHallazgos(detalle: String) = listOf(Hallazgo("Sin hallazgos", detalle, Estado.CORRECTO))

/** Recuento mostrado en la cabecera del informe. */
data class Resumen(val pendientes: Int, val sinVerificar: Int)

internal fun resumir(secciones: List<Seccion>): Resumen {
    val estados = secciones.flatMap { it.elementos }.map { it.estado }
    return Resumen(estados.count { it == Estado.REVISAR }, estados.count { it == Estado.DESCONOCIDO })
}

/** Controles bidireccionales de Unicode (propiedad Bidi_Control): ALM, LRM, RLM, LRE–RLO y LRI–PDI. */
private val CONTROLES_BIDI = setOf(0x061C, 0x200E, 0x200F) + (0x202A..0x202E) + (0x2066..0x2069)

private const val LARGO_ETIQUETA = 100

/**
 * NFN-04 y NFN-07: la etiqueta la define otra aplicación. Se conserva la primera línea, se quitan los
 * controles de dirección que podrían reordenar el texto y se usa el paquete si queda vacía.
 */
internal fun etiquetaVisible(etiqueta: String, paquete: String): String =
    etiqueta.lineSequence().first().filterNot { it.code in CONTROLES_BIDI }
        .trim().take(LARGO_ETIQUETA).let { if (it.lastOrNull()?.isHighSurrogate() == true) it.dropLast(1) else it }
        .ifBlank { paquete }
