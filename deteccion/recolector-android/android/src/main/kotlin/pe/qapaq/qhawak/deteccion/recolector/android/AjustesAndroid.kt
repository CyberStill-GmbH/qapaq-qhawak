package pe.qapaq.qhawak.deteccion.recolector.android

import android.content.ActivityNotFoundException
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.ApplicationInfo
import android.net.Uri
import android.provider.Settings
import pe.qapaq.qhawak.deteccion.recolector.AbridorDeAjustes
import pe.qapaq.qhawak.deteccion.recolector.modelo.AccionSistema
import pe.qapaq.qhawak.deteccion.recolector.modelo.Apertura
import pe.qapaq.qhawak.deteccion.recolector.modelo.Lectura

/**
 * Abre la pantalla del sistema que atiende cada acción, por su nombre completo, y en una tarea vacía: otra app no puede recibir
 * la acción en su lugar.
 *
 * Cuando ya está abierta, una app con accesibilidad puede taparla o pulsar en ella. Eso no se puede impedir desde aquí.
 */
public class AjustesAndroid(context: Context) : AbridorDeAjustes {
    private val contexto = context.applicationContext

    override fun abrir(accion: AccionSistema, paquete: String): Apertura {
        val intencion = intencion(accion, paquete) ?: return Apertura.SIN_PANTALLA
        val pantallas = pantallas(intencion)
        val delSistema = pantallas.firstOrNull { it.second }?.first
            ?: return if (pantallas.isEmpty()) Apertura.SIN_PANTALLA else Apertura.NO_ES_DEL_SISTEMA
        return try {
            contexto.startActivity(intencion.setComponent(delSistema).addFlags(MARCAS))
            Apertura.ABIERTA
        } catch (_: ActivityNotFoundException) {
            Apertura.SIN_PANTALLA
        } catch (_: SecurityException) {
            // Un fabricante puede cerrarla a las demás apps.
            Apertura.SIN_PANTALLA
        }
    }

    /** Pantalla que se abriría. `null` si no hay ninguna del sistema. */
    public fun pantalla(accion: AccionSistema, paquete: String): ComponentName? =
        intencion(accion, paquete)?.let(::pantallas)?.firstOrNull { it.second }?.first

    /** Quien puede atenderla, y si venía con el teléfono. */
    private fun pantallas(intencion: Intent): List<Pair<ComponentName, Boolean>> {
        val lista = leer { contexto.packageManager.queryIntentActivities(intencion, 0) }
        if (lista !is Lectura.Presente) return emptyList()
        val pantallas = lista.valor.mapNotNull { it.activityInfo }.filter { it.exported && it.enabled }.map {
            ComponentName(it.packageName, it.name) to (it.applicationInfo.flags and ApplicationInfo.FLAG_SYSTEM != 0)
        }
        // Un fabricante puede traer otra app que también atienda la acción: antes, la de Android.
        return pantallas.sortedByDescending { it.first.packageName == AJUSTES }
    }

    private fun intencion(accion: AccionSistema, paquete: String): Intent? {
        fun deLaApp(accion: String) = Intent(accion, Uri.fromParts("package", paquete, null))
        return when (accion) {
            AccionSistema.LISTA_DE_ACCESIBILIDAD -> Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS)
            // No hay una acción pública. AOSP exporta esta pantalla; puede faltar en cada fabricante.
            AccionSistema.ADMINISTRADORES -> Intent().setClassName(AJUSTES, "$AJUSTES.DeviceAdminSettings")
            AccionSistema.NOTIFICACIONES_DE_LA_APP -> lectorDeNotificaciones(paquete)?.let {
                Intent(DETALLE_NOTIFICACIONES).putExtra(COMPONENTE_NOTIFICACIONES, it.flattenToString())
            }
            AccionSistema.LISTA_DE_NOTIFICACIONES -> Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS)
            AccionSistema.SUPERPOSICION_DE_LA_APP -> deLaApp(Settings.ACTION_MANAGE_OVERLAY_PERMISSION)
            AccionSistema.LISTA_DE_SUPERPOSICION -> Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION)
            AccionSistema.INSTALAR_DESDE_LA_APP -> deLaApp(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES)
            AccionSistema.FICHA_DE_LA_APP -> deLaApp(Settings.ACTION_APPLICATION_DETAILS_SETTINGS)
            // Muestra el diálogo de Android. La app debe declarar REQUEST_DELETE_PACKAGES.
            AccionSistema.DIALOGO_DE_DESINSTALAR -> deLaApp(Intent.ACTION_DELETE)
            AccionSistema.MODO_AVION -> Intent(Settings.ACTION_AIRPLANE_MODE_SETTINGS)
            AccionSistema.CONEXIONES -> Intent(Settings.ACTION_WIRELESS_SETTINGS)
            AccionSistema.DESARROLLADOR -> Intent(Settings.ACTION_APPLICATION_DEVELOPMENT_SETTINGS)
            AccionSistema.VPN -> Intent(Settings.ACTION_VPN_SETTINGS)
            AccionSistema.SEGURIDAD -> Intent(Settings.ACTION_SECURITY_SETTINGS)
            AccionSistema.AJUSTES -> Intent(Settings.ACTION_SETTINGS)
            AccionSistema.INDICACIONES -> null
        }
    }

    private fun lectorDeNotificaciones(paquete: String): ComponentName? {
        val autorizados = leer { Settings.Secure.getString(contexto.contentResolver, "enabled_notification_listeners") }
        if (autorizados !is Lectura.Presente) return null
        return autorizados.valor.split(':').mapNotNull(ComponentName::unflattenFromString)
            .firstOrNull { it.packageName == paquete }
    }

    private companion object {
        const val AJUSTES = "com.android.settings"

        // Vacía la tarea de Ajustes: si no, podría volver al frente con la pantalla de otra app encima.
        const val MARCAS = Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TASK

        // Públicas desde API 30. En versiones anteriores ninguna pantalla las atiende.
        const val DETALLE_NOTIFICACIONES = "android.settings.NOTIFICATION_LISTENER_DETAIL_SETTINGS"
        const val COMPONENTE_NOTIFICACIONES = "android.provider.extra.NOTIFICATION_LISTENER_COMPONENT_NAME"
    }
}
