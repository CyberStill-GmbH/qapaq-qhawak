package pe.qapaq.qhawak

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Scaffold
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.core.splashscreen.SplashScreen.Companion.installSplashScreen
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
import pe.qapaq.qhawak.adaptadores.sistema.CacheIconosApp
import pe.qapaq.qhawak.adaptadores.sistema.RecolectorObservacion
import pe.qapaq.qhawak.adaptadores.sistema.intentDetalles
import pe.qapaq.qhawak.adaptadores.sistema.intentarAbrir
import pe.qapaq.qhawak.core.diseno.BarraNavegacion
import pe.qapaq.qhawak.core.diseno.ColorQhawak
import pe.qapaq.qhawak.core.diseno.PantallaProvisional
import pe.qapaq.qhawak.core.diseno.TemaQhawak
import pe.qapaq.qhawak.core.diseno.TransicionesQhawak
import pe.qapaq.qhawak.core.diseno.movimientoReducido
import pe.qapaq.qhawak.core.diseno.recordarConfirmacionHaptica
import pe.qapaq.qhawak.core.navegacion.PoliticaVentanaSegura
import pe.qapaq.qhawak.core.navegacion.Rutas
import pe.qapaq.qhawak.funcionalidades.accesos.AccesosProvisionalPantalla
import pe.qapaq.qhawak.funcionalidades.ajustes.AjustesProvisionalPantalla
import pe.qapaq.qhawak.funcionalidades.hallazgos.DetalleHallazgoPantalla
import pe.qapaq.qhawak.funcionalidades.hallazgos.DetalleViewModel
import pe.qapaq.qhawak.funcionalidades.hallazgos.FiltroHallazgos
import pe.qapaq.qhawak.funcionalidades.hallazgos.GuiaHallazgoPantalla
import pe.qapaq.qhawak.funcionalidades.hallazgos.GuiaViewModel
import pe.qapaq.qhawak.funcionalidades.hallazgos.HallazgosViewModel
import pe.qapaq.qhawak.funcionalidades.hallazgos.ListaHallazgosPantalla
import pe.qapaq.qhawak.funcionalidades.inicio.AccionesInicio
import pe.qapaq.qhawak.funcionalidades.inicio.InicioPantalla
import pe.qapaq.qhawak.funcionalidades.inicio.InicioViewModel
import pe.qapaq.qhawak.funcionalidades.inicio.PrimeraRevisionPantalla
import pe.qapaq.qhawak.funcionalidades.inicio.unSoloUrgente

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        val splash = installSplashScreen()
        super.onCreate(savedInstanceState)
        var contenidoListo = false
        splash.setKeepOnScreenCondition { !contenidoListo }
        window.aplicarVentanaSegura(PoliticaVentanaSegura.requiere(Rutas.INICIO))
        window.decorView.filterTouchesWhenObscured = true
        val recolector = RecolectorObservacion(applicationContext)
        val revision = RepositorioRevisionLocal(applicationContext)
        val iconos = CacheIconosApp(applicationContext)
        PreferenciasLocales(applicationContext)
        setContent {
            TemaQhawak {
                val reducido = movimientoReducido()
                val confirmar = recordarConfirmacionHaptica()
                val nav = rememberNavController()
                val entrada by nav.currentBackStackEntryAsState()
                val ruta = entrada?.destination?.route ?: Rutas.INICIO
                val hallazgosVm: HallazgosViewModel = viewModel(factory = HallazgosFactory(recolector, revision))
                DisposableEffect(nav) {
                    val listener = NavController.OnDestinationChangedListener { _, destination, _ ->
                        window.aplicarVentanaSegura(PoliticaVentanaSegura.requiere(destination.route))
                    }
                    nav.addOnDestinationChangedListener(listener)
                    onDispose { nav.removeOnDestinationChangedListener(listener) }
                }
                SideEffect {
                    window.aplicarVentanaSegura(PoliticaVentanaSegura.requiere(ruta))
                    contenidoListo = true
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
                    NavHost(
                        nav,
                        startDestination = Rutas.INICIO,
                        Modifier.padding(relleno),
                        enterTransition = { TransicionesQhawak.entradaPestana(reducido) },
                        exitTransition = { TransicionesQhawak.salidaPestana(reducido) },
                        popEnterTransition = { TransicionesQhawak.entradaPestana(reducido) },
                        popExitTransition = { TransicionesQhawak.salidaPestana(reducido) },
                    ) {
                        composable(Rutas.INICIO) {
                            val vm: InicioViewModel = viewModel(
                                factory = InicioFactory(recolector, revision),
                            )
                            val estado by vm.estado.collectAsState()
                            var revisaba by remember { mutableStateOf(false) }
                            LaunchedEffect(Unit) { vm.recargar() }
                            LaunchedEffect(estado.cargando, estado.resumen, estado.error) {
                                if (revisaba && !estado.cargando && estado.error == null && estado.resumen != null) {
                                    confirmar()
                                    hallazgosVm.cargar()
                                }
                                revisaba = estado.cargando
                            }
                            if (estado.primeraRevision && estado.cargando) {
                                PrimeraRevisionPantalla(estado.etapa, vm::cancelar)
                            } else {
                                InicioPantalla(
                                    estado,
                                    AccionesInicio(
                                        alRevisar = vm::revisar,
                                        alAbrirUrgente = {
                                            val unico = estado.hallazgos.singleOrNull {
                                                it.gravedad == "alta" && it.estado == "por_revisar"
                                            }
                                            if (estado.unSoloUrgente() && unico != null) {
                                                nav.navigate(Rutas.detalle(unico.id))
                                            } else {
                                                hallazgosVm.filtrar(FiltroHallazgos.PorRevisar)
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
                                        alAbrirPorRevisar = {
                                            hallazgosVm.filtrar(FiltroHallazgos.PorRevisar)
                                            nav.navigate(Rutas.HALLAZGOS) {
                                                popUpTo(Rutas.INICIO) { saveState = true }
                                                launchSingleTop = true
                                                restoreState = true
                                            }
                                        },
                                        alAbrirReconocidos = {
                                            hallazgosVm.filtrar(FiltroHallazgos.Reconocidos)
                                            nav.navigate(Rutas.HALLAZGOS) {
                                                popUpTo(Rutas.INICIO) { saveState = true }
                                                launchSingleTop = true
                                                restoreState = true
                                            }
                                        },
                                        alAbrirAvisos = { nav.navigate(Rutas.provisional(avisos)) },
                                    ),
                                )
                            }
                        }
                        composable(Rutas.HALLAZGOS) {
                            val estadoHallazgos by hallazgosVm.estado.collectAsState()
                            LaunchedEffect(Unit) { hallazgosVm.cargar() }
                            ListaHallazgosPantalla(
                                estadoHallazgos,
                                alFiltrar = hallazgosVm::filtrar,
                                alAbrir = { hallazgo ->
                                    if (hallazgo.abreAlertaEspia) {
                                        nav.navigate(Rutas.provisional("Alerta"))
                                    } else {
                                        nav.navigate(Rutas.detalle(hallazgo.id))
                                    }
                                },
                                alReintentar = hallazgosVm::cargar,
                                alRevisar = hallazgosVm::revisar,
                                alAbrirAvisos = { nav.navigate(Rutas.provisional(avisos)) },
                                alDeshacer = hallazgosVm::deshacer,
                                alOcultarDeshacer = hallazgosVm::ocultarDeshacer,
                                iconoApp = { paquete -> IconoAppVisible(paquete, iconos) },
                            )
                        }
                        composable(
                            Rutas.DETALLE,
                            arguments = listOf(navArgument("id") { type = NavType.StringType }),
                            enterTransition = { TransicionesQhawak.entradaDetalle(reducido) },
                            exitTransition = { TransicionesQhawak.salidaDetalle(reducido) },
                            popEnterTransition = { TransicionesQhawak.entradaAlVolver(reducido) },
                            popExitTransition = { TransicionesQhawak.salidaAlVolver(reducido) },
                        ) { entradaDetalle ->
                            val id = Rutas.idDesdeRuta(entradaDetalle.arguments?.getString("id").orEmpty())
                            val vm: DetalleViewModel = viewModel(
                                key = id,
                                factory = DetalleFactory(id, revision),
                            )
                            val estado by vm.estado.collectAsState()
                            DetalleHallazgoPantalla(
                                estado.detalle,
                                estado.cargando,
                                estado.error,
                                alVolver = { nav.popBackStack() },
                                alResolver = { nav.navigate(Rutas.guia(id)) },
                                alReconocer = {
                                    vm.reconocer { reconocido ->
                                        confirmar()
                                        hallazgosVm.ofrecerDeshacer(reconocido)
                                        hallazgosVm.cargar()
                                        nav.popBackStack()
                                    }
                                },
                                alVolverAMarcar = vm::volverAMarcar,
                                alReintentar = vm::cargar,
                                iconoApp = { paquete -> IconoAppVisible(paquete, iconos) },
                            )
                        }
                        composable(
                            Rutas.GUIA,
                            arguments = listOf(navArgument("id") { type = NavType.StringType }),
                            enterTransition = { TransicionesQhawak.entradaDetalle(reducido) },
                            exitTransition = { TransicionesQhawak.salidaDetalle(reducido) },
                            popEnterTransition = { TransicionesQhawak.entradaAlVolver(reducido) },
                            popExitTransition = { TransicionesQhawak.salidaAlVolver(reducido) },
                        ) { entradaGuia ->
                            val id = Rutas.idDesdeRuta(entradaGuia.arguments?.getString("id").orEmpty())
                            val vm: GuiaViewModel = viewModel(
                                key = "guia-$id",
                                factory = GuiaFactory(id, fabricanteInicial(), recolector, revision),
                            )
                            val estado by vm.estado.collectAsState()
                            LaunchedEffect(estado.resultado) {
                                if (estado.resultado != pe.qapaq.qhawak.funcionalidades.hallazgos.ResultadoComprobacion.Ninguno) {
                                    hallazgosVm.cargar()
                                }
                            }
                            val noAbrir = stringResource(pe.qapaq.qhawak.funcionalidades.hallazgos.R.string.no_abrir_ajustes)
                            GuiaHallazgoPantalla(
                                estado.guia,
                                estado.cargando,
                                estado.comprobando,
                                estado.fabricante,
                                estado.mensajeAjustes,
                                estado.resultado,
                                estado.error,
                                alVolver = { nav.popBackStack() },
                                alElegirFabricante = vm::elegirFabricante,
                                alAbrirAjustes = {
                                    val paquete = estado.guia?.paquete
                                    val abiertoFicha = paquete != null && intentarAbrir(
                                        packageManager,
                                        { startActivity(it) },
                                        intentDetalles(paquete),
                                    )
                                    val abierto = abiertoFicha || intentarAbrir(
                                        packageManager,
                                        { startActivity(it) },
                                        android.content.Intent(android.provider.Settings.ACTION_SETTINGS),
                                    )
                                    vm.informarAjustes(if (abierto) null else noAbrir)
                                },
                                alVolverAComprobar = vm::volverAComprobar,
                                alVolverAHallazgos = {
                                    nav.popBackStack(Rutas.HALLAZGOS, inclusive = false)
                                },
                            )
                        }
                        composable(Rutas.ACCESOS) { AccesosProvisionalPantalla() }
                        composable(Rutas.AJUSTES) { AjustesProvisionalPantalla() }
                        composable(
                            Rutas.PROVISIONAL,
                            arguments = listOf(navArgument("titulo") { type = NavType.StringType }),
                            enterTransition = { TransicionesQhawak.entradaDetalle(reducido) },
                            exitTransition = { TransicionesQhawak.salidaDetalle(reducido) },
                            popEnterTransition = { TransicionesQhawak.entradaAlVolver(reducido) },
                            popExitTransition = { TransicionesQhawak.salidaAlVolver(reducido) },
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

private fun fabricanteInicial(): Int {
    val marca = android.os.Build.MANUFACTURER.lowercase()
    return when {
        marca.contains("samsung") -> 1
        marca.contains("xiaomi") || marca.contains("redmi") || marca.contains("poco") -> 2
        else -> 0
    }
}
