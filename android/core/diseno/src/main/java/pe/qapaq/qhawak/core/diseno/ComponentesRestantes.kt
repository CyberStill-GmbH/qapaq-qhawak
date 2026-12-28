package pe.qapaq.qhawak.core.diseno

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.FilterChip
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier

@Composable
fun FilaInterruptor(titulo: String, detalle: String, activo: Boolean, alCambiar: (Boolean) -> Unit) {
    Row(
        Modifier.fillMaxWidth().padding(MedidaQhawak.relleno),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Column(Modifier.weight(1f)) {
            Text(titulo, color = ColorQhawak.textoPrincipal)
            Text(detalle, color = ColorQhawak.textoSecundario)
        }
        Switch(checked = activo, onCheckedChange = alCambiar)
    }
}

@Composable
fun SelectorSegmentado(izquierda: String, derecha: String, izquierdaActiva: Boolean, alElegir: (Boolean) -> Unit) {
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(MedidaQhawak.base)) {
        FilterChip(selected = izquierdaActiva, onClick = { alElegir(true) }, label = { Text(izquierda) })
        FilterChip(selected = !izquierdaActiva, onClick = { alElegir(false) }, label = { Text(derecha) })
    }
}

@Composable
fun PastillasFiltro(opciones: List<String>, activa: Int, alElegir: (Int) -> Unit) {
    Row(horizontalArrangement = Arrangement.spacedBy(MedidaQhawak.base)) {
        opciones.forEachIndexed { i, texto ->
            FilterChip(selected = i == activa, onClick = { alElegir(i) }, label = { Text(texto) })
        }
    }
}

@Composable
fun PestanasSubrayadas(opciones: List<String>, activa: Int, alElegir: (Int) -> Unit) {
    Row(horizontalArrangement = Arrangement.spacedBy(MedidaQhawak.relleno)) {
        opciones.forEachIndexed { i, texto ->
            Text(
                texto,
                color = if (i == activa) ColorQhawak.primario else ColorQhawak.textoSecundario,
                modifier = Modifier.padding(vertical = MedidaQhawak.base),
            )
        }
    }
}

@Composable
fun CampoTexto(valor: String, etiqueta: String, alCambiar: (String) -> Unit) {
    OutlinedTextField(value = valor, onValueChange = alCambiar, label = { Text(etiqueta) }, modifier = Modifier.fillMaxWidth())
}

@Composable
fun ListaPasos(pasos: List<String>) {
    Column(verticalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas)) {
        pasos.forEachIndexed { i, paso ->
            Text("${i + 1}. $paso", color = ColorQhawak.textoPrincipal)
        }
    }
}

@Composable
fun BloqueExplicacion(titulo: String, cuerpo: String) {
    Column(Modifier.fillMaxWidth().padding(vertical = MedidaQhawak.base)) {
        Text(titulo, color = ColorQhawak.textoPrincipal)
        Text(cuerpo, color = ColorQhawak.textoSecundario)
    }
}

@Composable
fun BarraNavegacion(pestanas: List<String>, activa: Int, alElegir: (Int) -> Unit) {
    Row(
        Modifier.fillMaxWidth().height(MedidaQhawak.botonAlto).padding(horizontal = MedidaQhawak.margen),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        pestanas.forEachIndexed { i, texto ->
            Text(
                texto,
                color = if (i == activa) ColorQhawak.primario else ColorQhawak.textoSecundario,
                modifier = Modifier.padding(MedidaQhawak.base).clickable { alElegir(i) },
            )
        }
    }
}
