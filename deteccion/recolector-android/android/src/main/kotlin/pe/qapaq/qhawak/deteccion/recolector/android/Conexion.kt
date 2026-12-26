package pe.qapaq.qhawak.deteccion.recolector.android

import android.content.Context
import android.os.SystemClock
import pe.qapaq.qhawak.deteccion.recolector.AlmacenEnArchivo
import pe.qapaq.qhawak.deteccion.recolector.AlmacenLineaBase
import pe.qapaq.qhawak.deteccion.recolector.Recolector

/** Recolector conectado a Android. */
public fun recolectorAndroid(context: Context): Recolector =
    Recolector(FuenteDeAppsAndroid(context), FuenteDeDispositivoAndroid(context), SystemClock::elapsedRealtime)

/**
 * Almacén en la carpeta que Android excluye siempre de las copias y de las transferencias a otro teléfono. Se borra
 * al desinstalar la app o borrar sus datos.
 */
public fun almacenLineaBaseAndroid(context: Context): AlmacenLineaBase = AlmacenEnArchivo(context.noBackupFilesDir)
