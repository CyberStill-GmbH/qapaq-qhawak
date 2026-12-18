package pe.qapaq.qhawak

import android.accessibilityservice.AccessibilityServiceInfo
import android.app.admin.DevicePolicyManager
import android.content.Context
import android.content.pm.ApplicationInfo
import android.content.pm.PackageManager
import android.icu.lang.UCharacter
import android.icu.lang.UProperty
import android.os.Build
import android.provider.Settings
import android.view.accessibility.AccessibilityManager
import java.util.concurrent.CancellationException

enum class Estado { CORRECTO, REVISAR, DESCONOCIDO, INFORMATIVO }

data class Destino(val accion: String, val paquete: String? = null)
data class Hallazgo(val titulo: String, val detalle: String, val estado: Estado, val destino: Destino? = null)
data class Seccion(val titulo: String, val elementos: List<Hallazgo>)

class Inspector(context: Context) {
    private val contexto = context.applicationContext
    private val pm = contexto.packageManager
    private val desarrollo = Destino(Settings.ACTION_APPLICATION_DEVELOPMENT_SETTINGS)
    private val accesibilidad = Destino(Settings.ACTION_ACCESSIBILITY_SETTINGS)
    private val seguridad = Destino(Settings.ACTION_SECURITY_SETTINGS)
    private val aplicaciones = Destino(Settings.ACTION_MANAGE_APPLICATIONS_SETTINGS)

    /** Las consultas a los servicios del sistema son síncronas. Ejecutar en un hilo de trabajo. */
    @Suppress("DEPRECATION")
    fun revisar(): List<Seccion> {
        val inventario = consultar { pm.getInstalledApplications(0) }?.takeIf { apps ->
            apps.any { it.packageName == contexto.packageName }
        }
        val servicios = consultar {
            checkNotNull(contexto.getSystemService(AccessibilityManager::class.java))
                .getEnabledAccessibilityServiceList(AccessibilityServiceInfo.FEEDBACK_ALL_MASK)
        }
        val paquetes = (inventario.orEmpty().map { it.packageName } +
            servicios.orEmpty().map { it.resolveInfo.serviceInfo.packageName }).distinct()
        val marcas = try {
            val bits = Motor.clasificar(paquetes)
            paquetes.indices.associate { paquetes[it] to bits[it] }
        } catch (_: LinkageError) {
            null
        } catch (_: RuntimeException) {
            null
        }

        return listOf(
            Seccion("Depuración", depuracion()),
            Seccion("Servicios de accesibilidad", serviciosActivos(servicios, marcas)),
            Seccion("Administración del dispositivo", administradores()),
            Seccion("Control remoto", controlRemoto(inventario, marcas)),
            Seccion("Origen de las aplicaciones", origen(inventario))
        )
    }

    private fun depuracion(): List<Hallazgo> {
        fun leer(clave: String) = consultar { Settings.Global.getString(contexto.contentResolver, clave) }
        val usb = interruptor("Depuración USB", leer(Settings.Global.ADB_ENABLED), Build.VERSION.SDK_INT < 37)
        val wifi = if (Build.VERSION.SDK_INT >= 30) {
            interruptor("Depuración inalámbrica", leer("adb_wifi_enabled"), true)
        } else {
            Hallazgo("Depuración inalámbrica", "El ajuste de vinculación por Wi-Fi requiere Android 11 o posterior.",
                Estado.INFORMATIVO)
        }
        return listOf(usb, wifi)
    }

    private fun interruptor(titulo: String, valor: String?, ceroVisible: Boolean): Hallazgo = when {
        valor == "1" -> Hallazgo(titulo, "Activada. Puedes desactivarla en Opciones de desarrollador.",
            Estado.REVISAR, desarrollo)
        valor == "0" && ceroVisible -> Hallazgo(titulo, "Desactivada según el ajuste del sistema.", Estado.CORRECTO)
        else -> Hallazgo(titulo, "Android limita la lectura de este ajuste. Comprueba el interruptor en Opciones de desarrollador.",
            Estado.DESCONOCIDO, desarrollo)
    }

