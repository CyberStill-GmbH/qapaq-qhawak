package pe.qapaq.qhawak.funcionalidades.inicio

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import pe.qapaq.qhawak.core.diseno.BotonContorno
import pe.qapaq.qhawak.core.diseno.ColorQhawak
import pe.qapaq.qhawak.core.diseno.IconoLinea
import pe.qapaq.qhawak.core.diseno.IconoQhawak
import pe.qapaq.qhawak.core.diseno.MedidaQhawak

@Composable
fun PrimeraRevisionPantalla(etapa: EtapaCarga?, alCancelar: () -> Unit) {
    Column(
        Modifier
            .fillMaxSize()
            .background(ColorQhawak.fondo)
            .padding(MedidaQhawak.margen),
        verticalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas, Alignment.CenterVertically),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        IconoLinea(IconoQhawak.Escudo, ColorQhawak.primario)
        Text(
            stringResource(R.string.primera_revision_titulo),
            color = ColorQhawak.textoPrincipal,
            style = MaterialTheme.typography.headlineSmall,
        )
        Text(
            textoEtapa(etapa),
            color = ColorQhawak.textoSecundario,
            style = MaterialTheme.typography.bodyMedium,
        )
        BotonContorno(stringResource(R.string.cancelar_revision), alPulsar = alCancelar)
    }
}

@Composable
fun textoEtapa(etapa: EtapaCarga?): String = stringResource(
    when (etapa) {
        EtapaCarga.LeyendoApps -> R.string.etapa_leyendo
        EtapaCarga.Evaluando -> R.string.etapa_evaluando
        EtapaCarga.Guardando -> R.string.etapa_guardando
        null -> R.string.revisando
    },
)
