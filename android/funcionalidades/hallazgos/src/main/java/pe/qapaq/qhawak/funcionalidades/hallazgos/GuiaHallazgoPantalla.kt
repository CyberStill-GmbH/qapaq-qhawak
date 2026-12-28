package pe.qapaq.qhawak.funcionalidades.hallazgos

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import pe.qapaq.qhawak.core.diseno.AvisoInformativo
import pe.qapaq.qhawak.core.diseno.BarraSuperior
import pe.qapaq.qhawak.core.diseno.BotonContorno
import pe.qapaq.qhawak.core.diseno.BotonPrincipal
import pe.qapaq.qhawak.core.diseno.ColorQhawak
import pe.qapaq.qhawak.core.diseno.EstadoError
import pe.qapaq.qhawak.core.diseno.EsqueletoTarjeta
import pe.qapaq.qhawak.core.diseno.IconoLinea
import pe.qapaq.qhawak.core.diseno.IconoQhawak
import pe.qapaq.qhawak.core.diseno.ListaPasos
import pe.qapaq.qhawak.core.diseno.MedidaQhawak
import pe.qapaq.qhawak.core.diseno.PestanasSubrayadas
import pe.qapaq.qhawak.core.diseno.esperaSuperaEsqueleto
import pe.qapaq.qhawak.core.puente.GuiaPuente

@Composable
fun GuiaHallazgoPantalla(
    guia: GuiaPuente?,
    cargando: Boolean,
    comprobando: Boolean,
    fabricante: Int,
    mensaje: String?,
    resultado: ResultadoComprobacion,
    error: String?,
    alVolver: () -> Unit,
    alElegirFabricante: (Int) -> Unit,
    alAbrirAjustes: () -> Unit,
    alVolverAComprobar: () -> Unit,
    alVolverAHallazgos: () -> Unit,
) {
    val esqueleto = esperaSuperaEsqueleto(cargando)
    Column(
        Modifier.fillMaxSize().background(ColorQhawak.fondo).verticalScroll(rememberScrollState()).padding(MedidaQhawak.margen),
        verticalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
    ) {
        BarraSuperior(stringResource(R.string.titulo_guia), alVolver)
        when {
            cargando && esqueleto -> EsqueletoTarjeta()
            cargando -> Unit
            error != null && guia == null -> EstadoError(error, stringResource(R.string.reintentar), alVolverAComprobar)
            guia != null -> {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
                ) {
                    IconoLinea(IconoQhawak.Escudo, ColorQhawak.primario)
                    Text(guia.titulo, color = ColorQhawak.textoPrincipal, style = MaterialTheme.typography.titleMedium)
                }
                PestanasSubrayadas(
                    listOf(
                        stringResource(R.string.pestana_android),
                        stringResource(R.string.pestana_samsung),
                        stringResource(R.string.pestana_xiaomi),
                    ),
                    fabricante,
                    alElegirFabricante,
                )
                if (guia.fabricanteSinVerificar) {
                    Text(stringResource(R.string.sin_verificar), color = ColorQhawak.textoSecundario)
                }
                ListaPasos(guia.pasos)
                BotonPrincipal(stringResource(R.string.abrir_ajustes), alPulsar = alAbrirAjustes)
                AvisoInformativo(stringResource(R.string.aviso_volver))
                BotonContorno(
                    if (comprobando) stringResource(R.string.comprobando) else stringResource(R.string.volver_a_comprobar),
                    habilitado = !comprobando,
                    alPulsar = alVolverAComprobar,
                )
                when (resultado) {
                    ResultadoComprobacion.Resuelto -> {
                        Text(stringResource(R.string.resuelto), color = ColorQhawak.primario)
                        BotonPrincipal(stringResource(R.string.volver_a_hallazgos), alPulsar = alVolverAHallazgos)
                    }
                    ResultadoComprobacion.SiguePresente -> {
                        Text(stringResource(R.string.sigue_presente), color = ColorQhawak.textoSecundario)
                    }
                    ResultadoComprobacion.Ninguno -> Unit
                }
                if (mensaje != null) {
                    Text(mensaje, color = ColorQhawak.textoSecundario)
                }
                if (error != null) {
                    Text(error, color = ColorQhawak.peligro)
                }
            }
        }
    }
}
