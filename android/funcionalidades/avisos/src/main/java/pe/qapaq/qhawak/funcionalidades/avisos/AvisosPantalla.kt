package pe.qapaq.qhawak.funcionalidades.avisos

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import pe.qapaq.qhawak.core.diseno.BarraSuperior
import pe.qapaq.qhawak.core.diseno.ColorQhawak
import pe.qapaq.qhawak.core.diseno.EstadoVacio
import pe.qapaq.qhawak.core.diseno.MedidaQhawak
import pe.qapaq.qhawak.core.diseno.PastillasFiltro

/** Contrato de un aviso. El núcleo todavía no entrega avisos. */
data class AvisoLocal(
    val id: String,
    val titulo: String,
    val instanteEpochMs: Long,
    val leido: Boolean,
)

enum class FiltroAvisos { Todos, NoLeidos, Leidos }

@Composable
fun AvisosPantalla(
    avisos: List<AvisoLocal>,
    filtro: FiltroAvisos,
    alFiltrar: (FiltroAvisos) -> Unit,
    alVolver: () -> Unit,
) {
    val visibles = avisos
        .filter {
            when (filtro) {
                FiltroAvisos.Todos -> true
                FiltroAvisos.NoLeidos -> !it.leido
                FiltroAvisos.Leidos -> it.leido
            }
        }
        .sortedByDescending { it.instanteEpochMs }
    Column(
        Modifier.fillMaxSize().background(ColorQhawak.fondo).padding(MedidaQhawak.margen),
        verticalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
    ) {
        BarraSuperior(stringResource(R.string.titulo_avisos), alVolver)
        PastillasFiltro(
            listOf(
                stringResource(R.string.filtro_todos),
                stringResource(R.string.filtro_no_leidos),
                stringResource(R.string.filtro_leidos),
            ),
            filtro.ordinal,
        ) { alFiltrar(FiltroAvisos.entries[it]) }
        if (visibles.isEmpty()) {
            EstadoVacio(
                stringResource(
                    when (filtro) {
                        FiltroAvisos.Todos -> R.string.vacio_avisos
                        FiltroAvisos.NoLeidos -> R.string.vacio_no_leidos
                        FiltroAvisos.Leidos -> R.string.vacio_leidos
                    },
                ),
            )
        } else {
            LazyColumn(verticalArrangement = Arrangement.spacedBy(MedidaQhawak.base)) {
                items(visibles, key = { it.id }, contentType = { "aviso" }) { aviso ->
                    Text(aviso.titulo, color = ColorQhawak.textoPrincipal)
                }
            }
        }
    }
}
