package pe.qapaq.qhawak.deteccion.recolector.android

import android.Manifest
import android.accessibilityservice.AccessibilityServiceInfo
import android.annotation.SuppressLint
import android.app.AppOpsManager
import android.app.admin.DevicePolicyManager
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.os.PowerManager
import android.os.Process
import android.provider.Settings
import android.view.accessibility.AccessibilityManager
import pe.qapaq.qhawak.deteccion.recolector.Cancelacion
import pe.qapaq.qhawak.deteccion.recolector.FuenteDeApps
import pe.qapaq.qhawak.deteccion.recolector.InventarioIlegible
import pe.qapaq.qhawak.deteccion.recolector.VistaDeApps
import pe.qapaq.qhawak.deteccion.recolector.modelo.Lectura
import pe.qapaq.qhawak.deteccion.recolector.modelo.Motivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.esPaquete
import pe.qapaq.qhawak.deteccion.recolector.modelo.paquetesDeAjuste
import pe.qapaq.qhawak.deteccion.recolector.modelo.transformar

/** Lee las apps del perfil en el que se ejecuta. */
public class FuenteDeAppsAndroid(
    context: Context,
    private val etiquetas: Boolean,
    private val iconos: Boolean = false,
) : FuenteDeApps {
    private val contexto = context.applicationContext
    private val paquetes = contexto.packageManager

    // Sin QUERY_ALL_PACKAGES la lista sale incompleta, y la vista lo indica.
    @SuppressLint("QueryPermissionsNeeded")
    override fun abrir(cancelacion: Cancelacion, solo: Set<String>?): VistaDeApps {
        val veTodas = Build.VERSION.SDK_INT < Build.VERSION_CODES.R ||
            contexto.checkSelfPermission(Manifest.permission.QUERY_ALL_PACKAGES) == PackageManager.PERMISSION_GRANTED
        val estado = EstadoGlobal(
            veTodas = veTodas,
            conIcono = conIcono(),
            accesibilidadAutorizada = contexto.conAccesibilidadAutorizada(),
            serviciosAutorizados = serviciosAutorizados(),
            serviciosEnMarcha = contexto.serviciosEnMarcha(),
            notificaciones = ajuste("enabled_notification_listeners"),
            administradores = contexto.administradores(),
            administradoras = contexto.administradoras(),
            // Desde Android 15 manda el papel de billetera, y solo cada app sabe si lo tiene ella.
            appDePago = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.VANILLA_ICE_CREAM) {
                Lectura.NoComprobable(Motivo.RESTRINGIDO_POR_SISTEMA)
            } else {
                leer { Settings.Secure.getString(contexto.contentResolver, "nfc_payment_default_component") }
                    .transformar { it.substringBefore('/') }
            },
        )
        val lector = LectorDeApp(
            paquetes,
            contexto.getSystemService(AppOpsManager::class.java),
            contexto.getSystemService(PowerManager::class.java),
            estado,
            etiquetas,
            iconos && etiquetas,
        )
        val lista = if (solo != null) Lista(solo, sinFicha = 0, completa = false) else listar(cancelacion, lector)
        val validos = lista.nombres.filterTo(mutableSetOf(), ::esPaquete)
        val sinDescribir = lista.nombres.size - validos.size
        val completa = veTodas && lista.completa && sinDescribir == 0
        if (completa) lector.instaladas = Lectura.Presente(validos)
        return Vista(validos, sinDescribir, lista.sinFicha, completa, estado.delicadas, lector)
    }

    private class Lista(val nombres: Set<String>, val sinFicha: Int, val completa: Boolean)

    /** Cruza la lista de Android con una segunda. Si no trae todo lo que hay en la otra, llegó cortada. */
    @SuppressLint("QueryPermissionsNeeded")
    private fun listar(cancelacion: Cancelacion, lector: LectorDeApp): Lista {
        val lista = leer {
            paquetes.getInstalledApplications(CON_DESACTIVADOS).mapTo(mutableSetOf<String>()) { it.packageName }
        }.nombres()
        val segunda = leer { porIdentificador(cancelacion) }.nombres()
        // Si se cancela a mitad, lo que falte por mirar cuenta como app: así la lista no parece completa.
        val (ausentes, sinFicha) = (segunda - lista).partition { cancelacion.cancelada() || lector.esApp(it) }
        val nombres = lista + ausentes
        if (nombres.isEmpty() && !cancelacion.cancelada()) throw InventarioIlegible()
        // Una que Android no describe nunca está en la primera lista. Si falta otra, es que llegó cortada.
        val cortada = ausentes.any { cancelacion.cancelada() || lector.descrita(it) }
        return Lista(nombres, sinFicha.size, segunda.isNotEmpty() && !cortada && !cancelacion.cancelada())
    }

    /**
     * Segunda lista de apps, obtenida identificador a identificador. `null` si se cancela.
     *
     * La de Android viaja por trozos. Si la ficha de una app no cabe en uno, Android 8 a 13 entrega la lista cortada sin
     * avisar y Android 14 falla entera. Una sola app con una ficha enorme podría ocultar a las demás. Aquí solo viajan
     * nombres.
     */
    private fun porIdentificador(cancelacion: Cancelacion): Set<String>? {
        val base = Process.myUid() / POR_PERFIL * POR_PERFIL
        val nombres = mutableSetOf<String>()
        for (identificador in DEL_SISTEMA + DE_APPS) {
            if (cancelacion.cancelada()) return null
            nombres += paquetes.getPackagesForUid(base + identificador).orEmpty()
        }
        return nombres
    }

    private fun Lectura<Set<String>>.nombres(): Set<String> = if (this is Lectura.Presente) this.valor else emptySet()

    /** Todo teléfono tiene alguna app con icono: una lista vacía es un fallo. */
    @SuppressLint("QueryPermissionsNeeded")
    private fun conIcono(): Lectura<Set<String>> = leerLectura {
        val inicio = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER)
        val apps = paquetes.queryIntentActivities(inicio, 0).mapTo(mutableSetOf()) { it.activityInfo.packageName }
        if (apps.isEmpty()) Lectura.NoComprobable(Motivo.ERROR_LECTURA) else Lectura.Presente(apps)
    }

    private fun ajuste(nombre: String) = contexto.appsDeAjuste(nombre)

    private fun serviciosAutorizados(): Lectura<Set<ComponentName>> = leer {
        Settings.Secure.getString(contexto.contentResolver, Settings.Secure.ENABLED_ACCESSIBILITY_SERVICES).orEmpty()
            .split(':').mapNotNullTo(mutableSetOf()) { ComponentName.unflattenFromString(it.trim()) }
    }

    private class Vista(
        override val paquetes: Set<String>,
        override val sinDescribir: Int,
        override val sinFicha: Int,
        override val completa: Boolean,
        override val delicadas: Set<String>,
        private val lector: LectorDeApp,
    ) : VistaDeApps {
        override fun observar(paquete: String) = lector.leer(paquete)
    }

    private companion object {
        /** Los identificadores de cada perfil van desplazados este número. */
        const val POR_PERFIL = 100_000
        val DEL_SISTEMA = 1_000..2_999
        val DE_APPS = Process.FIRST_APPLICATION_UID..Process.LAST_APPLICATION_UID
    }
}

