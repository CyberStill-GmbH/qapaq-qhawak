package pe.qapaq.qhawak.funcionalidades.ajustes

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
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import pe.qapaq.qhawak.core.diseno.ColorQhawak
import pe.qapaq.qhawak.core.diseno.FilaInterruptor
import pe.qapaq.qhawak.core.diseno.FilaNavegable
import pe.qapaq.qhawak.core.diseno.GrupoFilas
import pe.qapaq.qhawak.core.diseno.IconoLinea
import pe.qapaq.qhawak.core.diseno.IconoQhawak
import pe.qapaq.qhawak.core.diseno.MedidaQhawak

@Composable
fun AjustesPantalla(
    estado: AjustesEstado,
    alCambiarVigilancia: (Boolean) -> Unit,
    alConfirmarVigilancia: () -> Unit,
    alCancelarVigilancia: () -> Unit,
    alAbrirAvisos: () -> Unit,
    alAbrirFilaAvisos: () -> Unit,
    alAbrirReconocidas: () -> Unit,
    alAbrirPrivacidad: () -> Unit,
    alAbrirAcerca: () -> Unit,
) {
    Column(
        Modifier
            .fillMaxSize()
            .background(ColorQhawak.fondo)
            .verticalScroll(rememberScrollState())
            .padding(MedidaQhawak.margen),
        verticalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
    ) {
        EncabezadoAjustes(alAbrirAvisos)
        GrupoFilas {
            FilaInterruptor(
                stringResource(R.string.vigilancia_titulo),
                stringResource(R.string.vigilancia_detalle),
                estado.vigilanciaActiva,
                alCambiarVigilancia,
            )
        }
        if (estado.limitadaPorBateria) {
            Text(stringResource(R.string.vigilancia_bateria), color = ColorQhawak.textoSecundario)
        }
        if (estado.avisosSinPermiso) {
            Text(stringResource(R.string.vigilancia_sin_avisos), color = ColorQhawak.textoSecundario)
        }
        TarjetaAjuste(IconoQhawak.Campana, R.string.fila_avisos, R.string.fila_avisos_detalle, alAbrirFilaAvisos)
        TarjetaAjuste(IconoQhawak.Escudo, R.string.fila_reconocidas, R.string.fila_reconocidas_detalle, alAbrirReconocidas)
        TarjetaAjuste(IconoQhawak.Advertencia, R.string.fila_privacidad, R.string.fila_privacidad_detalle, alAbrirPrivacidad)
        TarjetaAjuste(IconoQhawak.Ajustes, R.string.fila_acerca, R.string.fila_acerca_detalle, alAbrirAcerca)
    }
    if (estado.pedirConfirmacion) {
        AlertDialog(
            onDismissRequest = alCancelarVigilancia,
            title = { Text(stringResource(R.string.vigilancia_titulo)) },
            text = { Text(stringResource(R.string.vigilancia_explicacion)) },
            confirmButton = {
                TextButton(onClick = alConfirmarVigilancia) { Text(stringResource(R.string.activar)) }
            },
            dismissButton = {
                TextButton(onClick = alCancelarVigilancia) { Text(stringResource(R.string.cancelar)) }
            },
        )
    }
}

@Composable
private fun EncabezadoAjustes(alAbrirAvisos: () -> Unit) {
    val avisos = stringResource(R.string.avisos)
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        Text(
            stringResource(R.string.titulo_ajustes),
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
private fun TarjetaAjuste(icono: IconoQhawak, titulo: Int, detalle: Int, alPulsar: () -> Unit) {
    GrupoFilas {
        FilaNavegable(
            titulo = stringResource(titulo),
            detalle = stringResource(detalle),
            alPulsar = alPulsar,
            icono = { IconoLinea(icono, ColorQhawak.informacion) },
        )
    }
}