    private fun serviciosActivos(servicios: List<AccessibilityServiceInfo>?, marcas: Map<String, Int>?): List<Hallazgo> {
        if (servicios == null) return indeterminado(accesibilidad)
        return servicios.map { servicio ->
            val info = servicio.resolveInfo.serviceInfo
            val marca = marcas?.get(info.packageName)
            val estado = when {
                marca == null -> Estado.DESCONOCIDO
                marca and 2 != 0 -> Estado.INFORMATIVO
                else -> Estado.REVISAR
            }
            val texto = when (estado) {
                Estado.INFORMATIVO -> "Identificador incluido en el catálogo. Confirma que reconoces este servicio."
                Estado.REVISAR -> "Identificador fuera del catálogo. Revisa si autorizaste este servicio."
                else -> "Servicio activo. El catálogo local está indisponible."
            }
            Hallazgo(etiqueta(info.applicationInfo), "${info.packageName}/${info.name}\n$texto", estado, accesibilidad)
        }.sortedBy { it.detalle }.ifEmpty { sinHallazgos("Android no informó servicios activos en este perfil.") }
    }

    private fun administradores(): List<Hallazgo> {
        val activos = consultar {
            checkNotNull(contexto.getSystemService(DevicePolicyManager::class.java)).activeAdmins.orEmpty()
        } ?: return indeterminado(seguridad)
        return activos.sortedBy { it.flattenToString() }.map { componente ->
            val nombre = consultar { pm.getReceiverInfo(componente, 0).applicationInfo }?.let(::etiqueta)
            Hallazgo(nombre ?: componente.packageName,
                "${componente.flattenToShortString()}\nComprueba su autorización en Seguridad → Aplicaciones de administración.",
                Estado.REVISAR, seguridad)
        }.ifEmpty { sinHallazgos("Android no informó administradores activos en este perfil.") }
    }

    private fun controlRemoto(inventario: List<ApplicationInfo>?, marcas: Map<String, Int>?): List<Hallazgo> {
        if (inventario == null || marcas == null) return indeterminado(aplicaciones)
        return inventario.filter { marcas.getValue(it.packageName) and 1 != 0 }.sortedBy { it.packageName }.map {
            Hallazgo(etiqueta(it), "${it.packageName}\nAplicación de control remoto del catálogo. Comprueba si la instalaste.",
                Estado.REVISAR, detalles(it.packageName))
        }.ifEmpty { sinHallazgos("Ningún identificador visible coincide con el catálogo de control remoto.") }
    }

    @Suppress("DEPRECATION")
    private fun origen(inventario: List<ApplicationInfo>?): List<Hallazgo> {
        if (inventario == null) return indeterminado(aplicaciones)
        val hallazgos = mutableListOf<Hallazgo>()
        val deUsuario = inventario.filter { it.flags and ApplicationInfo.FLAG_SYSTEM == 0 }
        for (app in deUsuario.sortedBy { it.packageName }) {
            val paquete = app.packageName
            val instalador = consultar {
                if (Build.VERSION.SDK_INT >= 30) pm.getInstallSourceInfo(paquete).installingPackageName
                else pm.getInstallerPackageName(paquete)
            }
            if (instalador == "com.android.vending") continue
            val (estado, detalle) = if (instalador == null) {
                Estado.DESCONOCIDO to "Android no indica el instalador. El origen queda sin verificar."
            } else {
                Estado.REVISAR to "Android identifica a $instalador como instalador registrado, fuera de Google Play."
            }
            hallazgos += Hallazgo(etiqueta(app), "$paquete\n$detalle", estado, detalles(paquete))
        }
        return hallazgos.ifEmpty {
            sinHallazgos("Aplicaciones de usuario visibles: ${deUsuario.size}. Todas las consultadas indican Google Play como instalador.")
        }
    }

    private fun detalles(paquete: String) = Destino(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, paquete)

    private fun etiqueta(info: ApplicationInfo): String =
        consultar { etiquetaVisible(info.loadLabel(pm).toString(), info.packageName) } ?: info.packageName

    private fun indeterminado(destino: Destino) = listOf(Hallazgo("Lectura incompleta",
        "No se pudo completar la comprobación. Puedes revisarla en Ajustes.", Estado.DESCONOCIDO, destino))

    private fun sinHallazgos(detalle: String) = listOf(Hallazgo("Sin hallazgos", detalle, Estado.CORRECTO))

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

internal fun etiquetaVisible(etiqueta: String, paquete: String): String =
    etiqueta.lineSequence().first().filterNot { UCharacter.hasBinaryProperty(it.code, UProperty.BIDI_CONTROL) }
        .trim().take(100).ifBlank { paquete }
