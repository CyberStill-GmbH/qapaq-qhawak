package pe.qapaq.qhawak

import android.accessibilityservice.AccessibilityServiceInfo
import android.app.KeyguardManager
import android.app.admin.DevicePolicyManager
import android.content.Context
import android.content.pm.ApplicationInfo
import android.content.pm.PackageManager
import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import android.os.Build
import android.os.Trace
import android.provider.Settings
import android.view.accessibility.AccessibilityManager
import java.util.concurrent.CancellationException

/**
 * Lee el perfil actual y construye el informe. Las reglas de interpretación están en Reglas.kt.
 * Las consultas a los servicios del sistema son síncronas: ejecutar [revisar] en un hilo de trabajo.
 */
class Inspector(context: Context) {
    private val contexto = context.applicationContext
    private val pm = contexto.packageManager

    fun revisar(): Revision = traza("qhawak:revisar") { revisarPerfil() }

    @Suppress("DEPRECATION")
    private fun revisarPerfil(): Revision {
        val inventario = traza("qhawak:inventario") { consultar { pm.getInstalledApplications(0) } }?.takeIf { apps ->
            // Si la propia app falta, la visibilidad de paquetes está restringida y el inventario es parcial.
            apps.any { it.packageName == contexto.packageName }
        }
        val servicios = consultar {
            checkNotNull(contexto.getSystemService(AccessibilityManager::class.java))
                .getEnabledAccessibilityServiceList(AccessibilityServiceInfo.FEEDBACK_ALL_MASK)
        }
        val oyentes = consultar {
            componentesHabilitados(Settings.Secure.getString(contexto.contentResolver, CLAVE_OYENTES))
        }
        val paquetes = (inventario.orEmpty().map { it.packageName } +
            servicios.orEmpty().map { it.resolveInfo.serviceInfo.packageName } +
            oyentes.orEmpty().map { it.first }).distinct()
        val marcas = try {
            traza("qhawak:clasificar") { Motor.clasificarPorPaquete(paquetes) }
        } catch (_: LinkageError) {
            null // Biblioteca nativa ausente para esta ABI: las comprobaciones independientes continúan.
        } catch (_: RuntimeException) {
            null
        }

        val secciones = listOf(
            Seccion("Depuración", depuracion()),
            Seccion("Bloqueo de pantalla", listOf(bloqueoPantalla(consultar {
                checkNotNull(contexto.getSystemService(KeyguardManager::class.java)).isDeviceSecure
            }))),
            Seccion("Servicios de accesibilidad", serviciosActivos(servicios, marcas)),
            Seccion("Acceso a notificaciones", oyentesActivos(oyentes, marcas)),
            Seccion("Administración del dispositivo", administradores()),
            Seccion("Red privada virtual", listOf(vpn(vpnActiva()))),
            Seccion("Control remoto", controlesRemotos(inventario, marcas)),
            Seccion("Origen de las aplicaciones", traza("qhawak:origen") { origenes(inventario) })
        )
        val visibles = inventario?.map { it.packageName }?.toSet()
        return Revision(secciones, Cobertura(visibles?.size,
            if (visibles == null || marcas == null) null else visibles.count { it in marcas },
            catalogoConsultado = marcas != null && paquetes.isNotEmpty()))
    }

    private fun depuracion(): List<Hallazgo> {
        fun leer(clave: String) = consultar { Settings.Global.getString(contexto.contentResolver, clave) }
        val sdk = Build.VERSION.SDK_INT
        val usb = interruptor("Depuración USB", leer(Settings.Global.ADB_ENABLED), ceroUsbFiable(sdk))
        val wifi = if (sdk >= Build.VERSION_CODES.R) {
            interruptor("Depuración inalámbrica", leer("adb_wifi_enabled"), true)
        } else {
            wifiNoDisponible()
        }
        val opciones = opcionesDesarrollador(leer(Settings.Global.DEVELOPMENT_SETTINGS_ENABLED), ceroUsbFiable(sdk))
        return listOf(opciones, usb, wifi)
    }

    private fun oyentesActivos(oyentes: List<Pair<String, String>>?, marcas: Map<String, Int>?): List<Hallazgo> {
        if (oyentes == null) return indeterminado(NOTIFICACIONES)
        return oyentes.map { (paquete, clase) ->
            val app = consultar { pm.getApplicationInfo(paquete, 0) }
            oyenteNotificaciones(app?.let(::etiqueta) ?: paquete, paquete, clase,
                delSistema = app != null && app.flags and ApplicationInfo.FLAG_SYSTEM != 0, marca = marcas?.get(paquete))
        }.sortedBy { it.detalle }
            .ifEmpty { sinHallazgos("Android no informó apps con acceso a notificaciones en este perfil.") }
    }

