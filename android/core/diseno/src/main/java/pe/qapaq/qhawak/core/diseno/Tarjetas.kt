package pe.qapaq.qhawak.core.diseno

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color

enum class TonoTarjeta { Urgente, Neutra, Correcta }

@Composable
fun TarjetaEstado(titulo: String, detalle: String, tono: TonoTarjeta, modifier: Modifier = Modifier) {
    val borde = when (tono) {
        TonoTarjeta.Urgente -> ColorQhawak.peligro
        TonoTarjeta.Correcta -> ColorQhawak.primario
        TonoTarjeta.Neutra -> ColorQhawak.borde
    }
    val fondo = if (tono == TonoTarjeta.Urgente) ColorQhawak.superficiePeligro else ColorQhawak.superficie
    Surface(
        modifier = modifier.fillMaxWidth(),
        shape = RoundedCornerShape(MedidaQhawak.radioTarjeta),
        color = fondo,
        border = BorderStroke(MedidaQhawak.borde, borde),
        shadowElevation = MedidaQhawak.base * 0,
    ) {
        Column(Modifier.padding(MedidaQhawak.relleno)) {
            Text(titulo, color = ColorQhawak.textoPrincipal)
            Text(detalle, color = ColorQhawak.textoSecundario)
        }
    }
}

@Composable
fun TarjetaMetrica(valor: String, etiqueta: String, modifier: Modifier = Modifier) {
    Surface(
        modifier = modifier,
        shape = RoundedCornerShape(MedidaQhawak.radioTarjeta),
        color = ColorQhawak.superficie,
        border = BorderStroke(MedidaQhawak.borde, ColorQhawak.borde),
    ) {
        Column(Modifier.padding(MedidaQhawak.relleno)) {
            Text(valor, color = ColorQhawak.textoPrincipal)
            Text(etiqueta, color = ColorQhawak.textoSecundario)
        }
    }
}

@Composable
fun FilaNavegable(titulo: String, detalle: String? = null, modifier: Modifier = Modifier) {
    Column(modifier.fillMaxWidth().padding(MedidaQhawak.relleno)) {
        Text(titulo, color = ColorQhawak.textoPrincipal)
        if (detalle != null) Text(detalle, color = ColorQhawak.textoSecundario)
    }
}

@Composable
fun GrupoFilas(modifier: Modifier = Modifier, contenido: @Composable () -> Unit) {
    Surface(
        modifier = modifier.fillMaxWidth(),
        shape = RoundedCornerShape(MedidaQhawak.radioTarjeta),
        color = ColorQhawak.superficie,
        border = BorderStroke(MedidaQhawak.borde, ColorQhawak.borde),
    ) { Column { contenido() } }
}

@Composable
fun AvisoInformativo(texto: String, modifier: Modifier = Modifier) {
    Surface(
        modifier = modifier.fillMaxWidth(),
        shape = RoundedCornerShape(MedidaQhawak.radioTarjeta),
        color = ColorQhawak.superficie,
        border = BorderStroke(MedidaQhawak.borde, ColorQhawak.informacion),
    ) {
        Text(texto, Modifier.padding(MedidaQhawak.relleno), color = ColorQhawak.textoSecundario)
    }
}

@Composable
fun EstadoVacio(texto: String) {
    Text(texto, color = ColorQhawak.textoSecundario)
}

@Composable
fun EstadoError(texto: String, accion: String, alPulsar: () -> Unit) {
    Column {
        Text(texto, color = ColorQhawak.peligro)
        BotonPrincipal(accion, alPulsar = alPulsar)
    }
}

@Composable
fun EstadoCargando(texto: String) {
    Text(texto, color = ColorQhawak.textoSecundario)
}

@Composable
fun BarraSuperior(titulo: String) {
    Text(titulo, color = ColorQhawak.textoPrincipal)
}

@Composable
fun IndicadorPaginas(total: Int, actual: Int) {
    Row {
        repeat(total) { indice ->
            val color = if (indice == actual) ColorQhawak.primario else ColorQhawak.borde
            Text("●", color = color)
        }
    }
}

@Composable
fun LogoFinancieraDecorativo(modifier: Modifier = Modifier) {
    androidx.compose.foundation.Image(
        painter = androidx.compose.ui.res.painterResource(R.drawable.logo_financiera_qapaq),
        contentDescription = null,
        modifier = modifier,
    )
}
