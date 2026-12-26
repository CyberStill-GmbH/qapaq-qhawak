package pe.qapaq.qhawak.funcionalidades.inicio

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import pe.qapaq.qhawak.core.diseno.BotonPrincipal
import pe.qapaq.qhawak.core.diseno.ColorQhawak
import pe.qapaq.qhawak.core.diseno.EstadoCargando
import pe.qapaq.qhawak.core.diseno.EstadoError
import pe.qapaq.qhawak.core.diseno.LogoFinancieraDecorativo
import pe.qapaq.qhawak.core.diseno.MedidaQhawak
import pe.qapaq.qhawak.core.diseno.TarjetaEstado
import pe.qapaq.qhawak.core.diseno.TonoTarjeta
import pe.qapaq.qhawak.core.puente.ResumenPuente

data class InicioEstado(
    val cargando: Boolean = false,
    val error: String? = null,
    val resumen: ResumenPuente? = null,
    val sesionDesarrollo: Boolean = false,
)

@Composable
fun InicioProvisionalPantalla(
    estado: InicioEstado,
    alRevisar: () -> Unit,
) {
    Column(
        Modifier.fillMaxSize().background(ColorQhawak.fondo).verticalScroll(rememberScrollState())
            .padding(MedidaQhawak.margen),
        verticalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
    ) {
        Text(stringResource(R.string.marca_qhawak), color = ColorQhawak.textoPrincipal)
        Text(stringResource(R.string.marca_subtitulo), color = ColorQhawak.textoSecundario)
        LogoFinancieraDecorativo(Modifier.height(MedidaQhawak.logoFinancieraAlto))
        if (estado.sesionDesarrollo) {
            Text(stringResource(R.string.sesion_desarrollo), color = ColorQhawak.advertencia)
        }
        when {
            estado.cargando -> EstadoCargando(stringResource(R.string.revisando))
            estado.error != null -> EstadoError(estado.error, stringResource(R.string.reintentar), alRevisar)
            estado.resumen == null -> TarjetaEstado(
                stringResource(R.string.nunca_revisado),
                stringResource(R.string.nunca_revisado_detalle),
                TonoTarjeta.Neutra,
            )
            else -> {
                val r = estado.resumen
                val tono = if (r.hallazgosUrgentes > 0u) TonoTarjeta.Urgente else TonoTarjeta.Correcta
                val titulo = if (r.hallazgosUrgentes > 0u) {
                    stringResource(R.string.urgentes, r.hallazgosUrgentes.toInt())
                } else {
                    stringResource(R.string.sin_urgentes)
                }
                TarjetaEstado(titulo, stringResource(R.string.resumen_alcance), tono)
                Text(
                    stringResource(
                        R.string.conteos,
                        r.hallazgosPorRevisar.toInt(),
                        r.reconocidos.toInt(),
                    ),
                    color = ColorQhawak.textoSecundario,
                )
            }
        }
        BotonPrincipal(stringResource(R.string.revisar_ahora), alPulsar = alRevisar)
        Text(stringResource(R.string.provisional_inicio), color = ColorQhawak.textoSecundario)
    }
}
