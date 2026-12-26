package pe.qapaq.qhawak.core.diseno

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.material3.Typography

val Outfit = FontFamily(
    Font(R.font.outfit_regular, FontWeight.Normal),
    Font(R.font.outfit_medium, FontWeight.Medium),
    Font(R.font.outfit_semibold, FontWeight.SemiBold),
)

private val esquema = darkColorScheme(
    primary = ColorQhawak.primario,
    onPrimary = ColorQhawak.sobrePrimario,
    background = ColorQhawak.fondo,
    onBackground = ColorQhawak.textoPrincipal,
    surface = ColorQhawak.superficie,
    onSurface = ColorQhawak.textoPrincipal,
    error = ColorQhawak.peligro,
    outline = ColorQhawak.borde,
)

private val tipografia = Typography(
    displaySmall = TextStyle(fontFamily = Outfit, fontWeight = FontWeight.SemiBold, fontSize = TipoQhawak.portada),
    headlineSmall = TextStyle(fontFamily = Outfit, fontWeight = FontWeight.SemiBold, fontSize = TipoQhawak.pantalla),
    titleMedium = TextStyle(fontFamily = Outfit, fontWeight = FontWeight.SemiBold, fontSize = TipoQhawak.seccion),
    titleSmall = TextStyle(fontFamily = FontFamily.SansSerif, fontWeight = FontWeight.Medium, fontSize = TipoQhawak.fila),
    bodyMedium = TextStyle(fontFamily = FontFamily.SansSerif, fontWeight = FontWeight.Normal, fontSize = TipoQhawak.cuerpo),
    labelSmall = TextStyle(fontFamily = FontFamily.SansSerif, fontWeight = FontWeight.Normal, fontSize = TipoQhawak.etiqueta),
)

@Composable
fun TemaQhawak(contenido: @Composable () -> Unit) {
    MaterialTheme(colorScheme = esquema, typography = tipografia, content = contenido)
}
