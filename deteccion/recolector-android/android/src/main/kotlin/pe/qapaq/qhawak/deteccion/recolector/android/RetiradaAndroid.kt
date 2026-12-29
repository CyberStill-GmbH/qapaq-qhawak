package pe.qapaq.qhawak.deteccion.recolector.android

import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import android.os.UserManager
import pe.qapaq.qhawak.deteccion.recolector.modelo.Lectura
import pe.qapaq.qhawak.deteccion.recolector.modelo.Motivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionRetirada
import pe.qapaq.qhawak.deteccion.recolector.modelo.Valor
import pe.qapaq.qhawak.deteccion.recolector.modelo.valor

/** Mira si quedó algo de [paquete]. Hay que pedirlo junto con una revisión completa, después de desinstalarla. */
public fun observarRetirada(context: Context, paquete: String): ObservacionRetirada {
    val contexto = context.applicationContext
    val listas = listOf(
        contexto.conAccesibilidadAutorizada(),
        contexto.appsDeAjuste("enabled_notification_listeners"),
        contexto.administradores(),
    )
    return ObservacionRetirada(
        archivada = contexto.archivada(paquete),
        conAccesos = estaEnAlguna(listas, paquete),
        conDueno = when (val duenas = contexto.administradoras()) {
            is Lectura.Presente -> valor(duenas.valor.isNotEmpty())
            Lectura.Ausente -> Lectura.Ausente
            is Lectura.NoComprobable -> duenas
        },
        otroPerfil = leerLectura {
            valor(contexto.getSystemService(UserManager::class.java).userProfiles.size > 1)
        },
    )
}

/**
 * No sale en la lista normal: hay que pedirla. Se pide solo esa, porque con la marca Android puede dar menos datos.
 *
 * Si Android la describe y no está archivada, sigue instalada, diga lo que diga la lista: queda la duda.
 */
private fun Context.archivada(paquete: String): Valor = leerLectura {
    try {
        val archivada = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.VANILLA_ICE_CREAM) {
            val marcas = PackageManager.PackageInfoFlags.of(PackageManager.MATCH_ARCHIVED_PACKAGES)
            packageManager.getPackageInfo(paquete, marcas).applicationInfo?.isArchived == true
        } else {
            packageManager.getPackageInfo(paquete, 0)
            false
        }
        if (archivada) valor(true) else Lectura.NoComprobable(Motivo.ERROR_LECTURA)
    } catch (_: PackageManager.NameNotFoundException) {
        Lectura.Ausente
    }
}
