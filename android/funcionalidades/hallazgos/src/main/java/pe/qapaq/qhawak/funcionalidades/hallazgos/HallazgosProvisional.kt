package pe.qapaq.qhawak.funcionalidades.hallazgos

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import pe.qapaq.qhawak.core.diseno.ColorQhawak
import pe.qapaq.qhawak.core.diseno.MedidaQhawak

@Composable
fun HallazgosProvisionalPantalla() {
    Column(Modifier.fillMaxSize().background(ColorQhawak.fondo).padding(MedidaQhawak.margen)) {
        Text(stringResource(R.string.titulo_hallazgos), color = ColorQhawak.textoPrincipal)
        Text(stringResource(R.string.provisional_hallazgos), color = ColorQhawak.textoSecundario)
    }
}