    /** Requiere ACCESS_NETWORK_STATE, un permiso normal que no habilita la conexión a Internet (ADR 0008). */
    private fun vpnActiva(): Boolean? = consultar {
        val conectividad = checkNotNull(contexto.getSystemService(ConnectivityManager::class.java))
        val red = conectividad.activeNetwork ?: return@consultar false
        conectividad.getNetworkCapabilities(red)?.hasTransport(NetworkCapabilities.TRANSPORT_VPN) ?: false
    }

    private fun serviciosActivos(servicios: List<AccessibilityServiceInfo>?, marcas: Map<String, Int>?): List<Hallazgo> {
        if (servicios == null) return indeterminado(ACCESIBILIDAD)
        return servicios.map { servicio ->
            val info = servicio.resolveInfo.serviceInfo
            servicioAccesibilidad(etiqueta(info.applicationInfo), info.packageName, info.name, marcas?.get(info.packageName))
        }.sortedBy { it.detalle }.ifEmpty { sinHallazgos("Android no informó servicios activos en este perfil.") }
    }

    private fun administradores(): List<Hallazgo> {
        val activos = consultar {
            checkNotNull(contexto.getSystemService(DevicePolicyManager::class.java)).activeAdmins.orEmpty()
        } ?: return indeterminado(SEGURIDAD)
        return activos.sortedBy { it.flattenToString() }.map { componente ->
            val nombre = consultar { pm.getReceiverInfo(componente, 0).applicationInfo }?.let(::etiqueta)
            administrador(nombre ?: componente.packageName, componente.flattenToShortString(), componente.packageName)
        }.ifEmpty { sinHallazgos("Android no informó administradores activos en este perfil.") }
    }

    private fun controlesRemotos(inventario: List<ApplicationInfo>?, marcas: Map<String, Int>?): List<Hallazgo> {
        if (inventario == null || marcas == null) return indeterminado(APLICACIONES)
        return inventario.filter { esControlRemoto(marcas[it.packageName] ?: Marca.NINGUNA) }
            .sortedBy { it.packageName }
            .map { controlRemoto(etiqueta(it), it.packageName) }
            .ifEmpty { sinHallazgos("Ningún identificador visible coincide con el catálogo de control remoto.") }
    }

    private fun origenes(inventario: List<ApplicationInfo>?): List<Hallazgo> {
        if (inventario == null) return indeterminado(APLICACIONES)
        val deUsuario = inventario.filter { it.flags and ApplicationInfo.FLAG_SYSTEM == 0 }
        return deUsuario.sortedBy { it.packageName }
            .mapNotNull { app -> origen(etiqueta(app), app.packageName, instalador(app.packageName)) }
            .ifEmpty { origenSinHallazgos(deUsuario.size) }
    }

    @Suppress("DEPRECATION")
    private fun instalador(paquete: String): String? = consultar {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) pm.getInstallSourceInfo(paquete).installingPackageName
        else pm.getInstallerPackageName(paquete)
    }

    private fun etiqueta(info: ApplicationInfo): String =
        consultar { etiquetaVisible(info.loadLabel(pm).toString(), info.packageName) } ?: info.packageName

    private companion object {
        /** Clave @Readable de AOSP; ver docs/fuentes-android.md. */
        const val CLAVE_OYENTES = "enabled_notification_listeners"
    }

    /** NFN-02: secciones visibles en el Profiler de Android Studio y en Perfetto. */
    private inline fun <T> traza(nombre: String, bloque: () -> T): T {
        Trace.beginSection(nombre)
        try {
            return bloque()
        } finally {
            Trace.endSection()
        }
    }

    private inline fun <T> consultar(lectura: () -> T): T? {
        // Las llamadas Binder en curso pueden terminar. Evita iniciar otra al salir de la pantalla.
        if (Thread.currentThread().isInterrupted) throw CancellationException()
        return try {
            lectura()
        } catch (_: PackageManager.NameNotFoundException) {
            null // La app puede desaparecer mientras se revisa el inventario.
        } catch (_: RuntimeException) {
            null // Incluye acceso denegado y servicios del sistema temporalmente indisponibles.
        }
    }
}
