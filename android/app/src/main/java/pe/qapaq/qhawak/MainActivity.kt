package pe.qapaq.qhawak

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Scaffold
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.navigation.NavController
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.currentBackStackEntryAsState
import androidx.navigation.compose.rememberNavController
import pe.qapaq.qhawak.adaptadores.almacenamiento.PreferenciasLocales
import pe.qapaq.qhawak.adaptadores.almacenamiento.RepositorioRevisionLocal
import pe.qapaq.qhawak.adaptadores.sistema.RecolectorObservacion
import pe.qapaq.qhawak.core.diseno.BarraNavegacion
import pe.qapaq.qhawak.core.diseno.ColorQhawak
import pe.qapaq.qhawak.core.diseno.TemaQhawak
import pe.qapaq.qhawak.core.navegacion.PoliticaVentanaSegura
import pe.qapaq.qhawak.core.navegacion.Rutas
import pe.qapaq.qhawak.funcionalidades.accesos.AccesosProvisionalPantalla
import pe.qapaq.qhawak.funcionalidades.ajustes.AjustesProvisionalPantalla
import pe.qapaq.qhawak.funcionalidades.hallazgos.HallazgosProvisionalPantalla
import pe.qapaq.qhawak.funcionalidades.inicio.InicioProvisionalPantalla
import pe.qapaq.qhawak.funcionalidades.inicio.InicioViewModel

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.aplicarVentanaSegura(PoliticaVentanaSegura.requiere(Rutas.INICIO))
        window.decorView.filterTouchesWhenObscured = true
        val recolector = RecolectorObservacion(applicationContext)
        val revision = RepositorioRevisionLocal(applicationContext)
        PreferenciasLocales(applicationContext)
        setContent {
            TemaQhawak {
                val nav = rememberNavController()
                val entrada by nav.currentBackStackEntryAsState()
                val ruta = entrada?.destination?.route ?: Rutas.INICIO
                DisposableEffect(nav) {
                    val listener = NavController.OnDestinationChangedListener { _, destination, _ ->
                        window.aplicarVentanaSegura(PoliticaVentanaSegura.requiere(destination.route))
                    }
                    nav.addOnDestinationChangedListener(listener)
                    onDispose { nav.removeOnDestinationChangedListener(listener) }
                }
                SideEffect {
                    window.aplicarVentanaSegura(PoliticaVentanaSegura.requiere(ruta))
                }
                val indice = Rutas.pestanas.indexOf(ruta).coerceAtLeast(0)
                Scaffold(
                    containerColor = ColorQhawak.fondo,
                    bottomBar = {
                        BarraNavegacion(
                            pestanas = listOf("Inicio", "Hallazgos", "Apps y accesos", "Ajustes"),
                            activa = indice,
                            alElegir = { i ->
                                nav.navigate(Rutas.pestanas[i]) {
                                    popUpTo(Rutas.INICIO) { saveState = true }
                                    launchSingleTop = true
                                    restoreState = true
                                }
                            },
                        )
                    },
                ) { relleno ->
                    NavHost(nav, startDestination = Rutas.INICIO, Modifier.padding(relleno)) {
                        composable(Rutas.INICIO) {
                            val vm: InicioViewModel = viewModel(
                                factory = InicioFactory(recolector, revision, BuildConfig.DEBUG && BuildConfig.FLAVOR == "gestionada"),
                            )
                            val estado by vm.estado.collectAsState()
                            InicioProvisionalPantalla(estado, vm::revisar)
                        }
                        composable(Rutas.HALLAZGOS) { HallazgosProvisionalPantalla() }
                        composable(Rutas.ACCESOS) { AccesosProvisionalPantalla() }
                        composable(Rutas.AJUSTES) { AjustesProvisionalPantalla() }
                    }
                }
            }
        }
    }
}
