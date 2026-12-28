package pe.qapaq.qhawak.funcionalidades.inicio

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import pe.qapaq.qhawak.core.diseno.BotonPrincipal
import pe.qapaq.qhawak.core.diseno.ColorQhawak
import pe.qapaq.qhawak.core.diseno.IconoLinea
import pe.qapaq.qhawak.core.diseno.IconoQhawak
import pe.qapaq.qhawak.core.diseno.LogoFinancieraDecorativo
import pe.qapaq.qhawak.core.diseno.MedidaQhawak
import pe.qapaq.qhawak.core.diseno.TarjetaEstado
import pe.qapaq.qhawak.core.diseno.TarjetaMetrica
import pe.qapaq.qhawak.core.diseno.TonoTarjeta
import pe.qapaq.qhawak.core.puente.ResumenPuente
import java.time.ZoneId
import java.util.Locale

data class AccionesInicio(
    val alRevisar: () -> Unit = {},
    val alAbrirUrgente: () -> Unit = {},
    val alAbrirAccesos: () -> Unit = {},
    val alAbrirPorRevisar: () -> Unit = {},
    val alAbrirReconocidos: () -> Unit = {},
    val alAbrirAvisos: () -> Unit = {},
)

@Composable
fun InicioPantalla(
    estado: InicioEstado,
    acciones: AccionesInicio,
    ahoraEpochMs: Long = System.currentTimeMillis(),
    zona: ZoneId = ZoneId.systemDefault(),
    locale: Locale = Locale.getDefault(),
) {
    val apilar = LocalConfiguration.current.fontScale >= 1.5f
    Column(
        Modifier
            .fillMaxSize()
            .background(ColorQhawak.fondo)
            .verticalScroll(rememberScrollState())
            .padding(horizontal = MedidaQhawak.margen, vertical = MedidaQhawak.entreTarjetas),
        verticalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
    ) {
        EncabezadoInicio(acciones.alAbrirAvisos)
        LogoFinancieraDecorativo(Modifier.height(MedidaQhawak.logoFinancieraAlto))
        CuerpoInicio(estado, acciones, ahoraEpochMs, zona, locale)
        Metricas(estado.resumen, apilar, acciones)
        if (estado.cargando && estado.resumen != null) {
            Text(
                textoEtapa(estado.etapa),
                color = ColorQhawak.textoSecundario,
                style = MaterialTheme.typography.bodyMedium,
            )
        }
        BotonPrincipal(
            texto = if (estado.cargando) stringResource(R.string.revisando) else stringResource(R.string.revisar_ahora),
            habilitado = !estado.cargando,
            alPulsar = acciones.alRevisar,
        )
    }
}

