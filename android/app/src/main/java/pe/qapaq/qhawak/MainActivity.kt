package pe.qapaq.qhawak

import android.Manifest
import android.os.Build
import android.os.Bundle
import android.util.Log
import androidx.activity.ComponentActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Scaffold
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.core.splashscreen.SplashScreen.Companion.installSplashScreen
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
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
import pe.qapaq.qhawak.funcionalidades.accesos.AccesosPantalla
import pe.qapaq.qhawak.funcionalidades.accesos.AccesosViewModel
import pe.qapaq.qhawak.funcionalidades.accesos.CategoriaAcceso
import pe.qapaq.qhawak.funcionalidades.accesos.ListaCategoriaEstado
import pe.qapaq.qhawak.funcionalidades.accesos.ListaCategoriaPantalla
import pe.qapaq.qhawak.funcionalidades.ajustes.AcercaDePantalla
import pe.qapaq.qhawak.funcionalidades.ajustes.AjustesAvisosPantalla
import pe.qapaq.qhawak.funcionalidades.ajustes.AjustesPantalla
import pe.qapaq.qhawak.funcionalidades.ajustes.AjustesViewModel
import pe.qapaq.qhawak.funcionalidades.ajustes.AppsReconocidasPantalla
import pe.qapaq.qhawak.funcionalidades.ajustes.PrivacidadPantalla
import pe.qapaq.qhawak.funcionalidades.avisos.AvisosPantalla
import pe.qapaq.qhawak.funcionalidades.avisos.FiltroAvisos
import pe.qapaq.qhawak.funcionalidades.bienvenida.BienvenidaPantalla
import pe.qapaq.qhawak.funcionalidades.bienvenida.CamposEnvioOrganizacion
import pe.qapaq.qhawak.funcionalidades.bienvenida.GestionadaPantalla
import pe.qapaq.qhawak.funcionalidades.bienvenida.SplashPantalla
import pe.qapaq.qhawak.funcionalidades.bienvenida.destinoTrasSplash
import pe.qapaq.qhawak.funcionalidades.hallazgos.AlertaEspiaPantalla
import pe.qapaq.qhawak.funcionalidades.hallazgos.DetalleHallazgoPantalla
import pe.qapaq.qhawak.funcionalidades.hallazgos.DetalleViewModel
import pe.qapaq.qhawak.funcionalidades.hallazgos.FiltroHallazgos
import pe.qapaq.qhawak.funcionalidades.hallazgos.GuiaHallazgoPantalla
import pe.qapaq.qhawak.funcionalidades.hallazgos.GuiaViewModel
import pe.qapaq.qhawak.funcionalidades.hallazgos.HallazgosViewModel
import pe.qapaq.qhawak.funcionalidades.hallazgos.ListaHallazgosPantalla
import pe.qapaq.qhawak.funcionalidades.hallazgos.RecomendacionesPantalla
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
        val preferencias = PreferenciasLocales(applicationContext)
        var destinoInicial: String? = null
        var errorInicial: String? = null
        kotlinx.coroutines.runBlocking {
            if (preferencias.vigilanciaActiva()) VigilanciaProgramada.programar(applicationContext)
            try {
                destinoInicial = destinoTrasSplash(preferencias.bienvenidaVista())
            } catch (cancelada: CancellationException) {
                throw cancelada
            } catch (_: Exception) {
                errorInicial = getString(R.string.splash_error)
            }
        }
        setContent {
            TemaQhawak {
                val reducido = movimientoReducido()
                val confirmar = recordarConfirmacionHaptica()
                val alcance = rememberCoroutineScope()
                val nav = rememberNavController()
                val entrada by nav.currentBackStackEntryAsState()
                var destinoActual by remember { mutableStateOf(destinoInicial) }
                var errorSplash by remember { mutableStateOf(errorInicial) }
                var splashVisible by remember { mutableStateOf(true) }
                val ruta = entrada?.destination?.route ?: destinoActual ?: Rutas.SPLASH
                val hallazgosVm: HallazgosViewModel = viewModel(factory = HallazgosFactory(recolector, revision))
                val accesosVm: AccesosViewModel = viewModel(factory = AccesosFactory(revision))
                val ajustesVm: AjustesViewModel = viewModel(factory = AjustesFactory(applicationContext, preferencias))
                val pedirAvisos = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) {
                    ajustesVm.informarPermisoAvisos()
                }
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
                val enPestana = !splashVisible && Rutas.pestanas.contains(ruta)
                val abrirAvisos = { nav.navigate(Rutas.AVISOS) }
                LaunchedEffect(destinoActual) {
                    if (destinoActual != null) splashVisible = false
                }
                Box(Modifier.fillMaxSize().background(ColorQhawak.fondo)) {
                val destinoArranque = destinoActual
                if (destinoArranque != null) {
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
                        startDestination = destinoArranque,
                        Modifier.padding(relleno),
                        enterTransition = { TransicionesQhawak.entradaPestana(reducido) },
                        exitTransition = { TransicionesQhawak.salidaPestana(reducido) },
                        popEnterTransition = { TransicionesQhawak.entradaPestana(reducido) },
                        popExitTransition = { TransicionesQhawak.salidaPestana(reducido) },
                    ) {
                        composable(Rutas.BIENVENIDA) {
                            var errorBienvenida by remember { mutableStateOf<String?>(null) }
                            val gestionada = BuildConfig.FLAVOR == "gestionada"
                            BienvenidaPantalla(gestionada, errorBienvenida) {
                                if (gestionada) {
                                    nav.navigate(Rutas.GESTIONADA) {
                                        launchSingleTop = true
                                    }
                                } else {
                                    alcance.launch {
                                        try {
                                            preferencias.marcarBienvenidaVista()
                                        } catch (cancelada: CancellationException) {
                                            throw cancelada
                                        } catch (error: Exception) {
                                            Log.e("Qhawak", "No se pudo guardar la bienvenida", error)
                                            errorBienvenida = getString(R.string.error_guardar_bienvenida)
                                            return@launch
                                        }
                                        withContext(Dispatchers.Main.immediate) {
                                            nav.abrirInicioTrasBienvenida()
                                        }
                                    }
                                }
                            }
                        }
                        if (BuildConfig.FLAVOR == "gestionada") {
                            composable(
                                Rutas.GESTIONADA,
                                enterTransition = { TransicionesQhawak.entradaDetalle(reducido) },
                                exitTransition = { TransicionesQhawak.salidaDetalle(reducido) },
                                popEnterTransition = { TransicionesQhawak.entradaAlVolver(reducido) },
                                popExitTransition = { TransicionesQhawak.salidaAlVolver(reducido) },
                            ) {
                                var errorGestionada by remember { mutableStateOf<String?>(null) }
                                GestionadaPantalla(
                                    errorGestionada,
                                    alContinuar = {
                                        alcance.launch {
                                            try {
                                                preferencias.completarBienvenidaGestionada(
                                                    CamposEnvioOrganizacion.VERSION_AVISO,
                                                    System.currentTimeMillis(),
                                                )
                                            } catch (cancelada: CancellationException) {
                                                throw cancelada
                                            } catch (error: Exception) {
                                                Log.e("Qhawak", "No se pudo guardar el aviso gestionado", error)
                                                errorGestionada = getString(R.string.error_guardar_bienvenida)
                                                return@launch
                                            }
                                            withContext(Dispatchers.Main.immediate) {
                                                nav.abrirInicioTrasBienvenida()
                                            }
                                        }
                                    },
                                    alVolver = { nav.popBackStack() },
                                )
                            }
                        }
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
                                        alAbrirAvisos = abrirAvisos,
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
                                        nav.navigate(Rutas.ALERTA)
                                    } else {
                                        nav.navigate(Rutas.detalle(hallazgo.id))
                                    }
                                },
                                alReintentar = hallazgosVm::cargar,
                                alRevisar = hallazgosVm::revisar,
                                alAbrirAvisos = abrirAvisos,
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
                        composable(Rutas.ACCESOS) {
                            val estadoAccesos by accesosVm.estado.collectAsState()
                            LaunchedEffect(Unit) { accesosVm.cargar() }
                            AccesosPantalla(
                                estadoAccesos,
                                alAbrirCategoria = { nav.navigate(Rutas.categoria(it.id)) },
                                alReintentar = accesosVm::cargar,
                                alAbrirAvisos = abrirAvisos,
                            )
                        }
                        composable(
                            Rutas.CATEGORIA,
                            arguments = listOf(navArgument("id") { type = NavType.StringType }),
                            enterTransition = { TransicionesQhawak.entradaDetalle(reducido) },
                            exitTransition = { TransicionesQhawak.salidaDetalle(reducido) },
                            popEnterTransition = { TransicionesQhawak.entradaAlVolver(reducido) },
                            popExitTransition = { TransicionesQhawak.salidaAlVolver(reducido) },
                        ) { entradaCategoria ->
                            val id = Rutas.idDesdeRuta(entradaCategoria.arguments?.getString("id").orEmpty())
                            val categoria = CategoriaAcceso.entries.firstOrNull { it.id == id } ?: CategoriaAcceso.Accesibilidad
                            val estadoAccesos by accesosVm.estado.collectAsState()
                            val busqueda by accesosVm.busqueda.collectAsState()
                            ListaCategoriaPantalla(
                                ListaCategoriaEstado(
                                    categoria = categoria,
                                    cargando = estadoAccesos.cargando,
                                    error = estadoAccesos.error,
                                    busqueda = busqueda,
                                    apps = estadoAccesos.appsDe(categoria),
                                ),
                                alVolver = { nav.popBackStack() },
                                alBuscar = accesosVm::buscar,
                                alAbrir = { nav.navigate(Rutas.detalle(it.id)) },
                                alReintentar = accesosVm::cargar,
                                iconoApp = { paquete -> IconoAppVisible(paquete, iconos) },
                            )
                        }
                        composable(Rutas.AJUSTES) {
                            val estadoAjustes by ajustesVm.estado.collectAsState()
                            LaunchedEffect(Unit) { ajustesVm.refrescar() }
                            AjustesPantalla(
                                estadoAjustes,
                                alCambiarVigilancia = ajustesVm::pedirCambio,
                                alConfirmarVigilancia = {
                                    ajustesVm.confirmarActivacion()
                                    if (Build.VERSION.SDK_INT >= 33) {
                                        pedirAvisos.launch(Manifest.permission.POST_NOTIFICATIONS)
                                    }
                                },
                                alCancelarVigilancia = ajustesVm::cancelarActivacion,
                                alAbrirAvisos = abrirAvisos,
                                alAbrirFilaAvisos = { nav.navigate(Rutas.AJUSTES_AVISOS) },
                                alAbrirReconocidas = { nav.navigate(Rutas.RECONOCIDAS) },
                                alAbrirPrivacidad = { nav.navigate(Rutas.PRIVACIDAD) },
                                alAbrirAcerca = { nav.navigate(Rutas.ACERCA) },
                            )
                        }
                        composable(
                            Rutas.AVISOS,
                            enterTransition = { TransicionesQhawak.entradaDetalle(reducido) },
                            exitTransition = { TransicionesQhawak.salidaDetalle(reducido) },
                            popEnterTransition = { TransicionesQhawak.entradaAlVolver(reducido) },
                            popExitTransition = { TransicionesQhawak.salidaAlVolver(reducido) },
                        ) {
                            var filtro by remember { mutableStateOf(FiltroAvisos.Todos) }
                            AvisosPantalla(emptyList(), filtro, { filtro = it }) { nav.popBackStack() }
                        }
                        composable(
                            Rutas.AJUSTES_AVISOS,
                            enterTransition = { TransicionesQhawak.entradaDetalle(reducido) },
                            exitTransition = { TransicionesQhawak.salidaDetalle(reducido) },
                            popEnterTransition = { TransicionesQhawak.entradaAlVolver(reducido) },
                            popExitTransition = { TransicionesQhawak.salidaAlVolver(reducido) },
                        ) { AjustesAvisosPantalla { nav.popBackStack() } }
                        composable(
                            Rutas.RECONOCIDAS,
                            enterTransition = { TransicionesQhawak.entradaDetalle(reducido) },
                            exitTransition = { TransicionesQhawak.salidaDetalle(reducido) },
                            popEnterTransition = { TransicionesQhawak.entradaAlVolver(reducido) },
                            popExitTransition = { TransicionesQhawak.salidaAlVolver(reducido) },
                        ) {
                            val estadoHallazgos by hallazgosVm.estado.collectAsState()
                            LaunchedEffect(Unit) { hallazgosVm.cargar() }
                            AppsReconocidasPantalla(
                                estadoHallazgos.reconocidos,
                                estadoHallazgos.cargando,
                                estadoHallazgos.nuncaRevisado,
                                estadoHallazgos.error,
                                alVolver = { nav.popBackStack() },
                                alAbrir = { nav.navigate(Rutas.detalle(it.id)) },
                                alReintentar = hallazgosVm::cargar,
                            )
                        }
                        composable(
                            Rutas.PRIVACIDAD,
                            enterTransition = { TransicionesQhawak.entradaDetalle(reducido) },
                            exitTransition = { TransicionesQhawak.salidaDetalle(reducido) },
                            popEnterTransition = { TransicionesQhawak.entradaAlVolver(reducido) },
                            popExitTransition = { TransicionesQhawak.salidaAlVolver(reducido) },
                        ) { PrivacidadPantalla { nav.popBackStack() } }
                        composable(
                            Rutas.ACERCA,
                            enterTransition = { TransicionesQhawak.entradaDetalle(reducido) },
                            exitTransition = { TransicionesQhawak.salidaDetalle(reducido) },
                            popEnterTransition = { TransicionesQhawak.entradaAlVolver(reducido) },
                            popExitTransition = { TransicionesQhawak.salidaAlVolver(reducido) },
                        ) { AcercaDePantalla(BuildConfig.VERSION_NAME) { nav.popBackStack() } }
                        composable(
                            Rutas.ALERTA,
                            enterTransition = { EnterTransition.None },
                            exitTransition = { ExitTransition.None },
                            popEnterTransition = { EnterTransition.None },
                            popExitTransition = { ExitTransition.None },
                        ) {
                            AlertaEspiaPantalla(
                                gestionada = BuildConfig.FLAVOR == "gestionada",
                                hayContacto = false,
                                alVolver = { nav.popBackStack() },
                                alPedirAyuda = {},
                                alVerRecomendaciones = { nav.navigate(Rutas.RECOMENDACIONES) },
                            )
                        }
                        composable(
                            Rutas.RECOMENDACIONES,
                            enterTransition = { EnterTransition.None },
                            exitTransition = { ExitTransition.None },
                            popEnterTransition = { EnterTransition.None },
                            popExitTransition = { ExitTransition.None },
                        ) {
                            RecomendacionesPantalla { nav.popBackStack() }
                        }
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
                if (splashVisible) {
                    SplashPantalla(errorSplash) {
                        alcance.launch {
                            try {
                                destinoActual = destinoTrasSplash(preferencias.bienvenidaVista())
                                errorSplash = null
                            } catch (cancelada: CancellationException) {
                                throw cancelada
                            } catch (_: Exception) {
                                errorSplash = getString(R.string.splash_error)
                            }
                        }
                    }
                }
                }
            }
        }
    }
}

/** Sale de la bienvenida sin dejarla debajo de Inicio. El atrás desde Inicio cierra la app. */
private fun NavController.abrirInicioTrasBienvenida() {
    navigate(Rutas.INICIO) {
        popUpTo(graph.id) { inclusive = true }
        launchSingleTop = true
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
