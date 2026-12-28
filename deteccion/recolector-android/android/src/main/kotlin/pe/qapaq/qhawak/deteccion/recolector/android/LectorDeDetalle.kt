package pe.qapaq.qhawak.deteccion.recolector.android

import android.Manifest.permission
import android.accessibilityservice.AccessibilityService
import android.accessibilityservice.AccessibilityServiceInfo
import android.annotation.SuppressLint
import android.content.ComponentName
import android.content.pm.PackageManager
import android.content.pm.ServiceInfo
import android.content.res.Resources
import android.content.res.TypedArray
import android.nfc.cardemulation.CardEmulation
import android.nfc.cardemulation.HostApduService
import android.nfc.cardemulation.OffHostApduService
import android.os.Build
import android.util.AttributeSet
import android.util.Xml
import java.util.regex.Pattern
import org.xmlpull.v1.XmlPullParser
import pe.qapaq.qhawak.deteccion.recolector.modelo.CapacidadServicio
import pe.qapaq.qhawak.deteccion.recolector.modelo.CategoriaNfc
import pe.qapaq.qhawak.deteccion.recolector.modelo.ConfiguracionServicio
import pe.qapaq.qhawak.deteccion.recolector.modelo.DetalleAccesibilidad
import pe.qapaq.qhawak.deteccion.recolector.modelo.DetalleAccesos
import pe.qapaq.qhawak.deteccion.recolector.modelo.DetalleNfc
import pe.qapaq.qhawak.deteccion.recolector.modelo.EventoServicio
import pe.qapaq.qhawak.deteccion.recolector.modelo.Lectura
import pe.qapaq.qhawak.deteccion.recolector.modelo.Motivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.Objetivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.ServicioAccesibilidad
import pe.qapaq.qhawak.deteccion.recolector.modelo.Valor
import pe.qapaq.qhawak.deteccion.recolector.modelo.transformar
import pe.qapaq.qhawak.deteccion.recolector.modelo.valor

/** Lee qué puede hacer cada servicio de accesibilidad y para qué usa una app NFC. */
internal class LectorDeDetalle(private val paquetes: PackageManager, private val estado: EstadoGlobal) {
    /** Sin [conRecursos] no abre ningún archivo de la otra app. */
    fun leer(
        paquete: String,
        servicios: Lectura<List<ServiceInfo>>,
        permisoNfc: Valor,
        instaladas: Lectura<Set<String>>,
        conRecursos: Boolean,
    ): DetalleAccesos {
        // Un fallo al leer uno no debe dejar sin leer los demás, y abrir los recursos de la app es lento.
        val recursos = lazy(LazyThreadSafetyMode.NONE) {
            if (conRecursos) leer { paquetes.getResourcesForApplication(paquete) }
            else Lectura.NoComprobable(Motivo.ERROR_LECTURA)
        }
        return DetalleAccesos(
            accesibilidad(paquete, servicios, instaladas) { recursos.value },
            DetalleNfc(permisoNfc, categorias(servicios) { recursos.value }, elegidaParaPagar(paquete, servicios)),
        )
    }

    // --- Accesibilidad ---

    private fun accesibilidad(
        paquete: String,
        servicios: Lectura<List<ServiceInfo>>,
        instaladas: Lectura<Set<String>>,
        recursos: () -> Lectura<Resources>,
    ): Lectura<DetalleAccesibilidad> {
        fun <T> Lectura<T>.suyos(nombres: (T) -> Collection<ComponentName>) =
            if (this is Lectura.Presente) nombres(this.valor).filter { it.packageName == paquete } else emptyList()
        val declarados = servicios.conPermiso(permission.BIND_ACCESSIBILITY_SERVICE).associateBy(::componente)
        val conocidos = declarados.keys + estado.serviciosAutorizados.suyos { it } +
            estado.serviciosEnMarcha.suyos { it.keys }
        val leidos = conocidos.map { nombre ->
            val enMarcha = estado.serviciosEnMarcha.transformar { it[nombre] }
            val vista = (enMarcha as? Lectura.Presente)?.valor
            val autorizado = if (vista != null) valor(true) else estado.serviciosAutorizados.contiene(nombre)
            ServicioAccesibilidad(
                autorizado,
                declarados[nombre]?.let { declarado(it, instaladas, recursos) } ?: SIN_LEER,
                when {
                    vista != null -> Lectura.Presente(enUso(vista, instaladas))
                    // Android 8 a 13 no muestra los que no declaran su tipo de respuesta: puede estar en marcha.
                    autorizado is Lectura.Presente -> Lectura.NoComprobable(Motivo.RESTRINGIDO_POR_SISTEMA)
                    autorizado is Lectura.NoComprobable -> autorizado
                    else -> Lectura.Ausente
                },
            )
        }
        return when {
            servicios is Lectura.NoComprobable && leidos.isEmpty() -> servicios
            // Puede haber otros. Si estuvieran autorizados, constarían en el ajuste.
            servicios is Lectura.NoComprobable -> Lectura.Presente(
                DetalleAccesibilidad(
                    leidos + ServicioAccesibilidad(
                        if (estado.serviciosAutorizados is Lectura.NoComprobable) SIN_LEER else Lectura.Ausente,
                        servicios, Lectura.Ausente,
                    ),
                ),
            )
            leidos.isEmpty() -> Lectura.Ausente
            else -> Lectura.Presente(DetalleAccesibilidad(leidos))
        }
    }

