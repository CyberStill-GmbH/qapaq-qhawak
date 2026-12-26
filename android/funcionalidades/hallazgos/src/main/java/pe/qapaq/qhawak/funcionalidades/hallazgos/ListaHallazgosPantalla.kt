package pe.qapaq.qhawak.funcionalidades.hallazgos

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Snackbar
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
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
import pe.qapaq.qhawak.core.diseno.GrupoFilas
import pe.qapaq.qhawak.core.diseno.IconoLinea
import pe.qapaq.qhawak.core.diseno.IconoQhawak
import pe.qapaq.qhawak.core.diseno.MedidaQhawak
import pe.qapaq.qhawak.core.diseno.PastillasFiltro
import pe.qapaq.qhawak.core.diseno.TarjetaEstado
import pe.qapaq.qhawak.core.diseno.TonoTarjeta
import pe.qapaq.qhawak.core.diseno.conteoSuave
import pe.qapaq.qhawak.core.diseno.esperaSuperaEsqueleto
import pe.qapaq.qhawak.core.puente.HallazgoPuente

@Composable
fun ListaHallazgosPantalla(
    estado: HallazgosEstado,
    alFiltrar: (FiltroHallazgos) -> Unit,
    alAbrir: (HallazgoPuente) -> Unit,
    alReintentar: () -> Unit,
    alRevisar: () -> Unit,
    alAbrirAvisos: () -> Unit,
    alDeshacer: () -> Unit,
    alOcultarDeshacer: () -> Unit,
    iconoApp: @Composable (String?) -> Unit = { IconoGenericoApp() },
) {
    val lista = rememberLazyListState()
    val esqueleto = esperaSuperaEsqueleto(estado.cargando && estado.hallazgos.isEmpty())
    Column(
        Modifier.fillMaxSize().background(ColorQhawak.fondo).padding(MedidaQhawak.margen),
        verticalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
    ) {
        EncabezadoHallazgos(alAbrirAvisos)
        when {
            estado.cargando && esqueleto -> {
                EsqueletoTarjeta()
                EsqueletoTarjeta()
            }
            estado.cargando -> Unit
            estado.error != null && estado.hallazgos.isEmpty() -> {
                EstadoError(estado.error, stringResource(R.string.reintentar), alReintentar)
            }
            estado.nuncaRevisado -> {
                EstadoVacio(stringResource(R.string.nunca_revisado_hallazgos))
            }
            else -> ContenidoHallazgos(estado, lista, alFiltrar, alAbrir, alRevisar, iconoApp)
        }
        if (estado.error != null && estado.hallazgos.isNotEmpty()) {
            EstadoError(estado.error, stringResource(R.string.reintentar), alReintentar)
        }
        if (estado.deshacerId != null) {
            Snackbar(
                action = {
                    TextButton(onClick = alDeshacer) { Text(stringResource(R.string.deshacer)) }
                },
                dismissAction = {
                    TextButton(onClick = alOcultarDeshacer) { Text(stringResource(R.string.cerrar)) }
                },
            ) { Text(stringResource(R.string.reconocido_aviso)) }
        }
    }
}

