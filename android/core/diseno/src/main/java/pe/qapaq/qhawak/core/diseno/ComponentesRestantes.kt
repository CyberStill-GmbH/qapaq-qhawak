package pe.qapaq.qhawak.core.diseno

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.horizontalScroll
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight

@Composable
fun FilaInterruptor(titulo: String, detalle: String, activo: Boolean, alCambiar: (Boolean) -> Unit) {
    Row(
        Modifier
            .fillMaxWidth()
            .heightIn(min = MedidaQhawak.tactil)
            .clickable(role = Role.Switch) { alCambiar(!activo) }
            .padding(MedidaQhawak.relleno),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Column(Modifier.weight(1f)) {
            Text(titulo, color = ColorQhawak.textoPrincipal)
            Text(detalle, color = ColorQhawak.textoSecundario)
        }
        Switch(checked = activo, onCheckedChange = null)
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
            FilterChip(
                selected = i == activa,
                onClick = { alElegir(i) },
                label = { Text(texto) },
                colors = FilterChipDefaults.filterChipColors(
                    containerColor = ColorQhawak.superficie,
                    labelColor = ColorQhawak.textoPrincipal,
                    selectedContainerColor = ColorQhawak.primario,
                    selectedLabelColor = ColorQhawak.sobrePrimario,
                ),
            )
        }
    }
}

@Composable
fun PestanasSubrayadas(opciones: List<String>, activa: Int, alElegir: (Int) -> Unit) {
    Row(
        Modifier.horizontalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(MedidaQhawak.relleno),
    ) {
        opciones.forEachIndexed { i, texto ->
            val activaAhora = i == activa
            Column(
                Modifier
                    .width(IntrinsicSize.Max)
                    .heightIn(min = MedidaQhawak.tactil)
                    .semantics {
                        selected = activaAhora
                    }
                    .clickable(role = Role.Tab) { alElegir(i) }
                    .padding(vertical = MedidaQhawak.base),
            ) {
                Text(
                    texto,
                    color = if (activaAhora) ColorQhawak.primario else ColorQhawak.textoSecundario,
                )
                Box(
                    Modifier
                        .padding(top = MedidaQhawak.base)
                        .height(MedidaQhawak.base)
                        .fillMaxWidth()
                        .background(if (activaAhora) ColorQhawak.primario else ColorQhawak.fondo),
                )
            }
        }
    }
}

@Composable
fun CampoTexto(valor: String, etiqueta: String, alCambiar: (String) -> Unit) {
    OutlinedTextField(value = valor, onValueChange = alCambiar, label = { Text(etiqueta) }, modifier = Modifier.fillMaxWidth())
}

@Composable
fun ListaPasos(pasos: List<String>) {
    Column {
        pasos.forEachIndexed { i, paso ->
            Row(Modifier.fillMaxWidth().padding(vertical = MedidaQhawak.base)) {
                Box(
                    Modifier
                        .size(MedidaQhawak.tactil)
                        .background(ColorQhawak.superficie, shape = androidx.compose.foundation.shape.CircleShape),
                    contentAlignment = Alignment.Center,
                ) {
                    Text("${i + 1}", color = ColorQhawak.primario, style = MaterialTheme.typography.titleMedium)
                }
                Text(
                    paso,
                    color = ColorQhawak.textoPrincipal,
                    modifier = Modifier.padding(start = MedidaQhawak.entreTarjetas, top = MedidaQhawak.relleno),
                )
            }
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
    val iconos = listOf(IconoQhawak.Escudo, IconoQhawak.Advertencia, IconoQhawak.Apps, IconoQhawak.Ajustes)
    val seleccionada = stringResource(R.string.pestana_seleccionada)
    Row(
        Modifier
            .fillMaxWidth()
            .heightIn(min = MedidaQhawak.botonAlto)
            .background(ColorQhawak.barraNavegacion)
            .horizontalScroll(rememberScrollState())
            .padding(horizontal = MedidaQhawak.margen),
        horizontalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        pestanas.forEachIndexed { i, texto ->
            val activaAhora = i == activa
            val color = if (activaAhora) ColorQhawak.primario else ColorQhawak.textoSecundario
            val lectura = if (activaAhora) "$texto, $seleccionada" else texto
            Column(
                Modifier
                    .heightIn(min = MedidaQhawak.tactil)
                    .semantics(mergeDescendants = true) {
                        contentDescription = lectura
                        selected = activaAhora
                    }
                    .clickable(role = Role.Tab) { alElegir(i) }
                    .padding(MedidaQhawak.base),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                IconoLinea(iconos.getOrElse(i) { IconoQhawak.Escudo }, color)
                Text(
                    texto,
                    color = color,
                    style = MaterialTheme.typography.labelSmall,
                    fontWeight = if (activaAhora) FontWeight.Bold else FontWeight.Normal,
                )
                Box(
                    Modifier
                        .padding(top = MedidaQhawak.base)
                        .width(MedidaQhawak.tactil)
                        .height(MedidaQhawak.base)
                        .background(if (activaAhora) ColorQhawak.primario else ColorQhawak.barraNavegacion),
                )
            }
        }
    }
}

@Composable
fun PantallaProvisional(titulo: String, alVolver: () -> Unit) {
    Column(Modifier.fillMaxSize().background(ColorQhawak.fondo)) {
        Row(
            Modifier.fillMaxWidth().heightIn(min = MedidaQhawak.tactil).padding(horizontal = MedidaQhawak.base),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            val atras = stringResource(R.string.atras)
            Box(
                Modifier
                    .size(MedidaQhawak.tactil)
                    .semantics { contentDescription = atras }
                    .clickable(role = Role.Button, onClick = alVolver),
                contentAlignment = Alignment.Center,
            ) {
                IconoLinea(IconoQhawak.Atras, ColorQhawak.textoPrincipal)
            }
            Text(titulo, color = ColorQhawak.textoPrincipal, style = MaterialTheme.typography.titleMedium)
        }
        Text(
            stringResource(R.string.provisional_destino),
            Modifier.padding(MedidaQhawak.margen),
            color = ColorQhawak.textoSecundario,
            style = MaterialTheme.typography.bodyMedium,
        )
    }
}
