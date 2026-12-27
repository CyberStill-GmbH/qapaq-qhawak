package pe.qapaq.qhawak.core.diseno

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics

enum class TonoTarjeta { Urgente, Neutra, Correcta }

@Composable
fun TarjetaEstado(
    titulo: String,
    detalle: String,
    tono: TonoTarjeta,
    modifier: Modifier = Modifier,
    icono: @Composable (() -> Unit)? = null,
    alPulsar: (() -> Unit)? = null,
) {
    val borde = when (tono) {
        TonoTarjeta.Urgente -> ColorQhawak.peligro
        TonoTarjeta.Correcta -> ColorQhawak.primario
        TonoTarjeta.Neutra -> ColorQhawak.borde
    }
    val fondo = if (tono == TonoTarjeta.Urgente) ColorQhawak.superficiePeligro else ColorQhawak.superficie
    val gravedad = stringResource(
        when (tono) {
            TonoTarjeta.Urgente -> R.string.gravedad_urgente
            TonoTarjeta.Correcta -> R.string.gravedad_correcta
            TonoTarjeta.Neutra -> R.string.gravedad_neutra
        },
    )
    val accion = if (alPulsar != null) stringResource(R.string.accion_abrir) else null
    val lectura = listOfNotNull(gravedad, titulo, detalle, accion).joinToString(". ")
    Surface(
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = MedidaQhawak.tactil)
            .semantics(mergeDescendants = true) { contentDescription = lectura }
            .then(if (alPulsar != null) Modifier.clickable(role = Role.Button, onClick = alPulsar) else Modifier),
        shape = RoundedCornerShape(MedidaQhawak.radioTarjeta),
        color = fondo,
        border = BorderStroke(MedidaQhawak.borde, borde),
        shadowElevation = MedidaQhawak.base * 0,
    ) {
        Row(
            Modifier.padding(MedidaQhawak.relleno),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (icono != null) {
                icono()
            }
            Column(Modifier.padding(start = if (icono != null) MedidaQhawak.entreTarjetas else MedidaQhawak.base * 0)) {
                Text(titulo, color = ColorQhawak.textoPrincipal, style = MaterialTheme.typography.titleMedium)
                Text(detalle, color = ColorQhawak.textoSecundario, style = MaterialTheme.typography.bodyMedium)
            }
        }
    }
}

@Composable
fun TarjetaMetrica(
    valor: String,
    etiqueta: String,
    modifier: Modifier = Modifier,
    colorValor: Color = ColorQhawak.textoPrincipal,
    icono: @Composable (() -> Unit)? = null,
    alPulsar: (() -> Unit)? = null,
    nota: String? = null,
) {
    val lectura = listOfNotNull(etiqueta, valor, nota).joinToString(", ")
    Surface(
        modifier = modifier
            .heightIn(min = MedidaQhawak.tactil)
            .semantics(mergeDescendants = true) { contentDescription = lectura }
            .then(if (alPulsar != null) Modifier.clickable(role = Role.Button, onClick = alPulsar) else Modifier),
        shape = RoundedCornerShape(MedidaQhawak.radioTarjeta),
        color = ColorQhawak.superficie,
        border = BorderStroke(MedidaQhawak.borde, ColorQhawak.borde),
    ) {
        Column(Modifier.padding(MedidaQhawak.base * 2)) {
            if (icono != null) icono()
            val estiloValor = if (valor.all { it.isDigit() }) {
                MaterialTheme.typography.headlineSmall
            } else {
                MaterialTheme.typography.bodyMedium
            }
            val numero = valor.toIntOrNull()
            val visible = if (numero != null) textoConteoVisible(valor, conteoSuave(numero)) else valor
            Text(visible, color = colorValor, style = estiloValor)
            Text(etiqueta, color = ColorQhawak.textoSecundario, style = MaterialTheme.typography.labelSmall)
            if (nota != null) {
                Text(nota, color = ColorQhawak.textoSecundario, style = MaterialTheme.typography.labelSmall)
            }
        }
    }
}

@Composable
fun FilaNavegable(
    titulo: String,
    detalle: String? = null,
    modifier: Modifier = Modifier,
    alPulsar: (() -> Unit)? = null,
    icono: @Composable (() -> Unit)? = null,
    extremo: String? = null,
    atenuada: Boolean = false,
) {
    val colorTitulo = if (atenuada) ColorQhawak.textoSecundario else ColorQhawak.textoPrincipal
    val apilar = androidx.compose.ui.platform.LocalDensity.current.fontScale >= 1.5f
    Column(
        modifier
            .fillMaxWidth()
            .heightIn(min = MedidaQhawak.tactil)
            .then(if (alPulsar != null) Modifier.clickable(role = Role.Button, onClick = alPulsar) else Modifier)
            .padding(MedidaQhawak.relleno),
    ) {
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
            if (icono != null) {
                icono()
            }
            Column(Modifier.weight(1f).padding(start = if (icono != null) MedidaQhawak.entreTarjetas else MedidaQhawak.base * 0)) {
                Text(titulo, color = colorTitulo)
                if (detalle != null) Text(detalle, color = ColorQhawak.textoSecundario)
                if (apilar && extremo != null) {
                    Text(extremo, color = ColorQhawak.textoSecundario)
                }
            }
            if (!apilar && extremo != null) {
                Text(extremo, color = ColorQhawak.textoSecundario, modifier = Modifier.padding(start = MedidaQhawak.base))
            }
            if (alPulsar != null) {
                Text("›", color = ColorQhawak.textoSecundario, modifier = Modifier.padding(start = MedidaQhawak.base))
            }
        }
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
fun BarraSuperior(titulo: String, alVolver: (() -> Unit)? = null) {
    Row(
        Modifier.fillMaxWidth().heightIn(min = MedidaQhawak.tactil),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (alVolver != null) {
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
        }
        Text(
            titulo,
            color = ColorQhawak.textoPrincipal,
            style = MaterialTheme.typography.titleMedium,
            modifier = Modifier.weight(1f),
        )
    }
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
