package pe.qapaq.qhawak.funcionalidades.accesos

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import pe.qapaq.qhawak.core.diseno.BarraSuperior
import pe.qapaq.qhawak.core.diseno.CampoTexto
import pe.qapaq.qhawak.core.diseno.ColorQhawak
import pe.qapaq.qhawak.core.diseno.EstadoError
import pe.qapaq.qhawak.core.diseno.EstadoVacio
import pe.qapaq.qhawak.core.diseno.EsqueletoTarjeta
import pe.qapaq.qhawak.core.diseno.IconoLinea
import pe.qapaq.qhawak.core.diseno.IconoQhawak
import pe.qapaq.qhawak.core.diseno.MedidaQhawak
import pe.qapaq.qhawak.core.diseno.esperaSuperaEsqueleto
import pe.qapaq.qhawak.core.puente.HallazgoPuente

@Composable
fun ListaCategoriaPantalla(
    estado: ListaCategoriaEstado,
    alVolver: () -> Unit,
    alBuscar: (String) -> Unit,
    alAbrir: (HallazgoPuente) -> Unit,
    alReintentar: () -> Unit,
    iconoApp: @Composable (String?) -> Unit = { IconoLinea(IconoQhawak.Apps, ColorQhawak.informacion) },
) {
    val esqueleto = esperaSuperaEsqueleto(estado.cargando && estado.apps.isEmpty())
    Column(
        Modifier.fillMaxSize().background(ColorQhawak.fondo).padding(MedidaQhawak.margen),
        verticalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
    ) {
        BarraSuperior(nombreCategoria(estado.categoria), alVolver)
        when {
            estado.cargando && esqueleto -> EsqueletoTarjeta()
            estado.cargando -> Unit
            estado.error != null && estado.apps.isEmpty() -> {
                EstadoError(estado.error, stringResource(R.string.reintentar), alReintentar)
            }
            else -> {
                CampoTexto(estado.busqueda, stringResource(R.string.buscar_apps), alBuscar)
                Text(stringResource(R.string.origen_oculto), color = ColorQhawak.textoSecundario)
                if (estado.visibles.isEmpty()) {
                    EstadoVacio(
                        stringResource(
                            if (estado.busqueda.isBlank()) R.string.vacio_categoria else R.string.vacio_busqueda,
                        ),
                    )
                } else {
                    LazyColumn(Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(MedidaQhawak.base)) {
                        items(estado.visibles, key = { it.id }, contentType = { "app" }) { hallazgo ->
                            Row(
                                Modifier
                                    .fillMaxWidth()
                                    .heightIn(min = MedidaQhawak.tactil)
                                    .clickable(role = Role.Button) { alAbrir(hallazgo) }
                                    .padding(vertical = MedidaQhawak.base),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
                            ) {
                                iconoApp(hallazgo.paquete)
                                Column(Modifier.weight(1f)) {
                                    Text(hallazgo.nombreApp ?: hallazgo.titulo, color = ColorQhawak.textoPrincipal)
                                    Text(stringResource(R.string.acceso_activo), color = ColorQhawak.textoSecundario)
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
