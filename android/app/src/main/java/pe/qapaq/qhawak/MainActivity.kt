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
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.navigation.NavController
import androidx.navigation.NavType
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.currentBackStackEntryAsState
import androidx.navigation.compose.rememberNavController
import androidx.navigation.navArgument
import pe.qapaq.qhawak.adaptadores.almacenamiento.PreferenciasLocales
import pe.qapaq.qhawak.adaptadores.almacenamiento.RepositorioRevisionLocal
import pe.qapaq.qhawak.adaptadores.sistema.RecolectorObservacion
import pe.qapaq.qhawak.core.diseno.BarraNavegacion
import pe.qapaq.qhawak.core.diseno.ColorQhawak
import pe.qapaq.qhawak.core.diseno.PantallaProvisional
import pe.qapaq.qhawak.core.diseno.TemaQhawak
import pe.qapaq.qhawak.core.navegacion.PoliticaVentanaSegura
import pe.qapaq.qhawak.core.navegacion.Rutas
import pe.qapaq.qhawak.funcionalidades.accesos.AccesosProvisionalPantalla
import pe.qapaq.qhawak.funcionalidades.ajustes.AjustesProvisionalPantalla
import pe.qapaq.qhawak.funcionalidades.hallazgos.HallazgosProvisionalPantalla
import pe.qapaq.qhawak.funcionalidades.inicio.AccionesInicio
import pe.qapaq.qhawak.funcionalidades.inicio.InicioPantalla
import pe.qapaq.qhawak.funcionalidades.inicio.InicioViewModel
import pe.qapaq.qhawak.funcionalidades.inicio.unSoloUrgente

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
                val pestanas = listOf(
                    stringResource(R.string.pestana_inicio),
                    stringResource(R.string.pestana_hallazgos),
                    stringResource(R.string.pestana_accesos),
                    stringResource(R.string.pestana_ajustes),
                )
                val indice = Rutas.pestanas.indexOf(ruta).coerceAtLeast(0)
                val enPestana = Rutas.pestanas.contains(ruta)
                val avisos = stringResource(R.string.destino_avisos)
                val detalle = stringResource(R.string.destino_detalle)
                val porRevisar = stringResource(R.string.destino_por_revisar)
                val reconocidos = stringResource(R.string.destino_reconocidos)
                Scaffold(
                    containerColor = ColorQhawak.fondo,
                    bottomBar = {
                        if (enPestana) {
                            BarraNavegacion(
                                pestanas = pestanas,
                                activa = indice,
                                alElegir = { i ->
                                    nav.navigate(Rutas.pestanas[i]) {
                                        popUpTo(Rutas.INICIO) { saveState = true }
                                        launchSingleTop = true
                                        restoreState = true
                                    }
                                },
                            )
                        }
                    },
                ) { relleno ->
                    NavHost(nav, startDestination = Rutas.INICIO, Modifier.padding(relleno)) {
                        composable(Rutas.INICIO) {
                            val vm: InicioViewModel = viewModel(
                                factory = InicioFactory(recolector, revision, BuildConfig.DEBUG && BuildConfig.FLAVOR == "gestionada"),
                            )
                            val estado by vm.estado.collectAsState()
                            InicioPantalla(
                                estado,
                                AccionesInicio(
                                    alRevisar = vm::revisar,
                                    alAbrirUrgente = {
                                        if (estado.unSoloUrgente()) {
                                            nav.navigate(Rutas.provisional(detalle))
                                        } else {
                                            nav.navigate(Rutas.HALLAZGOS)
                                        }
                                    },
                                    alAbrirAccesos = {
                                        nav.navigate(Rutas.ACCESOS) {
                                            popUpTo(Rutas.INICIO) { saveState = true }
                                            launchSingleTop = true
                                            restoreState = true
                                        }
                                    },
                                    alAbrirPorRevisar = { nav.navigate(Rutas.provisional(porRevisar)) },
                                    alAbrirReconocidos = { nav.navigate(Rutas.provisional(reconocidos)) },
                                    alAbrirAvisos = { nav.navigate(Rutas.provisional(avisos)) },
                                ),
                            )
                        }
                        composable(Rutas.HALLAZGOS) { HallazgosProvisionalPantalla() }
                        composable(Rutas.ACCESOS) { AccesosProvisionalPantalla() }
                        composable(Rutas.AJUSTES) { AjustesProvisionalPantalla() }
                        composable(
                            Rutas.PROVISIONAL,
                            arguments = listOf(navArgument("titulo") { type = NavType.StringType }),
                        ) { entradaProvisional ->
                            val titulo = entradaProvisional.arguments?.getString("titulo").orEmpty()
                            PantallaProvisional(titulo) { nav.popBackStack() }
                        }
                    }
                }
            }
        }
    }
}
