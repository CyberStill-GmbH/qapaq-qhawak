package pe.qapaq.qhawak.adaptadores.sistema

import android.content.ActivityNotFoundException
import android.content.ComponentName
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.provider.Settings

fun resolverAjustes(pm: PackageManager, solicitud: Intent): Intent? {
    val filtros = PackageManager.MATCH_SYSTEM_ONLY or PackageManager.MATCH_DEFAULT_ONLY
    val paquetesDeAjustes = pm.queryIntentActivities(Intent(Settings.ACTION_SETTINGS), filtros)
        .map { it.activityInfo }
        .filter { it.exported && it.packageName != "android" }
        .map { it.packageName }.toSet()
    val actividad = pm.queryIntentActivities(solicitud, filtros)
        .map { it.activityInfo }
        .firstOrNull { it.exported && it.packageName in paquetesDeAjustes } ?: return null
    return Intent(solicitud).setComponent(ComponentName(actividad.packageName, actividad.name))
}

fun intentDetalles(paquete: String) =
    Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", paquete, null))

fun intentarAbrir(pm: PackageManager, start: (Intent) -> Unit, solicitud: Intent): Boolean {
    return try {
        val destino = resolverAjustes(pm, solicitud) ?: return false
        start(destino)
        true
    } catch (_: ActivityNotFoundException) {
        false
    } catch (_: SecurityException) {
        false
    }
}
