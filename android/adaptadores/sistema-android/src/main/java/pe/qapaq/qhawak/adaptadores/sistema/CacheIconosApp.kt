package pe.qapaq.qhawak.adaptadores.sistema

import android.content.Context
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.drawable.BitmapDrawable
import android.graphics.drawable.Drawable
import android.util.LruCache
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.withContext
import kotlin.coroutines.coroutineContext

/**
 * Iconos de apps: se piden al ser visibles, fuera del hilo principal,
 * reducidos al tamaño mostrado y con caché limitada.
 */
class CacheIconosApp(context: Context, maxEntradas: Int = 48) {
    private val pm = context.applicationContext.packageManager
    private val cache = LruCache<String, Bitmap>(maxEntradas)

    suspend fun icono(paquete: String, tamanoPx: Int): Bitmap? = withContext(Dispatchers.IO) {
        coroutineContext.ensureActive()
        if (paquete.isBlank() || tamanoPx <= 0 || tamanoPx > 256) return@withContext null
        val clave = "$paquete@$tamanoPx"
        cache.get(clave)?.let { return@withContext it }
        val dibujo = try {
            pm.getApplicationIcon(paquete)
        } catch (_: PackageManager.NameNotFoundException) {
            return@withContext null
        } catch (_: RuntimeException) {
            return@withContext null
        }
        val mapa = reducir(dibujo, tamanoPx) ?: return@withContext null
        cache.put(clave, mapa)
        mapa
    }

    private fun reducir(dibujo: Drawable, tamanoPx: Int): Bitmap? {
        return try {
            if (dibujo is BitmapDrawable) {
                val origen = dibujo.bitmap ?: return null
                if (origen.width <= 0 || origen.height <= 0) return null
                if (origen.byteCount > 4_000_000) return null
            }
            val mapa = Bitmap.createBitmap(tamanoPx, tamanoPx, Bitmap.Config.ARGB_8888)
            val lienzo = Canvas(mapa)
            dibujo.setBounds(0, 0, tamanoPx, tamanoPx)
            dibujo.draw(lienzo)
            mapa
        } catch (_: RuntimeException) {
            null
        } catch (_: OutOfMemoryError) {
            null
        }
    }
}
