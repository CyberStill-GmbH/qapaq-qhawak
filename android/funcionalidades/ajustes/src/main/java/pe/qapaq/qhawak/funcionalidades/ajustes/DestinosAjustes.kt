package pe.qapaq.qhawak.funcionalidades.ajustes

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
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import pe.qapaq.qhawak.core.diseno.BarraSuperior
import pe.qapaq.qhawak.core.diseno.ColorQhawak
import pe.qapaq.qhawak.core.diseno.EstadoError
import pe.qapaq.qhawak.core.diseno.EstadoVacio
import pe.qapaq.qhawak.core.diseno.MedidaQhawak
import pe.qapaq.qhawak.core.puente.HallazgoPuente

@Composable
fun AjustesAvisosPantalla(alVolver: () -> Unit) {
    TextoAjuste(stringResource(R.string.fila_avisos), stringResource(R.string.ajustes_avisos_cuerpo), alVolver)
}

@Composable
fun PrivacidadPantalla(alVolver: () -> Unit) {
    TextoAjuste(stringResource(R.string.fila_privacidad), stringResource(R.string.privacidad_cuerpo), alVolver)
}

@Composable
fun AcercaDePantalla(version: String, alVolver: () -> Unit) {
    Column(
        Modifier.fillMaxSize().background(ColorQhawak.fondo).padding(MedidaQhawak.margen).verticalScroll(rememberScrollState()),
        verticalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
    ) {
        BarraSuperior(stringResource(R.string.fila_acerca), alVolver)
        Text(stringResource(R.string.acerca_version, version), color = ColorQhawak.textoPrincipal)
        Text(stringResource(R.string.acerca_licencias), color = ColorQhawak.textoPrincipal)
        Text(stringResource(R.string.acerca_licencias_cuerpo), color = ColorQhawak.textoSecundario)
        Text(stringResource(R.string.acerca_soporte), color = ColorQhawak.textoSecundario)
    }
}

@Composable
fun AppsReconocidasPantalla(
    hallazgos: List<HallazgoPuente>,
    cargando: Boolean,
    nuncaRevisado: Boolean,
    error: String?,
    alVolver: () -> Unit,
    alAbrir: (HallazgoPuente) -> Unit,
    alReintentar: () -> Unit,
) {
    Column(
        Modifier.fillMaxSize().background(ColorQhawak.fondo).padding(MedidaQhawak.margen),
        verticalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
    ) {
        BarraSuperior(stringResource(R.string.fila_reconocidas), alVolver)
        when {
            cargando -> Unit
            error != null && hallazgos.isEmpty() -> EstadoError(error, stringResource(R.string.reintentar), alReintentar)
            nuncaRevisado -> EstadoVacio(stringResource(R.string.nunca_revisado_ajustes))
            hallazgos.isEmpty() -> EstadoVacio(stringResource(R.string.reconocidas_vacio))
            else -> LazyColumn(verticalArrangement = Arrangement.spacedBy(MedidaQhawak.base)) {
                items(hallazgos, key = { it.id }, contentType = { "reconocida" }) { hallazgo ->
                    Row(
                        Modifier
                            .fillMaxWidth()
                            .heightIn(min = MedidaQhawak.tactil)
                            .clickable(role = Role.Button) { alAbrir(hallazgo) }
                            .padding(vertical = MedidaQhawak.base),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Column {
                            Text(hallazgo.titulo, color = ColorQhawak.textoPrincipal)
                            Text(hallazgo.detalle.lineSequence().last(), color = ColorQhawak.textoSecundario)
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun TextoAjuste(titulo: String, cuerpo: String, alVolver: () -> Unit) {
    Column(
        Modifier.fillMaxSize().background(ColorQhawak.fondo).padding(MedidaQhawak.margen).verticalScroll(rememberScrollState()),
        verticalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
    ) {
        BarraSuperior(titulo, alVolver)
        Text(cuerpo, color = ColorQhawak.textoSecundario)
    }
}
