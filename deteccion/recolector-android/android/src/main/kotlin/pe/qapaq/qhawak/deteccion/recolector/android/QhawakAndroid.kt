package pe.qapaq.qhawak.deteccion.recolector.android

import android.annotation.SuppressLint
import android.content.ComponentName
import android.content.Context
import android.content.pm.ApplicationInfo
import android.os.Build
import android.os.Debug
import android.view.MotionEvent
import pe.qapaq.qhawak.deteccion.recolector.modelo.Lectura
import pe.qapaq.qhawak.deteccion.recolector.modelo.Motivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionPropia
import pe.qapaq.qhawak.deteccion.recolector.modelo.Valor
import pe.qapaq.qhawak.deteccion.recolector.modelo.transformar
import pe.qapaq.qhawak.deteccion.recolector.modelo.valor

/**
 * Mira si algo puede estar interfiriendo con Qhawak. Hay que pedirlo otra vez justo antes de una acción sensible.
 *
 * [toque] es el que inició la acción. Sin él, como cuando se usa un lector de pantalla, no se sabe si algo la tapaba.
 */
public fun observarQhawak(context: Context, toque: MotionEvent?): ObservacionPropia {
    val contexto = context.applicationContext
    val paquete = contexto.packageName
    return ObservacionPropia(
        paquete = paquete,
        certificados = with(contexto.packageManager) { certificados(paquete, firma(paquete)) },
        depurable = leerLectura { valor(contexto.applicationInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE != 0) },
        depurador = leerLectura { valor(Debug.isDebuggerConnected()) },
        accesibilidadEnMarcha = contexto.serviciosEnMarcha()
            .transformar { it.keys.mapTo(mutableSetOf(), ComponentName::getPackageName) },
        accesibilidadAutorizada = contexto.conAccesibilidadAutorizada(),
        ventanaTapada = if (toque == null) {
            Lectura.NoComprobable(Motivo.ERROR_LECTURA)
        } else {
            ventanaTapada(toque.flags, Build.VERSION.SDK_INT)
        },
    )
}

/**
 * Basta con que estuviera tapada en parte: el engaño suele dejar a la vista solo el botón. Android no lo dice hasta la
 * versión 10. Las ventanas de una app con accesibilidad nunca cuentan, y el motor lo tiene en cuenta.
 */
@SuppressLint("InlinedApi") // Es una constante, y solo se usa desde la versión que la tiene.
internal fun ventanaTapada(marcas: Int, api: Int): Valor {
    val enParte = api >= Build.VERSION_CODES.Q
    val tapada = MotionEvent.FLAG_WINDOW_IS_OBSCURED or if (enParte) MotionEvent.FLAG_WINDOW_IS_PARTIALLY_OBSCURED else 0
    return when {
        marcas and tapada != 0 -> valor(true)
        enParte -> valor(false)
        else -> Lectura.NoComprobable(Motivo.VERSION_ANDROID)
    }
}
