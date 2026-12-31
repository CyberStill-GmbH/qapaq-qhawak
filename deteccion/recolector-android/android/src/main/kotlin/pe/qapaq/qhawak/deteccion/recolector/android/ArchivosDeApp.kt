package pe.qapaq.qhawak.deteccion.recolector.android

import android.content.pm.PackageManager
import android.os.Build
import java.io.File

/**
 * Archivos de una app instalada, para que el motor los lea. Son iguales mientras la app no se actualice: hay que
 * pedirlos otra vez al terminar y descartar lo leído si cambiaron.
 */
public data class ArchivosDeApp(
    val versionCodigo: Long,
    val actualizada: Long,
    /** Ruta y bytes. La primera es la base. Con -1, Android no deja ver el tamaño. */
    val archivos: List<Pair<String, Long>>,
)

/** `null` si la app no está o Android no los entrega. */
public fun archivosDeApp(paquetes: PackageManager, paquete: String): ArchivosDeApp? = try {
    val info = paquetes.getPackageInfo(paquete, 0)
    val app = info.applicationInfo
    val base = app?.sourceDir
    if (base == null) {
        null
    } else {
        @Suppress("DEPRECATION")
        val version =
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) info.longVersionCode else info.versionCode.toLong()
        val rutas = listOf(base) + app.splitSourceDirs.orEmpty()
        ArchivosDeApp(
            version, info.lastUpdateTime,
            rutas.map { ruta -> ruta to File(ruta).let { if (it.canRead()) it.length() else -1 } },
        )
    }
} catch (_: Exception) {
    null
}