internal fun Context.appsDeAjuste(nombre: String): Lectura<Set<String>> =
    leer { paquetesDeAjuste(Settings.Secure.getString(contentResolver, nombre)) }

internal fun Context.administradores(): Lectura<Set<String>> = leer {
    getSystemService(DevicePolicyManager::class.java).activeAdmins.orEmpty().mapTo(mutableSetOf()) { it.packageName }
}

/** El dueño del dispositivo o del perfil siempre es también administrador activo. */
internal fun Context.administradoras(): Lectura<Set<String>> = leer {
    val politicas = getSystemService(DevicePolicyManager::class.java)
    politicas.activeAdmins.orEmpty().map { it.packageName }
        .filterTo(mutableSetOf()) { politicas.isDeviceOwnerApp(it) || politicas.isProfileOwnerApp(it) }
}

internal fun Context.conAccesibilidadAutorizada(): Lectura<Set<String>> =
    appsDeAjuste(Settings.Secure.ENABLED_ACCESSIBILITY_SERVICES)

/** Con la configuración que usan ahora, que la app puede haber cambiado. */
internal fun Context.serviciosEnMarcha(): Lectura<Map<ComponentName, AccessibilityServiceInfo>> = leer {
    getSystemService(AccessibilityManager::class.java)
        .getEnabledAccessibilityServiceList(AccessibilityServiceInfo.FEEDBACK_ALL_MASK)
        .mapNotNull { info -> ComponentName.unflattenFromString(info.id)?.let { it to info } }.toMap()
}

/** Una app puede desactivar un componente y activarlo después: cuenta como declarado. */
internal const val CON_DESACTIVADOS =
    PackageManager.MATCH_DISABLED_COMPONENTS or PackageManager.MATCH_DISABLED_UNTIL_USED_COMPONENTS

/** Lo que Android entrega para todas las apps a la vez. Se lee una sola vez por recolección. */
internal class EstadoGlobal(
    val veTodas: Boolean,
    val conIcono: Lectura<Set<String>>,
    val accesibilidadAutorizada: Lectura<Set<String>>,
    val serviciosAutorizados: Lectura<Set<ComponentName>>,
    val serviciosEnMarcha: Lectura<Map<ComponentName, AccessibilityServiceInfo>>,
    val notificaciones: Lectura<Set<String>>,
    val administradores: Lectura<Set<String>>,
    val administradoras: Lectura<Set<String>>,
    /** Ausente si no hay ninguna elegida. */
    val appDePago: Lectura<String>,
) {
    val accesibilidadEnMarcha: Lectura<Set<String>> =
        serviciosEnMarcha.transformar { it.keys.mapTo(mutableSetOf(), ComponentName::getPackageName) }

    /** Una lista ilegible no adelanta a nadie. */
    val delicadas: Set<String> =
        listOf(accesibilidadAutorizada, accesibilidadEnMarcha, administradores, notificaciones)
            .flatMapTo(mutableSetOf()) { if (it is Lectura.Presente) it.valor else emptySet() }
}
