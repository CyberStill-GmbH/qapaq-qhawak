package pe.qapaq.qhawak

import android.graphics.Bitmap
import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.platform.LocalDensity
import pe.qapaq.qhawak.adaptadores.sistema.CacheIconosApp
import pe.qapaq.qhawak.core.diseno.MedidaQhawak
import pe.qapaq.qhawak.funcionalidades.hallazgos.IconoGenericoApp

@Composable
fun IconoAppVisible(paquete: String?, cache: CacheIconosApp) {
    val ladoPx = with(LocalDensity.current) { MedidaQhawak.tactil.roundToPx().coerceAtMost(256) }
    var mapa by remember(paquete, ladoPx) { mutableStateOf<Bitmap?>(null) }
    LaunchedEffect(paquete, ladoPx) {
        mapa = if (paquete.isNullOrBlank()) null else cache.icono(paquete, ladoPx)
    }
    val actual = mapa
    if (actual != null) {
        Image(
            bitmap = actual.asImageBitmap(),
            contentDescription = null,
            modifier = Modifier.size(MedidaQhawak.tactil),
        )
    } else {
        IconoGenericoApp()
    }
}
