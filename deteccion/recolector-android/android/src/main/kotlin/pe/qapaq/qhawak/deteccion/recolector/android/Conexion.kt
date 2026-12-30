package pe.qapaq.qhawak.deteccion.recolector.android

import android.content.Context
import android.os.SystemClock
import pe.qapaq.qhawak.deteccion.recolector.AlmacenEnArchivo
import pe.qapaq.qhawak.deteccion.recolector.AlmacenLineaBase
import pe.qapaq.qhawak.deteccion.recolector.Recolector

/**
 * Recolector conectado a Android.
 *
 * La etiqueta y lo que declaran sus servicios es lo único que carga recursos de otra app. Si una revisión cerró el
 * proceso, hay que repetirla con [etiquetas] en `false`, que no lee ninguno de los dos: puede que una app lo provoque a
 * propósito.
 *
 * Con [iconos] lee también cómo se ve cada app en el lanzador. Solo hace falta si hay apps protegidas con las que comparar:
 * dibujar iconos de desconocidos cuesta tiempo y memoria. Sin [etiquetas] tampoco se leen.
 */
public fun recolectorAndroid(context: Context, etiquetas: Boolean = true, iconos: Boolean = false): Recolector =
    Recolector(FuenteDeAppsAndroid(context, etiquetas, iconos), FuenteDeDispositivoAndroid(context), SystemClock::elapsedRealtime)

/**
 * Almacén en la carpeta que Android excluye siempre de las copias y de las transferencias a otro teléfono. Se borra
 * al desinstalar la app o borrar sus datos.
 */
public fun almacenLineaBaseAndroid(context: Context): AlmacenLineaBase = AlmacenEnArchivo(context.noBackupFilesDir)
