package pe.qapaq.qhawak.adaptadores.sistema

import android.accessibilityservice.AccessibilityServiceInfo
import android.app.admin.DevicePolicyManager
import android.content.Context
import android.content.pm.ApplicationInfo
import android.content.pm.PackageManager
import android.content.pm.Signature
import android.os.Build
import android.provider.Settings
import android.view.accessibility.AccessibilityManager
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.withContext
import kotlin.coroutines.coroutineContext
import pe.qapaq.qhawak.core.puente.AdminPuente
import pe.qapaq.qhawak.core.puente.AppPuente
import pe.qapaq.qhawak.core.puente.LecturaPuente
import pe.qapaq.qhawak.core.puente.ObservacionActual
import pe.qapaq.qhawak.core.puente.ServicioPuente
import java.security.MessageDigest

/** Recoge lo que revisa el motor anterior. */
class RecolectorObservacion(context: Context) : Recoleccion {
    private val contexto = context.applicationContext
    private val pm = contexto.packageManager

    override suspend fun recolectar(ahoraEpochMs: Long): ObservacionActual = withContext(Dispatchers.IO) {
        coroutineContext.ensureActive()
        recolectarEnHilo(ahoraEpochMs)
    }

    private fun recolectarEnHilo(ahoraEpochMs: Long): ObservacionActual {
        val propia = contexto.packageName
        val inventario = consultar { pm.getInstalledApplications(0) }.orEmpty()
        val apps = inventario.map { info ->
            AppPuente(
                paquete = info.packageName,
                etiqueta = etiqueta(info),
                sistema = info.flags and ApplicationInfo.FLAG_SYSTEM != 0,
                instalador = instalador(info.packageName),
                certificadoSha256 = huella(info.packageName),
            )
        }
        val servicios = consultar {
            checkNotNull(contexto.getSystemService(AccessibilityManager::class.java))
                .getEnabledAccessibilityServiceList(AccessibilityServiceInfo.FEEDBACK_ALL_MASK)
        }.orEmpty().map { servicio ->
            val info = servicio.resolveInfo.serviceInfo
            ServicioPuente(
                paquete = info.packageName,
                componente = "${info.packageName}/${info.name}",
                etiqueta = etiqueta(info.applicationInfo),
            )
        }
        val admins = consultar {
            checkNotNull(contexto.getSystemService(DevicePolicyManager::class.java)).activeAdmins.orEmpty()
        }.orEmpty().map { componente ->
            val nombre = consultar { pm.getReceiverInfo(componente, 0).applicationInfo }?.let(::etiqueta)
            AdminPuente(
                paquete = componente.packageName,
                componente = componente.flattenToString(),
                etiqueta = nombre ?: componente.packageName,
            )
        }
        return ObservacionActual(
            instanteEpochMs = ahoraEpochMs,
            paquetePropio = propia,
            certificadoPropioSha256 = huella(propia) ?: "0".repeat(64),
            apps = apps,
            accesibilidad = servicios,
            administradores = admins,
            depuracionUsb = leerUsb(),
            depuracionInalambrica = leerWifi(),
            api = Build.VERSION.SDK_INT.toUInt(),
        )
    }

    private fun leerUsb(): LecturaPuente {
        val valor = consultar { Settings.Global.getString(contexto.contentResolver, Settings.Global.ADB_ENABLED) }
        return when (valor) {
            "1" -> LecturaPuente.ACTIVADA
            "0" -> if (Build.VERSION.SDK_INT < 37) LecturaPuente.DESACTIVADA else LecturaPuente.NO_COMPROBABLE
            else -> LecturaPuente.NO_COMPROBABLE
        }
    }

    private fun leerWifi(): LecturaPuente {
        if (Build.VERSION.SDK_INT < 30) return LecturaPuente.NO_APLICA
        val valor = consultar { Settings.Global.getString(contexto.contentResolver, "adb_wifi_enabled") }
        return when (valor) {
            "1" -> LecturaPuente.ACTIVADA
            "0" -> LecturaPuente.DESACTIVADA
            else -> LecturaPuente.NO_COMPROBABLE
        }
    }

    @Suppress("DEPRECATION")
    private fun instalador(paquete: String): String? = consultar {
        if (Build.VERSION.SDK_INT >= 30) pm.getInstallSourceInfo(paquete).installingPackageName
        else pm.getInstallerPackageName(paquete)
    }

    private fun etiqueta(info: ApplicationInfo): String {
        val cruda = consultar { info.loadLabel(pm).toString() } ?: info.packageName
        return sanitizarNombreApp(cruda, info.packageName)
    }

    @Suppress("DEPRECATION")
    private fun huella(paquete: String): String? = consultar {
        val info = if (Build.VERSION.SDK_INT >= 28) {
            pm.getPackageInfo(paquete, PackageManager.GET_SIGNING_CERTIFICATES)
        } else {
            pm.getPackageInfo(paquete, PackageManager.GET_SIGNATURES)
        }
        val firmas: Array<Signature> = if (Build.VERSION.SDK_INT >= 28) {
            info.signingInfo?.apkContentsSigners ?: emptyArray()
        } else {
            info.signatures ?: emptyArray()
        }
        val primera = firmas.firstOrNull() ?: return@consultar null
        MessageDigest.getInstance("SHA-256").digest(primera.toByteArray()).joinToString("") { b ->
            "%02x".format(b)
        }
    }

    private inline fun <T> consultar(lectura: () -> T): T? = try {
        lectura()
    } catch (_: PackageManager.NameNotFoundException) {
        null
    } catch (_: RuntimeException) {
        null
    }
}