@Composable
private fun EncabezadoHallazgos(alAbrirAvisos: () -> Unit) {
    val avisos = stringResource(R.string.avisos)
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        Text(
            stringResource(R.string.titulo_hallazgos),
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
private fun ContenidoHallazgos(
    estado: HallazgosEstado,
    lista: LazyListState,
    alFiltrar: (FiltroHallazgos) -> Unit,
    alAbrir: (HallazgoPuente) -> Unit,
    alRevisar: () -> Unit,
    iconoApp: @Composable (String?) -> Unit,
) {
    val porRevisar = conteoSuave(estado.conteoPorRevisar)
    val informativos = conteoSuave(estado.conteoInformativos)
    val reconocidos = conteoSuave(estado.conteoReconocidos)
    val opciones = listOf(
        stringResource(R.string.filtro_por_revisar, porRevisar),
        stringResource(R.string.filtro_informativos, informativos),
        stringResource(R.string.filtro_reconocidos, reconocidos),
    )
    Row(Modifier.horizontalScroll(rememberScrollState())) {
        PastillasFiltro(opciones, estado.filtro.ordinal) { alFiltrar(FiltroHallazgos.entries[it]) }
    }
    if (estado.revisando) {
        Text(stringResource(R.string.revisando_hallazgos), color = ColorQhawak.textoSecundario)
    }
    val visibles = when (estado.filtro) {
        FiltroHallazgos.PorRevisar -> estado.porRevisar
        FiltroHallazgos.Informativos -> estado.informativos
        FiltroHallazgos.Reconocidos -> estado.reconocidos
    }
    LazyColumn(
        state = lista,
        modifier = Modifier.fillMaxSize(),
        verticalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
    ) {
        item(key = "revisar", contentType = "accion") {
            Text(
                stringResource(R.string.desliza_revisar),
                color = ColorQhawak.textoSecundario,
                modifier = Modifier
                    .fillMaxWidth()
                    .heightIn(min = MedidaQhawak.tactil)
                    .clickable(role = Role.Button, onClick = alRevisar)
                    .padding(vertical = MedidaQhawak.base),
            )
        }
        if (estado.filtro == FiltroHallazgos.PorRevisar) {
            if (estado.porRevisar.isEmpty()) {
                item(key = "vacio", contentType = "vacio") {
                    EstadoVacio(stringResource(R.string.vacio_por_revisar))
                }
            } else {
                item(key = "titulo-revisar", contentType = "titulo") {
                    Text(
                        pluralStringResource(R.plurals.seccion_por_revisar, estado.porRevisar.size, estado.porRevisar.size),
                        color = ColorQhawak.textoPrincipal,
                        style = MaterialTheme.typography.titleMedium,
                    )
                }
                items(estado.porRevisar, key = { it.id }, contentType = { "urgente" }) { hallazgo ->
                    TarjetaEstado(
                        hallazgo.titulo,
                        hallazgo.detalle.lineSequence().last(),
                        if (hallazgo.gravedad == "alta") TonoTarjeta.Urgente else TonoTarjeta.Neutra,
                        modifier = Modifier.animateItem(),
                        icono = { iconoApp(hallazgo.paquete) },
                        alPulsar = { alAbrir(hallazgo) },
                    )
                }
            }
            if (estado.informativos.isNotEmpty()) {
                item(key = "titulo-info", contentType = "titulo") {
                    Text(
                        stringResource(R.string.seccion_informativos, estado.informativos.size),
                        color = ColorQhawak.textoPrincipal,
                        style = MaterialTheme.typography.titleMedium,
                    )
                }
                item(key = "grupo-info", contentType = "grupo") {
                    GrupoFilas {
                        estado.informativos.forEach { hallazgo ->
                            FilaHallazgo(hallazgo, alAbrir, iconoApp)
                        }
                    }
                }
            }
        } else if (visibles.isEmpty()) {
            item(key = "vacio-filtro", contentType = "vacio") {
                EstadoVacio(
                    stringResource(
                        if (estado.filtro == FiltroHallazgos.Informativos) {
                            R.string.vacio_informativos
                        } else {
                            R.string.vacio_reconocidos
                        },
                    ),
                )
            }
        } else {
            items(visibles, key = { it.id }, contentType = { "fila" }) { hallazgo ->
                GrupoFilas(Modifier.animateItem()) { FilaHallazgo(hallazgo, alAbrir, iconoApp) }
            }
        }
    }
}

@Composable
private fun FilaHallazgo(
    hallazgo: HallazgoPuente,
    alAbrir: (HallazgoPuente) -> Unit,
    iconoApp: @Composable (String?) -> Unit,
) {
    Row(
        Modifier
            .fillMaxWidth()
            .heightIn(min = MedidaQhawak.tactil)
            .clickable(role = Role.Button) { alAbrir(hallazgo) }
            .padding(MedidaQhawak.relleno),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
    ) {
        iconoApp(hallazgo.paquete)
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.Center) {
            Text(hallazgo.titulo, color = ColorQhawak.textoPrincipal)
            Text(hallazgo.detalle.lineSequence().last(), color = ColorQhawak.textoSecundario)
        }
    }
}

@Composable
fun IconoGenericoApp() {
    IconoLinea(IconoQhawak.Apps, ColorQhawak.informacion)
}
