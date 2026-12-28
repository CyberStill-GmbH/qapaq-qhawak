package pe.qapaq.qhawak.funcionalidades.inicio

import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import pe.qapaq.qhawak.core.diseno.ColorQhawak

@Composable
internal fun AvisoDesarrollo() {
    val paquete = LocalContext.current.packageName
    if (paquete.endsWith(".gestionada")) {
        Text(
            stringResource(R.string.sesion_desarrollo),
            color = ColorQhawak.advertencia,
            style = androidx.compose.material3.MaterialTheme.typography.labelSmall,
        )
    }
}
