package pe.qapaq.qhawak.core.diseno

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

object ColorQhawak {
    val fondo = Color(0xFF00101B)
    val barraNavegacion = Color(0xFF01121D)
    val superficie = Color(0xFF0C222F)
    val superficieCampo = Color(0xFF11242F)
    val borde = Color(0xFF1E3542)
    val primario = Color(0xFF00E8B1)
    val sobrePrimario = Color(0xFF00101B)
    val textoPrincipal = Color(0xFFFFFFFF)
    val textoSecundario = Color(0xFFA9B8C3)
    val peligro = Color(0xFFFF5A55)
    val superficiePeligro = Color(0xFF381A21)
    val fondoAlerta = Color(0xFF160F15)
    val advertencia = Color(0xFFFFC83D)
    val informacion = Color(0xFF6CB5DE)
}

object MedidaQhawak {
    val base = 4.dp
    val margen = 20.dp
    val entreTarjetas = 12.dp
    val relleno = 16.dp
    val radioTarjeta = 12.dp
    val radioBoton = 12.dp
    val botonAlto = 56.dp
    val tactil = 48.dp
    val borde = 1.dp
    val logoFinancieraAlto = 26.dp
}

object TipoQhawak {
    val portada = 28.sp
    val pantalla = 22.sp
    val seccion = 18.sp
    val fila = 16.sp
    val cuerpo = 14.sp
    val etiqueta = 12.sp
}

object MovimientoQhawak {
    const val rapidoMs = 150
    const val normalMs = 220
    const val amplioMs = 300
    const val cortoMs = rapidoMs
    const val medioMs = normalMs
    const val largoMs = amplioMs
    const val esperaEsqueletoMs = amplioMs
    const val splashMaxMs = 900
}