@Composable
private fun EncabezadoInicio(alAbrirAvisos: () -> Unit) {
    val avisos = stringResource(R.string.avisos)
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        IconoLinea(IconoQhawak.Escudo, ColorQhawak.primario, Modifier.padding(end = MedidaQhawak.entreTarjetas))
        Column(Modifier.weight(1f)) {
            Text(stringResource(R.string.marca_qhawak), color = ColorQhawak.textoPrincipal, style = MaterialTheme.typography.titleMedium)
            Text(stringResource(R.string.marca_subtitulo), color = ColorQhawak.textoSecundario, style = MaterialTheme.typography.bodyMedium)
            AvisoDesarrollo()
        }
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
private fun CuerpoInicio(
    estado: InicioEstado,
    acciones: AccionesInicio,
    ahoraEpochMs: Long,
    zona: ZoneId,
    locale: Locale,
) {
    if (estado.error != null) {
        TarjetaEstado(
            stringResource(R.string.error_revision),
            stringResource(R.string.reintentar),
            TonoTarjeta.Urgente,
            alPulsar = acciones.alRevisar,
        )
    }
    val resumen = estado.resumen
    when {
        resumen == null && estado.cargando -> TarjetaEstado(
            stringResource(R.string.revisando),
            stringResource(R.string.nunca_revisado_detalle),
            TonoTarjeta.Neutra,
        )
        resumen == null -> TarjetaEstado(
            stringResource(R.string.nunca_revisado),
            stringResource(R.string.nunca_revisado_detalle),
            TonoTarjeta.Neutra,
        )
        else -> {
            if (resumen.hallazgosUrgentes > 0u) {
                val cantidad = resumen.hallazgosUrgentes.toInt()
                TarjetaEstado(
                    pluralStringResource(R.plurals.urgentes, cantidad, cantidad),
                    stringResource(R.string.urgente_detalle),
                    TonoTarjeta.Urgente,
                    modifier = Modifier.testTag("tarjeta-urgente"),
                    icono = { IconoLinea(IconoQhawak.Triangulo, ColorQhawak.peligro) },
                    alPulsar = acciones.alAbrirUrgente,
                )
            } else if (resumen.incompleta) {
                TarjetaEstado(
                    stringResource(R.string.revision_incompleta),
                    stringResource(R.string.revision_incompleta_detalle),
                    TonoTarjeta.Neutra,
                )
            } else {
                TarjetaEstado(
                    stringResource(R.string.sin_urgentes),
                    stringResource(R.string.sin_urgentes_detalle),
                    TonoTarjeta.Correcta,
                    icono = { IconoLinea(IconoQhawak.Escudo, ColorQhawak.primario) },
                )
            }
            if (resumen.incompleta && resumen.hallazgosUrgentes > 0u) {
                TarjetaEstado(
                    stringResource(R.string.revision_incompleta),
                    stringResource(R.string.revision_incompleta_detalle),
                    TonoTarjeta.Neutra,
                )
            }
            UltimaRevision(resumen, ahoraEpochMs, zona, locale)
        }
    }
}

@Composable
private fun UltimaRevision(resumen: ResumenPuente, ahoraEpochMs: Long, zona: ZoneId, locale: Locale) {
    TarjetaEstado(
        stringResource(R.string.ultima_revision),
        formatearUltimaRevision(
            resumen.instanteEpochMs,
            ahoraEpochMs,
            zona,
            locale,
            stringResource(R.string.fecha_hoy),
            stringResource(R.string.fecha_ayer),
        ),
        TonoTarjeta.Neutra,
        icono = { IconoLinea(IconoQhawak.Reloj, ColorQhawak.textoSecundario) },
    )
}

@Composable
private fun Metricas(resumen: ResumenPuente?, apilar: Boolean, acciones: AccionesInicio) {
    val desconocido = stringResource(R.string.no_comprobable)
    fun valor(numero: UInt?): String = when {
        resumen == null -> desconocido
        resumen.incompleta && (numero ?: 0u) == 0u -> desconocido
        else -> (numero ?: 0u).toString()
    }
    val apps = valor(resumen?.appsConAccesosSensibles)
    val porRevisar = valor(resumen?.hallazgosPorRevisar)
    val reconocidos = valor(resumen?.reconocidos)
    val parcial = stringResource(R.string.conteo_parcial)
    val notaApps = if (conteoAccesosParcial(resumen)) parcial else null
    if (apilar) {
        Column(verticalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas)) {
            Metrica(apps, stringResource(R.string.apps_accesos), ColorQhawak.primario, IconoQhawak.Apps, Modifier.fillMaxWidth(), acciones.alAbrirAccesos, notaApps)
            Metrica(porRevisar, stringResource(R.string.por_revisar), ColorQhawak.advertencia, IconoQhawak.Advertencia, Modifier.fillMaxWidth(), acciones.alAbrirPorRevisar)
            Metrica(reconocidos, stringResource(R.string.reconocidos), ColorQhawak.primario, IconoQhawak.Escudo, Modifier.fillMaxWidth(), acciones.alAbrirReconocidos)
        }
    } else {
        Row(
            Modifier.height(IntrinsicSize.Min),
            horizontalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
        ) {
            MetricaFila(apps, stringResource(R.string.apps_accesos), ColorQhawak.primario, IconoQhawak.Apps, acciones.alAbrirAccesos, notaApps)
            MetricaFila(porRevisar, stringResource(R.string.por_revisar), ColorQhawak.advertencia, IconoQhawak.Advertencia, acciones.alAbrirPorRevisar)
            MetricaFila(reconocidos, stringResource(R.string.reconocidos), ColorQhawak.primario, IconoQhawak.Escudo, acciones.alAbrirReconocidos)
        }
    }
}

private val categoriasP07 = setOf(
    "camara",
    "microfono",
    "ubicacion",
    "superposicion",
    "notificaciones",
    "accesibilidad",
    "administracion",
)

internal fun conteoAccesosParcial(resumen: ResumenPuente?): Boolean {
    val comprobadas = resumen?.categoriasAccesosComprobadas ?: return true
    return !comprobadas.containsAll(categoriasP07)
}

@Composable
private fun RowScope.MetricaFila(
    valor: String,
    etiqueta: String,
    color: androidx.compose.ui.graphics.Color,
    icono: IconoQhawak,
    alPulsar: () -> Unit,
    nota: String? = null,
) {
    Metrica(valor, etiqueta, color, icono, Modifier.weight(1f).fillMaxHeight(), alPulsar, nota)
}

@Composable
private fun Metrica(
    valor: String,
    etiqueta: String,
    color: androidx.compose.ui.graphics.Color,
    icono: IconoQhawak,
    modifier: Modifier,
    alPulsar: () -> Unit,
    nota: String? = null,
) {
    TarjetaMetrica(
        valor,
        etiqueta,
        modifier,
        color,
        { IconoLinea(icono, color) },
        alPulsar,
        nota,
    )
}
