package pe.qapaq.qhawak.funcionalidades.accesos

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import pe.qapaq.qhawak.core.diseno.ColorQhawak
import pe.qapaq.qhawak.core.diseno.EstadoError
import pe.qapaq.qhawak.core.diseno.EstadoVacio
import pe.qapaq.qhawak.core.diseno.EsqueletoTarjeta
import pe.qapaq.qhawak.core.diseno.FilaNavegable
import pe.qapaq.qhawak.core.diseno.GrupoFilas
import pe.qapaq.qhawak.core.diseno.IconoLinea
import pe.qapaq.qhawak.core.diseno.IconoQhawak
import pe.qapaq.qhawak.core.diseno.MedidaQhawak
import pe.qapaq.qhawak.core.diseno.esperaSuperaEsqueleto

@Composable
fun AccesosPantalla(
    estado: AccesosEstado,
    alAbrirCategoria: (CategoriaAcceso) -> Unit,
    alReintentar: () -> Unit,
    alAbrirAvisos: () -> Unit,
) {
    val esqueleto = esperaSuperaEsqueleto(estado.cargando && estado.resumen == null)
    Column(
        Modifier
            .fillMaxSize()
            .background(ColorQhawak.fondo)
            .verticalScroll(rememberScrollState())
            .padding(MedidaQhawak.margen),
        verticalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
    ) {
        EncabezadoAccesos(alAbrirAvisos)
        Text(stringResource(R.string.subtitulo_accesos), color = ColorQhawak.textoSecundario)
        when {
            estado.cargando && esqueleto -> {
                EsqueletoTarjeta()
                EsqueletoTarjeta()
            }
            estado.cargando -> Unit
            estado.error != null && estado.resumen == null -> {
                EstadoError(estado.error, stringResource(R.string.reintentar), alReintentar)
            }
            estado.nuncaRevisado -> EstadoVacio(stringResource(R.string.nunca_revisado_accesos))
            else -> GrupoFilas {
                estado.filas.forEach { fila ->
                    FilaCategoriaAcceso(fila, alAbrirCategoria)
                }
            }
        }
    }
}

@Composable
private fun EncabezadoAccesos(alAbrirAvisos: () -> Unit) {
    val avisos = stringResource(R.string.avisos)
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        Text(
            stringResource(R.string.titulo_accesos),
            color = ColorQhawak.textoPrincipal,
            style = MaterialTheme.typography.headlineSmall,
            modifier = Modifier.weight(1f),
        )
        Box(
            Modifier
                .size(MedidaQhawak.tactil)
                .semantics(mergeDescendants = true) { contentDescription = avisos }
                .clickable(role = Role.Button, onClick = alAbrirAvisos),
            contentAlignment = Alignment.Center,
        ) {
            IconoLinea(IconoQhawak.Campana, ColorQhawak.textoPrincipal)
        }
    }
}

@Composable
private fun FilaCategoriaAcceso(fila: FilaCategoria, alAbrir: (CategoriaAcceso) -> Unit) {
    val nombre = nombreCategoria(fila.categoria)
    val extremo = if (fila.comprobada) {
        pluralStringResource(R.plurals.cantidad_apps, fila.apps, fila.apps)
    } else {
        stringResource(R.string.sin_comprobar)
    }
    val lectura = stringResource(R.string.lectura_categoria, nombre, extremo)
    FilaNavegable(
        titulo = nombre,
        extremo = extremo,
        atenuada = fila.comprobada && fila.apps == 0,
        alPulsar = if (fila.comprobada) ({ alAbrir(fila.categoria) }) else null,
        icono = { IconoLinea(iconoCategoria(fila.categoria), ColorQhawak.informacion) },
        modifier = Modifier.semantics(mergeDescendants = true) { contentDescription = lectura },
    )
}

@Composable
fun nombreCategoria(categoria: CategoriaAcceso): String = stringResource(
    when (categoria) {
        CategoriaAcceso.Accesibilidad -> R.string.categoria_accesibilidad
        CategoriaAcceso.Notificaciones -> R.string.categoria_notificaciones
        CategoriaAcceso.Administracion -> R.string.categoria_administracion
        CategoriaAcceso.Superposicion -> R.string.categoria_superposicion
        CategoriaAcceso.Camara -> R.string.categoria_camara
        CategoriaAcceso.Microfono -> R.string.categoria_microfono
        CategoriaAcceso.Ubicacion -> R.string.categoria_ubicacion
    },
)

private fun iconoCategoria(categoria: CategoriaAcceso): IconoQhawak = when (categoria) {
    CategoriaAcceso.Administracion -> IconoQhawak.Escudo
    CategoriaAcceso.Accesibilidad -> IconoQhawak.Apps
    else -> IconoQhawak.Advertencia
}