    /**
     * Lo que dice el archivo de la app. La lista de servicios instalados de Android no sirve: cuando una app cambia su
     * configuración en marcha, cambia también ahí.
     */
    private fun declarado(
        servicio: ServiceInfo,
        instaladas: Lectura<Set<String>>,
        recursos: () -> Lectura<Resources>,
    ): Lectura<ConfiguracionServicio> = leerXml(servicio, listOf(AccessibilityService.SERVICE_META_DATA), recursos) { xml, suyos ->
        // Sin metadatos vale lo que Android pone por defecto.
        var marcas = 0
        var eventos = 0
        var apps: String? = null
        var herramienta = false
        if (xml != null) {
            while (xml.next() != XmlPullParser.START_TAG) {
                if (xml.eventType == XmlPullParser.END_DOCUMENT) return@leerXml SIN_LEER
            }
            if (xml.name != "accessibility-service") return@leerXml SIN_LEER
            for ((atributo, marca) in ATRIBUTOS) {
                if (xml.atributo(suyos, atributo) { getBoolean(0, false) }) marcas = marcas or marca
            }
            eventos = xml.atributo(suyos, android.R.attr.accessibilityEventTypes) { getInt(0, 0) }
            apps = xml.atributo(suyos, android.R.attr.packageNames) { getString(0) }
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                herramienta = xml.atributo(suyos, android.R.attr.isAccessibilityTool) { getBoolean(0, false) }
            }
        }
        Lectura.Presente(
            ConfiguracionServicio(
                CapacidadServicio.de(marcas),
                EventoServicio.de(eventos),
                Lectura.Presente(Objetivo.de(apps?.let { SEPARADOR.split(it).asList() }, instaladas)),
                herramienta { herramienta },
            ),
        )
    }

    private fun enUso(info: AccessibilityServiceInfo, instaladas: Lectura<Set<String>>) = ConfiguracionServicio(
        CapacidadServicio.de(info.capabilities),
        EventoServicio.de(info.eventTypes),
        Lectura.Presente(Objetivo.de(info.packageNames?.asList(), instaladas)),
        herramienta { info.esHerramienta() },
    )

    @SuppressLint("NewApi")
    private fun AccessibilityServiceInfo.esHerramienta() = isAccessibilityTool

    private inline fun herramienta(dato: () -> Boolean): Valor =
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) valor(dato()) else Lectura.NoComprobable(Motivo.VERSION_ANDROID)

    // --- NFC ---

    private fun categorias(
        servicios: Lectura<List<ServiceInfo>>,
        recursos: () -> Lectura<Resources>,
    ): Lectura<Set<CategoriaNfc>> {
        if (servicios is Lectura.NoComprobable) return servicios
        val deTarjeta = servicios.conPermiso(permission.BIND_NFC_SERVICE)
        if (deTarjeta.isEmpty()) return Lectura.Ausente
        val leidas = deTarjeta.map { servicio ->
            leerXml(servicio, METADATOS_NFC, recursos) { xml, suyos ->
                val categorias = mutableSetOf<CategoriaNfc>()
                while (xml != null && xml.next() != XmlPullParser.END_DOCUMENT) {
                    if (xml.eventType != XmlPullParser.START_TAG || xml.name != "aid-group") continue
                    val pago = xml.atributo(suyos, android.R.attr.category) { getString(0) } == CardEmulation.CATEGORY_PAYMENT
                    categorias += if (pago) CategoriaNfc.PAGO else CategoriaNfc.OTROS
                }
                Lectura.Presente(categorias.ifEmpty { setOf(CategoriaNfc.OTROS) })
            }
        }
        // Con una sin leer, la lista estaría incompleta y podría faltar la de pagos.
        return leidas.firstOrNull { it is Lectura.NoComprobable }
            ?: Lectura.Presente(leidas.flatMapTo(mutableSetOf()) { (it as? Lectura.Presente)?.valor.orEmpty() })
    }

    private fun elegidaParaPagar(paquete: String, servicios: Lectura<List<ServiceInfo>>): Valor {
        val emula = servicios !is Lectura.Presente || servicios.conPermiso(permission.BIND_NFC_SERVICE).isNotEmpty()
        return when (val elegida = estado.appDePago) {
            is Lectura.Presente -> valor(elegida.valor == paquete)
            // Que el ajuste esté vacío no prueba que no haya ninguna.
            Lectura.Ausente -> if (emula) SIN_LEER else Lectura.Ausente
            is Lectura.NoComprobable -> if (emula) elegida else Lectura.Ausente
        }
    }

    // --- Metadatos ---

    /** Lee el primero de [nombres] que tenga. [leer] recibe `null` si no tiene ninguno. */
    private inline fun <T> leerXml(
        servicio: ServiceInfo,
        nombres: List<String>,
        recursos: () -> Lectura<Resources>,
        leer: (XmlPullParser?, Resources) -> Lectura<T>,
    ): Lectura<T> = leerLectura {
        // La lista de servicios llega sin metadatos.
        val completo = paquetes.getServiceInfo(componente(servicio), PackageManager.GET_META_DATA or CON_DESACTIVADOS)
        val suyos = when (val lectura = recursos()) {
            is Lectura.Presente -> lectura.valor
            Lectura.Ausente -> return@leerLectura SIN_LEER
            is Lectura.NoComprobable -> return@leerLectura lectura
        }
        val nombre = nombres.firstOrNull { completo.metaData?.containsKey(it) == true }
        if (nombre == null) leer(null, suyos) else suyos.getXml(completo.metaData.getInt(nombre)).use { leer(it, suyos) }
    }

    /** Resuelve las referencias a otros recursos de la app, como hace Android. */
    private inline fun <T> XmlPullParser.atributo(suyos: Resources, atributo: Int, leer: TypedArray.() -> T): T {
        val atributos: AttributeSet = Xml.asAttributeSet(this)
        val valores = suyos.obtainAttributes(atributos, intArrayOf(atributo))
        try {
            return valores.leer()
        } finally {
            valores.recycle()
        }
    }

    private fun Lectura<List<ServiceInfo>>.conPermiso(permiso: String): List<ServiceInfo> =
        if (this is Lectura.Presente) this.valor.filter { it.permission == permiso } else emptyList()

    private fun <T> Lectura<Set<T>>.contiene(elemento: T): Valor = when (this) {
        is Lectura.Presente -> valor(elemento in this.valor)
        Lectura.Ausente -> Lectura.Ausente
        is Lectura.NoComprobable -> this
    }

    private fun componente(servicio: ServiceInfo) = ComponentName(servicio.packageName, servicio.name)

    private companion object {
        val SIN_LEER = Lectura.NoComprobable(Motivo.ERROR_LECTURA)

        /** El mismo corte que hace Android. */
        val SEPARADOR: Pattern = Pattern.compile("\\s*,\\s*")

        val METADATOS_NFC = listOf(
            HostApduService.SERVICE_META_DATA, OffHostApduService.SERVICE_META_DATA,
            "android.nfc.cardemulation.host_nfcf_service",
        )

        /** Lo que Android lee del archivo en esta versión. */
        @SuppressLint("InlinedApi")
        val ATRIBUTOS = buildMap {
            put(android.R.attr.canRetrieveWindowContent, AccessibilityServiceInfo.CAPABILITY_CAN_RETRIEVE_WINDOW_CONTENT)
            put(
                android.R.attr.canRequestTouchExplorationMode,
                AccessibilityServiceInfo.CAPABILITY_CAN_REQUEST_TOUCH_EXPLORATION,
            )
            put(
                android.R.attr.canRequestFilterKeyEvents,
                AccessibilityServiceInfo.CAPABILITY_CAN_REQUEST_FILTER_KEY_EVENTS,
            )
            put(android.R.attr.canControlMagnification, AccessibilityServiceInfo.CAPABILITY_CAN_CONTROL_MAGNIFICATION)
            put(android.R.attr.canPerformGestures, AccessibilityServiceInfo.CAPABILITY_CAN_PERFORM_GESTURES)
            put(
                android.R.attr.canRequestFingerprintGestures,
                AccessibilityServiceInfo.CAPABILITY_CAN_REQUEST_FINGERPRINT_GESTURES,
            )
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                put(android.R.attr.canTakeScreenshot, AccessibilityServiceInfo.CAPABILITY_CAN_TAKE_SCREENSHOT)
            }
        }
    }
}
