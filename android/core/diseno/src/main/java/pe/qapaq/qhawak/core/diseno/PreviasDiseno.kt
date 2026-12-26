package pe.qapaq.qhawak.core.diseno

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.tooling.preview.Preview

@Preview(name = "Botones", widthDp = 360, heightDp = 640)
@Composable
fun PreviaBotones() {
    TemaQhawak {
        Column(
            Modifier.background(ColorQhawak.fondo).padding(MedidaQhawak.margen),
            verticalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
        ) {
            BotonPrincipal("Revisar ahora") {}
            BotonContorno("Volver a comprobar") {}
            BotonClaro("Pedir ayuda ahora") {}
            BotonPeligroContorno("Desvincular de la organización") {}
        }
    }
}

@Preview(name = "Tarjetas", widthDp = 360)
@Composable
fun PreviaTarjetas() {
    TemaQhawak {
        Column(
            Modifier.background(ColorQhawak.fondo).padding(MedidaQhawak.margen),
            verticalArrangement = Arrangement.spacedBy(MedidaQhawak.entreTarjetas),
        ) {
            TarjetaEstado("1 hallazgo urgente", "Requiere tu atención", TonoTarjeta.Urgente)
            TarjetaEstado("Sin hallazgos urgentes", "Según lo que se pudo revisar", TonoTarjeta.Correcta)
            TarjetaMetrica("7", "Apps con accesos sensibles")
            AvisoInformativo("Cuando termines, vuelve a Qhawak y realiza una nueva comprobación.")
        }
    }
}
