//! Planes de respuesta (S10), con las reglas del repositorio.
#![allow(
    missing_docs,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic
)]

mod comun;

use std::collections::{BTreeMap, BTreeSet};

use aplicacion::contrato::{escribir_casos, leer_casos};
use aplicacion::*;
use comun::*;
use dominio::*;
use proptest::prelude::*;

const SIN_ACCESOS: AccesosVistos = AccesosVistos {
    accesibilidad: NO,
    administrador: NO,
    notificaciones: NO,
    superposicion: NO,
};

/// Cada lectura y cada escritura pasan por el formato, y se cuentan las escrituras.
#[derive(Default)]
struct Memoria {
    bytes: Option<Vec<u8>>,
    escrituras: usize,
    falla: bool,
}

impl AlmacenCasos for Memoria {
    fn leer(&self) -> Result<EstadoCasos, ErrorAlmacen> {
        Ok(self.bytes.as_deref().map_or(EstadoCasos::Ninguno, |b| {
            leer_casos(b).map_or(EstadoCasos::Danados, EstadoCasos::Disponibles)
        }))
    }
    fn guardar(&mut self, casos: &Casos) -> Result<(), ErrorAlmacen> {
        if self.falla {
            return Err(ErrorAlmacen::Escritura);
        }
        self.escrituras += 1;
        self.bytes = Some(escribir_casos(casos).unwrap());
        Ok(())
    }
    fn borrar(&mut self) -> Result<(), ErrorAlmacen> {
        self.bytes = None;
        Ok(())
    }
}

impl Memoria {
    fn casos(&self) -> Casos {
        match self.leer().unwrap() {
            EstadoCasos::Disponibles(casos) => casos,
            _ => Casos::new(),
        }
    }
    fn texto(&self) -> String {
        String::from_utf8(self.bytes.clone().unwrap_or_default()).unwrap()
    }
}

fn hoy() -> Fecha {
    Fecha::desde_texto("2026-12-20").unwrap()
}

fn abrir(almacen: &mut Memoria, informe: &InformeRevision, nombre: &str) -> Caso {
    let planes = PlanesActivos::de_laboratorio();
    abrir_caso(
        almacen,
        &planes,
        informe,
        &paquete(nombre),
        Guardado::Aceptado,
    )
    .unwrap()
}

fn en_memoria(app: ObservacionApp) -> Caso {
    let nombre = app.paquete.clone();
    let planes = PlanesActivos::de_laboratorio();
    caso_sin_guardar(&planes, &una_vez(vec![app]), &Casos::new(), &nombre).unwrap()
}

fn dar(caso: &mut Caso, eventos: &[Evento]) {
    for evento in eventos {
        caso.aplicar(*evento, hoy())
            .unwrap_or_else(|_| panic!("{evento:?} en {:?}", caso.paso()));
    }
}

fn quitados(segun_la_persona: bool) -> Evento {
    Evento::AccesosObservados {
        vistos: SIN_ACCESOS,
        segun_la_persona,
    }
}

/// Todos los pasos de protección, los pida o no el caso, hasta decidir sobre la evidencia.
fn proteger(caso: &mut Caso) {
    for evento in [
        Evento::Teme(false),
        Evento::NoLaReconoce,
        Evento::ConexionCortada,
        Evento::BancoAvisado,
        Evento::AyudaRecibida,
        Evento::ConexionCortada,
        Evento::BancoAvisado,
        Evento::OtroTelefonoListo,
        Evento::EvidenciaOmitida,
    ] {
        let _ = caso.aplicar(evento, hoy());
    }
    assert_eq!(caso.paso(), Paso::QuitarAccesos);
}

/// Espionaje y troyano a la vez: TRO-01 y ESP-01.
fn mixta() -> ObservacionApp {
    troyano("espia.mixta", "a.nav")
}

fn nfc() -> ObservacionApp {
    por(
        app(
            "a.pago",
            &["app.emula_tarjeta_nfc", "superposicion.declarado"],
        ),
        "a.nav",
    )
}

// ---- Primer paso ----------------------------------------------------------------------------------------------------

/// Las pantallas se abren; nada desinstala, revoca ni toca por la persona.
#[test]
fn s10_r01_sin_acciones_silenciosas() {
    for paso in PasoConcreto::todos() {
        for api in 26..=37 {
            let ficha = paso.ficha(api);
            assert!(AccionSistema::TODOS.contains(&ficha.accion));
        }
    }
    let kotlin = carpeta().join("../recolector-android/android/src/main/kotlin");
    let mut pendientes = vec![kotlin];
    let mut leidos = 0;
    while let Some(ruta) = pendientes.pop() {
        if ruta.is_dir() {
            pendientes.extend(std::fs::read_dir(ruta).unwrap().map(|e| e.unwrap().path()));
            continue;
        }
        let texto = std::fs::read_to_string(&ruta).unwrap();
        leidos += 1;
        for prohibido in [
            "packageInstaller",
            "PackageInstaller(",
            "performGlobalAction",
            "dispatchGesture",
            "removeActiveAdmin",
            "revokeSelfPermission",
            "setMode(",
            "Settings.Secure.put",
        ] {
            assert!(!texto.contains(prohibido), "{prohibido} en {ruta:?}");
        }
    }
    assert!(leidos > 5);
}

#[test]
fn s10_r02_primer_paso_por_tipo() {
    let mut clases = BTreeSet::new();
    for regla in laboratorio().reglas() {
        if regla.ambito() != Ambito::App {
            continue;
        }
        clases.insert(regla.clasificacion);
        let esperado = match (regla.clasificacion, regla.guia) {
            (_, Guia::CortarConexionYLlamarAlBanco) => Paso::CortarConexion,
            (Clasificacion::SoftwareEspia | Clasificacion::AppDeSupervision, _)
            | (_, Guia::Prudente) => Paso::PedirAyuda,
            _ => Paso::Reconocer,
        };
        let visto = Observado {
            version_codigo: None,
            certificados: None,
            permisos: Permisos::new(),
            reglas: BTreeSet::new(),
            detras: BTreeSet::new(),
            anteriores: BTreeSet::new(),
            pudo_instalar: false,
        };
        let camino = Ruta::de_guia(regla.guia).into();
        let caso = Caso::abrir(paquete("a.b"), camino, visto, hoy());
        assert_eq!(caso.paso(), esperado, "{}", regla.id);
    }
    assert!(clases.len() >= 5, "{clases:?}");
    // Con apps completas.
    for (app, esperado) in [
        (troyano("a.b", "a.nav"), Paso::CortarConexion),
        (app("espia.b", &[]), Paso::PedirAyuda),
        (app("doble.b", &[]), Paso::Reconocer),
        (acc_03("a.b", "a.nav"), Paso::Reconocer),
    ] {
        assert_eq!(en_memoria(app).paso(), esperado);
    }
}

#[test]
fn s10_r02_configuracion_se_explica_y_se_abre() {
    let mut informe = una_vez(vec![app("doble.b", &[])]);
    let mut hallazgo = informe.apps[0].resultado.hallazgos[0].clone();
    hallazgo.clasificacion = Clasificacion::ConfiguracionDeRiesgo;
    hallazgo.explicacion = "Explica el riesgo".to_owned();
    hallazgo.causas = vec![senal("dispositivo.depuracion_usb")];
    informe.dispositivo = Some(ResultadoReglas {
        hallazgos: vec![hallazgo],
        ..Default::default()
    });
    let ajustes = ajustes_de_riesgo(&informe);
    assert_eq!(ajustes.len(), 1);
    assert_eq!(ajustes[0].explicacion, "Explica el riesgo");
    let ficha = ajustes[0].pasos[0].ficha(34);
    assert_eq!(ficha.accion, AccionSistema::Desarrollador);
    let usb = senal("dispositivo.depuracion_usb");
    assert_eq!(ficha.comprobacion, ComoSeComprueba::Observada(usb));
}

#[test]
fn s10_r03_supervision_pide_ayuda() {
    let mut caso = en_memoria(app("supervision.b", &[]));
    assert_eq!(caso.paso(), Paso::PedirAyuda);
    assert_eq!(
        caso.aplicar(Evento::LaReconoce, hoy()),
        Err(EventoFueraDeLugar)
    );
}

#[test]
fn s10_r05_troyano_y_espionaje() {
    for app in [
        mixta(),
        duda(troyano("a.b", "a.nav"), "app.sin_icono_visible"),
    ] {
        for teme in [None, Some(true), Some(false)] {
            let mut caso = en_memoria(app.clone());
            if let Some(teme) = teme {
                dar(&mut caso, &[Evento::Teme(teme)]);
            }
            let plan = caso.plan();
            assert_eq!(plan.paso, Paso::PedirAyuda);
            // Los dos a la vista, tema o no, sin esperar a la ayuda.
            let tambien: BTreeSet<_> = plan.tambien.iter().copied().collect();
            assert_eq!(tambien, [Paso::CortarConexion, Paso::LlamarAlBanco].into());
            dar(&mut caso, &[Evento::ConexionCortada, Evento::BancoAvisado]);
            assert_eq!(caso.paso(), Paso::PedirAyuda);
        }
    }
}

#[test]
fn s10_r06_no_la_reconoce() {
    for app in [
        app("doble.b", &[]),
        acc_03("a.b", "a.nav"),
        app("nombre.b", &[]),
    ] {
        let mut caso = en_memoria(app);
        if caso.paso() == Paso::Reconocer {
            dar(&mut caso, &[Evento::NoLaReconoce]);
        }
        assert_eq!(caso.paso(), Paso::PedirAyuda);
    }
}

// ---- Quién la pidió, temor y otro teléfono --------------------------------------------------------------------------

#[test]
fn s10_r32_se_la_pidieron() {
    for app in [app("doble.b", &[]), acc_03("a.b", "a.nav")] {
        for &quien in Quien::TODOS {
            let mut caso = en_memoria(app.clone());
            dar(&mut caso, &[Evento::LaReconoce]);
            assert_eq!(caso.paso(), Paso::QuienLaPidio);
            dar(&mut caso, &[Evento::LaPidio(quien)]);
            match quien {
                Quien::Nadie => {
                    assert_eq!(caso.progreso().cierre, Some(Cierre::Conservada));
                    continue;
                }
                Quien::AlguienConocido | Quien::MiTrabajo => {
                    let plan = caso.plan();
                    assert_eq!(plan.paso, Paso::PedirAyuda);
                    assert!(plan.tambien.is_empty(), "sin cortar la conexión");
                    let trabajo = plan.avisos.contains(&AvisoPlan::ConfirmaConTuTrabajo);
                    assert_eq!(trabajo, quien == Quien::MiTrabajo);
                }
                Quien::Desconocido | Quien::NoEstaSegura => {
                    dar(&mut caso, &[Evento::Teme(false)]);
                    let plan = caso.plan();
                    assert_eq!(plan.paso, Paso::CortarConexion);
                    assert_eq!(plan.tambien, [Paso::LlamarAlBanco, Paso::PedirAyuda]);
                }
            }
            assert_eq!(caso.progreso().cierre, None);
        }
    }
}

#[test]
fn s10_r33_sin_otro_telefono() {
    let mut caso = en_memoria(mixta());
    dar(&mut caso, &[Evento::SinOtroTelefono]);
    assert!(caso.plan().avisos.contains(&AvisoPlan::OtraVia));
    // Sigue a la vista hasta que encuentra uno.
    dar(
        &mut caso,
        &[
            Evento::BancoAvisado,
            Evento::ConexionCortada,
            Evento::AyudaRecibida,
        ],
    );
    assert_eq!(caso.paso(), Paso::UsarOtroTelefono);
    assert!(caso.plan().avisos.contains(&AvisoPlan::OtraVia));
    dar(&mut caso, &[Evento::OtroTelefonoListo]);
    assert!(!caso.plan().avisos.contains(&AvisoPlan::OtraVia));
    for texto in AvisoPlan::TODOS.iter().map(|a| a.descripcion()) {
        let en_este = texto.contains("banc") && texto.contains("en este teléfono");
        assert!(!en_este || texto.starts_with("No uses"), "{texto}");
    }
}

#[test]
fn s10_r34_avisa_antes_de_actuar() {
    let mut doble = en_memoria(app("doble.b", &[]));
    dar(&mut doble, &[Evento::NoLaReconoce]);
    let mut guiada = en_memoria(app("doble.b", &[]));
    dar(
        &mut guiada,
        &[Evento::LaReconoce, Evento::LaPidio(Quien::Desconocido)],
    );
    for original in [
        en_memoria(app("espia.b", &[])),
        en_memoria(mixta()),
        doble,
        guiada,
    ] {
        assert!(original.plan().preguntar_si_teme);
        for teme in [None, Some(true), Some(false)] {
            let mut caso = original.clone();
            if let Some(teme) = teme {
                dar(&mut caso, &[Evento::Teme(teme)]);
                assert_eq!(caso.plan().preguntar_si_teme, teme, "que teme no se guarda");
            }
            if teme != Some(false) {
                assert_eq!(
                    caso.paso(),
                    Paso::PedirAyuda,
                    "sin respuesta cuenta como temor"
                );
                let corta = caso.plan().tambien.last() == Some(&Paso::CortarConexion);
                assert!(
                    corta || !caso.progreso().camino.troyano(),
                    "cortar, lo último"
                );
            }
            let plan = caso.plan();
            let corta =
                plan.paso == Paso::CortarConexion || plan.tambien.contains(&Paso::CortarConexion);
            assert_eq!(plan.avisos.contains(&AvisoPlan::PodrianNotarlo), corta);
            proteger(&mut caso);
            assert!(caso.plan().avisos.contains(&AvisoPlan::PodrianNotarlo));
        }
    }
    // Un troyano sin más no pregunta ni espera.
    let plan = en_memoria(troyano("a.b", "a.nav")).plan();
    assert!(!plan.preguntar_si_teme);
    assert_eq!(plan.paso, Paso::CortarConexion);
}

// ---- Accesos y fichas -----------------------------------------------------------------------------------------------

#[test]
fn s10_r08_orden_de_accesos() {
    let por_quitar = |app| {
        let quitar = en_memoria(app).accesos_por_quitar();
        (quitar.iter().map(|a| (a.acceso, a.comprobado))).collect::<Vec<_>>()
    };
    use AccesoRetirable::{Accesibilidad, Administrador, Notificaciones, Superposicion};
    let todos = [
        "accesibilidad.activo",
        "administrador.activo",
        "notificaciones.activo",
        "superposicion.concedido",
    ];
    assert_eq!(
        por_quitar(app("espia.b", &todos)),
        [
            (Accesibilidad, true),
            (Administrador, true),
            (Notificaciones, true),
            (Superposicion, true)
        ]
    );
    assert_eq!(
        por_quitar(app("espia.b", &[todos[2], todos[0]])),
        [(Accesibilidad, true), (Notificaciones, true)]
    );
    // Declarado y sin poder leerlo: se dice «compruébalo tú».
    let dudosa = duda(
        app("espia.b", &["administrador.declarado"]),
        "administrador.concedido",
    );
    assert_eq!(por_quitar(dudosa), [(Administrador, false)]);
}

#[test]
fn s10_r09_ficha_completa() {
    for paso in PasoConcreto::todos() {
        for api in 26..=37 {
            let ficha = paso.ficha(api);
            let sin_pantalla = AccionSistema::Indicaciones;
            if paso != PasoConcreto::Ajuste(SenalDispositivo::IndiciosRoot) {
                assert_ne!(ficha.accion, sin_pantalla, "{paso:?}");
                assert_ne!(ficha.accion, ficha.alternativa, "{paso:?}");
            }
        }
    }
    let ficha = |a, api| PasoConcreto::Quitar(a).ficha(api);
    use AccesoRetirable::{Notificaciones, Superposicion};
    assert_eq!(
        ficha(Notificaciones, 29).accion,
        AccionSistema::ListaDeNotificaciones
    );
    assert_eq!(
        ficha(Notificaciones, 30).accion,
        AccionSistema::NotificacionesDeLaApp
    );
    assert_eq!(
        ficha(Superposicion, 29).accion,
        AccionSistema::SuperposicionDeLaApp
    );
    assert_eq!(
        ficha(Superposicion, 30).accion,
        AccionSistema::ListaDeSuperposicion
    );
    let palabra = ComoSeComprueba::PalabraDeLaPersona;
    assert_eq!(ficha(Superposicion, 29).comprobacion, palabra);
    assert_ne!(ficha(Superposicion, 30).comprobacion, palabra);
}

/// Kotlin conoce las mismas pantallas, con el mismo nombre.
#[test]
fn s10_r09_kotlin_abre_las_mismas_pantallas() {
    let ruta = "../recolector-android/nucleo/src/main/kotlin/pe/qapaq/qhawak/deteccion/recolector/modelo/Respuesta.kt";
    let texto = std::fs::read_to_string(carpeta().join(ruta)).unwrap();
    let suyas: BTreeSet<_> = (texto.lines())
        .filter_map(|l| l.trim().split_once("(\"")?.1.split_once("\")"))
        .map(|(nombre, _)| nombre.to_owned())
        .collect();
    let nuestras = AccionSistema::TODOS
        .iter()
        .map(|a| a.nombre().to_owned())
        .collect();
    assert_eq!(suyas, nuestras);
}

#[test]
fn s10_r10_sin_pantalla_da_indicaciones() {
    let ficha = PasoConcreto::Desinstalar.ficha(34);
    assert_eq!(ficha.abrir(0), AccionSistema::DialogoDeDesinstalar);
    assert_eq!(ficha.abrir(1), AccionSistema::FichaDeLaApp);
    assert_eq!(ficha.abrir(2), AccionSistema::Indicaciones);
    assert!(AccionSistema::Indicaciones.descripcion().contains("ayuda"));
}

#[test]
fn s10_r12_observado_o_dicho() {
    let mut caso = en_memoria(mixta());
    proteger(&mut caso);
    // «Ya lo hice», y sigue activa.
    let activa = AccesosVistos {
        accesibilidad: SI,
        ..SIN_ACCESOS
    };
    dar(
        &mut caso,
        &[Evento::AccesosObservados {
            vistos: activa,
            segun_la_persona: true,
        }],
    );
    assert_eq!(
        (caso.paso(), caso.progreso().intentos),
        (Paso::QuitarAccesos, 1)
    );
    // La superposición, en Android 10, no se puede leer, y no detiene.
    let en_android_10 = AccesosVistos {
        superposicion: Lectura::NoComprobable(Motivo::VersionAndroid),
        ..SIN_ACCESOS
    };
    let mut otro = caso.clone();
    dar(
        &mut otro,
        &[Evento::AccesosObservados {
            vistos: en_android_10,
            segun_la_persona: false,
        }],
    );
    assert_eq!(otro.paso(), Paso::Desinstalar);
    // Si consta que la tiene, se pide quitarla, pero la persona puede seguir y no cuenta como intento.
    let encima = AccesosVistos {
        superposicion: SI,
        ..SIN_ACCESOS
    };
    for (segun_la_persona, paso) in [(false, Paso::QuitarAccesos), (true, Paso::Desinstalar)] {
        let evento = Evento::AccesosObservados {
            vistos: encima,
            segun_la_persona,
        };
        dar(&mut caso, &[evento]);
        assert_eq!((caso.paso(), caso.progreso().intentos), (paso, 1));
    }
    // Lo que solo dijo la persona queda anotado.
    let mut dicho = en_memoria(mixta());
    proteger(&mut dicho);
    let ilegible = AccesosVistos {
        notificaciones: Lectura::NoComprobable(DUDA),
        ..SIN_ACCESOS
    };
    for (segun_la_persona, paso) in [(false, Paso::QuitarAccesos), (true, Paso::Desinstalar)] {
        let evento = Evento::AccesosObservados {
            vistos: ilegible,
            segun_la_persona,
        };
        dar(&mut dicho, &[evento]);
        assert_eq!(dicho.paso(), paso);
    }
    assert!(dicho.progreso().accesos_sin_comprobar);
}

#[test]
fn s10_r13_administradora_no_se_desinstala() {
    let administradora = AccesosVistos {
        administrador: SI,
        ..SIN_ACCESOS
    };
    for segun_la_persona in [false, true] {
        let mut caso = en_memoria(mixta());
        proteger(&mut caso);
        dar(
            &mut caso,
            &[Evento::AccesosObservados {
                vistos: administradora,
                segun_la_persona,
            }],
        );
        assert_eq!(caso.paso(), Paso::QuitarAccesos);
        assert_eq!(
            caso.aplicar(Evento::DialogoCerrado, hoy()),
            Err(EventoFueraDeLugar)
        );
    }
}

#[test]
fn s10_r14_dialogo_cerrado() {
    let mut caso = en_memoria(mixta());
    proteger(&mut caso);
    dar(&mut caso, &[quitados(false), Evento::DialogoCerrado]);
    assert_eq!(caso.paso(), Paso::Comprobar);
    let mut presente = caso.clone();
    dar(&mut presente, &[Evento::PresenciaObservada(SI)]);
    assert_eq!(presente.paso(), Paso::QuitarAccesos);
    // No saberlo no la da por retirada. La palabra de la persona deja llegar a las claves, y no cierra como retirada.
    dar(
        &mut caso,
        &[Evento::PresenciaObservada(Lectura::NoComprobable(DUDA))],
    );
    assert_eq!(caso.paso(), Paso::Comprobar);
    dar(&mut caso, &[Evento::DiceQueNoEsta]);
    assert_eq!(caso.paso(), Paso::RecuperarCuentas);
    dar(&mut caso, &[Evento::CuentasRevisadas]);
    assert_eq!(caso.progreso().cierre, Some(Cierre::SinComprobar));
}

// ---- Casos difíciles ------------------------------------------------------------------------------------------------

#[test]
fn s10_r15_cada_caso_tiene_salida() {
    for motivo in [
        MotivoBloqueo::DuenaDelDispositivo,
        MotivoBloqueo::DelSistema,
        MotivoBloqueo::OtroPerfil,
    ] {
        let mut caso = en_memoria(mixta());
        proteger(&mut caso);
        dar(&mut caso, &[Evento::NoSePuede(motivo)]);
        assert_eq!(caso.plan().bloqueo, Some(motivo));
        assert_eq!(caso.paso(), Paso::PedirAyuda);
        dar(
            &mut caso,
            &[Evento::AyudaRecibida, Evento::SeguridadSeEncarga],
        );
        assert_eq!(caso.progreso().cierre, Some(Cierre::Derivada));
        // No llegó al paso de las claves: hay que decirlo igual.
        assert!(caso.plan().avisos.contains(&AvisoPlan::CambiarClaves));
    }
    // Venía con el teléfono: que falte en la lista no la da por retirada.
    let mut sistema = app("espia.b", &[]);
    sistema.senales.fijar(senal("app.app_del_sistema"), SI);
    let mut caso = en_memoria(sistema);
    assert!(caso.progreso().del_sistema);
    proteger(&mut caso);
    dar(&mut caso, &[quitados(false)]);
    assert!(
        caso.plan()
            .avisos
            .contains(&AvisoPlan::NoPuedesDesinstalarla)
    );
    dar(
        &mut caso,
        &[Evento::DialogoCerrado, Evento::PresenciaObservada(NO)],
    );
    assert_eq!(caso.paso(), Paso::Comprobar);
    assert!(!caso.progreso().retirada);
}

fn bloqueado(app: ObservacionApp) -> Caso {
    let mut caso = en_memoria(app);
    proteger(&mut caso);
    let activa = AccesosVistos {
        accesibilidad: SI,
        ..SIN_ACCESOS
    };
    for _ in 0..3 {
        assert_eq!(caso.plan().bloqueo, None);
        let evento = Evento::AccesosObservados {
            vistos: activa,
            segun_la_persona: true,
        };
        dar(&mut caso, &[evento]);
    }
    caso
}

#[test]
fn s10_r16_tercer_intento_bloquea() {
    for app in [mixta(), troyano("a.b", "a.nav"), app("espia.b", &[])] {
        let caso = bloqueado(app);
        assert_eq!(caso.plan().bloqueo, Some(MotivoBloqueo::Intentos));
        assert_eq!(caso.paso(), Paso::PedirAyuda);
    }
}

#[test]
fn s10_r17_ultimo_recurso() {
    let mut caso = bloqueado(mixta());
    assert!(caso.plan().ultimo_recurso.is_empty());
    dar(&mut caso, &[Evento::AyudaRecibida]);
    assert_eq!(caso.plan().ultimo_recurso, UltimoRecurso::TODOS);
    let restablecer = UltimoRecurso::Restablecer.descripcion();
    assert!(restablecer.contains("Borra todo") && restablecer.contains("copia"));
    // Si al final se quita, deja de ofrecerse.
    dar(&mut caso, &[Evento::PresenciaObservada(NO)]);
    assert!(caso.plan().ultimo_recurso.is_empty() && caso.plan().bloqueo.is_none());
}

#[test]
fn s10_r35_bloqueada_sigue_protegiendo() {
    let mut con_troyano = bloqueado(mixta());
    let mut sin_troyano = bloqueado(app("espia.b", &[]));
    for _ in 0..2 {
        let avisos = con_troyano.plan().avisos;
        assert!(avisos.contains(&AvisoPlan::NoUsarElBanco));
        assert!(avisos.contains(&AvisoPlan::SeguirSinConexion));
        assert!(avisos.contains(&AvisoPlan::CambiarClaves));
        let avisos = sin_troyano.plan().avisos;
        assert!(avisos.contains(&AvisoPlan::NoUsarElBanco));
        assert!(!avisos.contains(&AvisoPlan::SeguirSinConexion));
        // Con la ayuda ya recibida, igual.
        dar(&mut con_troyano, &[Evento::AyudaRecibida]);
        dar(&mut sin_troyano, &[Evento::AyudaRecibida]);
        dar(&mut con_troyano, &[Evento::NecesitaAyuda]);
        dar(&mut sin_troyano, &[Evento::NecesitaAyuda]);
    }
}

fn cerrada_como_retirada(almacen: &mut Memoria, nombre: &str) {
    let app = paquete(nombre);
    for evento in [
        Evento::Teme(false),
        Evento::NoLaReconoce,
        Evento::ConexionCortada,
        Evento::BancoAvisado,
        Evento::AyudaRecibida,
        Evento::ConexionCortada,
        Evento::BancoAvisado,
        Evento::OtroTelefonoListo,
        Evento::EvidenciaOmitida,
        Evento::PresenciaObservada(NO),
        Evento::CuentasRevisadas,
    ] {
        let _ = avanzar_caso(almacen, &app, evento, hoy());
    }
    let cierre = almacen.casos()[&app].progreso().cierre;
    assert_eq!(cierre, Some(Cierre::Retirada));
}

#[test]
fn s10_r18_reinstalada_revisa_instalador() {
    let mut almacen = Memoria::default();
    let informe = una_vez(vec![troyano("a.b", "a.tienda"), app("a.tienda", &[])]);
    abrir(&mut almacen, &informe, "a.b");
    cerrada_como_retirada(&mut almacen, "a.b");
    let cerrado = almacen.bytes.clone();
    actualizar_casos(&mut almacen, &informe, Caducidad::PROPUESTA).unwrap();
    assert_eq!(
        almacen.casos()[&paquete("a.b")].paso(),
        Paso::CortarConexion
    );
    let plan = plan_de_grupo(
        &informe,
        &almacen.casos(),
        &[paquete("a.b")].into(),
        &BTreeMap::new(),
    );
    let quien = plan.instaladores[&paquete("a.tienda")];
    assert_eq!(quien, InstaladorDelGrupo::PorReconocer);

    // Vuelve la misma, aunque hoy nada la señale. Con otra firma puede ser la original: no se persigue.
    let mut otra = app("a.b", &[]);
    otra.certificados_sha256 = Lectura::Presente(certificado("oficial"));
    for (app, reabre) in [(app("a.b", &[]), true), (otra, false)] {
        almacen.bytes = cerrado.clone();
        let informe = una_vez(vec![app]);
        actualizar_casos(&mut almacen, &informe, Caducidad::PROPUESTA).unwrap();
        let caso = &almacen.casos()[&paquete("a.b")];
        assert_eq!(caso.paso() != Paso::Cerrado, reabre);
        assert!(caso.visto().reglas.iter().any(|r| r.id.texto() == "TRO-01"));
    }
}

// ---- Varias apps ----------------------------------------------------------------------------------------------------

fn grupo(
    apps: Vec<ObservacionApp>,
    con_caso: &[&str],
) -> (Memoria, InformeRevision, BTreeSet<Paquete>) {
    let informe = una_vez(apps);
    let mut almacen = Memoria::default();
    for nombre in con_caso {
        abrir(&mut almacen, &informe, nombre);
    }
    let todas = con_caso.iter().map(|n| paquete(n)).collect();
    (almacen, informe, todas)
}

#[test]
fn s10_r19_orden_de_grupo() {
    let (mut almacen, informe, todas) = grupo(
        vec![troyano("a.b", "z.trae"), troyano("z.trae", "a.nav")],
        &["a.b", "z.trae"],
    );
    let plan =
        |almacen: &Memoria| plan_de_grupo(&informe, &almacen.casos(), &todas, &BTreeMap::new());
    let antes = plan(&almacen);
    assert_eq!(antes.comunes, [Paso::CortarConexion, Paso::LlamarAlBanco]);
    let pasos: Vec<_> = (antes.por_app.iter())
        .map(|p| (p.paquete.texto(), p.paso))
        .collect();
    let primero = pasos
        .iter()
        .position(|p| p.1 == PasoConcreto::Desinstalar)
        .unwrap();
    assert!(
        pasos[..primero]
            .iter()
            .all(|p| matches!(p.1, PasoConcreto::Quitar(_)))
    );
    assert!(
        pasos[..primero].iter().any(|p| p.0 == "a.b")
            && pasos[..primero].iter().any(|p| p.0 == "z.trae")
    );
    // Quien instala, antes.
    assert_eq!(
        pasos[primero..],
        [
            ("z.trae", PasoConcreto::Desinstalar),
            ("a.b", PasoConcreto::Desinstalar)
        ]
    );
    // Proteger, una sola vez para las dos.
    for evento in [Evento::ConexionCortada, Evento::BancoAvisado] {
        avanzar_grupo(&mut almacen, &todas, evento, hoy()).unwrap();
    }
    assert!(plan(&almacen).comunes.is_empty());
    assert!(
        almacen
            .casos()
            .values()
            .all(|c| c.paso() == Paso::GuardarEvidencia)
    );
    // Lo que es de cada app no se puede dar por todas.
    let individual = avanzar_grupo(&mut almacen, &todas, Evento::EvidenciaOmitida, hoy());
    assert_eq!(individual, Err(ErrorCaso::FueraDeLugar));
}

#[test]
fn s10_r20_instalador_sin_hallazgo() {
    let (almacen, informe, todas) = grupo(
        vec![
            troyano("a.b", "z.trae"),
            app("z.trae", &["instalar_apps.concedido"]),
        ],
        &["a.b"],
    );
    let trae = paquete("z.trae");
    for (respuesta, esperado) in [
        (None, InstaladorDelGrupo::PorReconocer),
        (
            Some(SobreElInstalador::LaReconoce),
            InstaladorDelGrupo::Reconocida,
        ),
        (
            Some(SobreElInstalador::NoLaReconoce),
            InstaladorDelGrupo::NoReconocida,
        ),
    ] {
        let respuestas = respuesta.map(|r| (trae.clone(), r)).into_iter().collect();
        let plan = plan_de_grupo(&informe, &almacen.casos(), &todas, &respuestas);
        assert_eq!(plan.instaladores[&trae], esperado);
        let suyos: Vec<_> = plan.por_app.iter().filter(|p| p.paquete == trae).collect();
        let desconocida = esperado == InstaladorDelGrupo::NoReconocida;
        assert_eq!(plan.comunes.contains(&Paso::PedirAyuda), desconocida);
        assert_eq!(suyos.len(), usize::from(desconocida));
        assert!(
            suyos
                .iter()
                .all(|p| p.paso == PasoConcreto::QuitarInstalacion)
        );
        if desconocida {
            let orden = |paso| plan.por_app.iter().position(|p| p.paso == paso);
            assert!(orden(PasoConcreto::QuitarInstalacion) < orden(PasoConcreto::Desinstalar));
        }
    }
}

#[test]
fn s10_r21_instalador_retirado() {
    let mut t = Telefono::nuevo();
    t.dia(1, vec![troyano("a.b", "z.trae"), app("z.trae", &[])]);
    // Al desinstalarla, Android deja de nombrarla.
    let informe = t.dia(
        5,
        vec![sin_origen(
            troyano("a.b", "z.trae"),
            Motivo::RestringidoPorSistema,
        )],
    );
    let mut almacen = Memoria::default();
    abrir(&mut almacen, &informe, "a.b");
    let todas = [paquete("a.b")].into();
    let plan = plan_de_grupo(&informe, &almacen.casos(), &todas, &BTreeMap::new());
    assert_eq!(
        plan.instaladores[&paquete("z.trae")],
        InstaladorDelGrupo::YaNoEsta
    );
    assert!(
        InstaladorDelGrupo::YaNoEsta
            .descripcion()
            .contains("no resuelve")
    );
    assert_ne!(almacen.casos()[&paquete("a.b")].paso(), Paso::Cerrado);
}

// ---- Guardado y evidencia -------------------------------------------------------------------------------------------

#[test]
fn s10_r22_continua_tras_cierre() {
    let informe = una_vez(vec![mixta()]);
    let app = paquete("espia.mixta");
    let mut almacen = Memoria::default();
    abrir(&mut almacen, &informe, "espia.mixta");
    for evento in [
        Evento::Teme(false),
        Evento::AyudaRecibida,
        Evento::BancoAvisado,
        Evento::ConexionCortada,
        Evento::OtroTelefonoListo,
        Evento::EvidenciaOmitida,
        quitados(false),
        Evento::DialogoCerrado,
    ] {
        let antes = almacen.bytes.clone();
        almacen.falla = true;
        let error = avanzar_caso(&mut almacen, &app, evento, hoy());
        assert_eq!(error, Err(ErrorCaso::Almacen(ErrorAlmacen::Escritura)));
        assert_eq!(almacen.bytes, antes);
        almacen.falla = false;
        let devuelto = avanzar_caso(&mut almacen, &app, evento, hoy()).unwrap();
        // El proceso muere aquí: lo guardado es lo mismo que se enseñó.
        assert_eq!(almacen.casos()[&app], devuelto);
    }
    // Al volver se mira el teléfono: recuperó la accesibilidad.
    let vistos = AccesosVistos {
        accesibilidad: SI,
        ..SIN_ACCESOS
    };
    let caso = retomar_caso(&mut almacen, &app, SI, vistos, hoy()).unwrap();
    assert_eq!(caso.paso(), Paso::Comprobar);
}

#[test]
fn s10_r23_evidencia_opcional() {
    for app in [
        mixta(),
        troyano("a.b", "a.nav"),
        app("espia.b", &[]),
        acc_03("a.b", "a.nav"),
    ] {
        let mut caso = en_memoria(app);
        proteger(&mut caso);
        assert_eq!(caso.evidencia(), None);
        // Llega un dato nuevo: no se vuelve a pedir ni se repiten los accesos.
        dar(&mut caso, &[quitados(false)]);
        let antes = caso.clone();
        let nueva = Evidencia {
            fecha: hoy(),
            version_codigo: Some(99),
            certificados: None,
            instalador: None,
            origen: Origen::Otro,
            permisos: Permisos::new(),
            reglas: BTreeSet::new(),
        };
        caso.completar_evidencia(nueva, hoy());
        assert_eq!(caso, antes);
        dar(
            &mut caso,
            &[
                Evento::DialogoCerrado,
                Evento::PresenciaObservada(NO),
                Evento::CuentasRevisadas,
            ],
        );
        assert_eq!(caso.progreso().cierre, Some(Cierre::Retirada));
    }
}

#[test]
fn s10_r23_aviso_antes_de_guardar() {
    let planes = PlanesActivos::de_laboratorio();
    for observada in [
        app("espia.b", &[]),
        mixta(),
        app("supervision.b", &[]),
        app("doble.b", &[]),
        duda(troyano("a.b", "a.nav"), "app.sin_icono_visible"),
    ] {
        let nombre = observada.paquete.clone();
        let mut t = Telefono::nuevo();
        let informe = t.dia(20, vec![observada]);
        let mut almacen = Memoria::default();
        let sin = abrir_caso(
            &mut almacen,
            &planes,
            &informe,
            &nombre,
            Guardado::SinPreguntar,
        );
        assert_eq!(sin, Err(ErrorCaso::FaltaAviso), "{nombre:?}");
        // Lo rechaza: sigue los consejos y no se escribe nada.
        let mut caso = caso_sin_guardar(&planes, &informe, &Casos::new(), &nombre).unwrap();
        proteger(&mut caso);
        actualizar_casos(&mut almacen, &informe, Caducidad::PROPUESTA).unwrap();
        assert_eq!((almacen.escrituras, almacen.bytes.as_ref()), (0, None));
        let base = String::from_utf8(t.base.unwrap()).unwrap();
        for regla in laboratorio().reglas() {
            assert!(!base.contains(regla.id.texto()), "{}", regla.id);
        }
        // Lo acepta.
        let con = abrir_caso(&mut almacen, &planes, &informe, &nombre, Guardado::Aceptado);
        assert!(!con.unwrap().falta_aceptar_guardar());
    }
    // Un caso que empieza sin sospecha y empeora: hay que decirlo entonces.
    let mut almacen = Memoria::default();
    let informe = una_vez(vec![troyano("a.b", "a.nav")]);
    let app = paquete("a.b");
    abrir_caso(
        &mut almacen,
        &planes,
        &informe,
        &app,
        Guardado::SinPreguntar,
    )
    .unwrap();
    let peor = una_vez(vec![con(
        troyano("a.b", "a.nav"),
        &["app.sin_icono_visible"],
    )]);
    actualizar_casos(&mut almacen, &peor, Caducidad::PROPUESTA).unwrap();
    let caso = almacen.casos()[&app].clone();
    assert!(caso.plan().avisos.contains(&AvisoPlan::SeGuardaAqui));
    let caso = avanzar_caso(&mut almacen, &app, Evento::AceptaGuardar, hoy()).unwrap();
    assert!(!caso.plan().avisos.contains(&AvisoPlan::SeGuardaAqui));
}

#[test]
fn s10_r23_caso_sin_evidencia() {
    let mut almacen = Memoria::default();
    let informe = una_vez(vec![troyano("a.b", "a.nav")]);
    let app = paquete("a.b");
    abrir(&mut almacen, &informe, "a.b");
    assert!(!almacen.texto().contains("a.nav") && !almacen.texto().contains("origen"));
    for evento in [Evento::ConexionCortada, Evento::BancoAvisado] {
        avanzar_caso(&mut almacen, &app, evento, hoy()).unwrap();
    }
    // Decir que se entregó sin haberla guardado no vale.
    let sin_nada = avanzar_caso(&mut almacen, &app, Evento::EvidenciaEntregada, hoy());
    assert_eq!(sin_nada, Err(ErrorCaso::FueraDeLugar));
    // Con ella, el instalador consta. Si cambia de idea, se borra.
    guardar_evidencia(&mut almacen, &informe, &app).unwrap();
    assert!(almacen.texto().contains("a.nav"));
    avanzar_caso(&mut almacen, &app, Evento::EvidenciaOmitida, hoy()).unwrap();
    assert!(!almacen.texto().contains("a.nav"));
    // Sin evidencia, una regla nueva lo reabre como siempre.
    avanzar_caso(&mut almacen, &app, Evento::Conservar, hoy()).unwrap();
    avanzar_caso(&mut almacen, &app, Evento::LaPidio(Quien::Nadie), hoy()).unwrap();
    let peor = una_vez(vec![con(
        troyano("a.b", "a.nav"),
        &["app.sin_icono_visible"],
    )]);
    actualizar_casos(&mut almacen, &peor, Caducidad::PROPUESTA).unwrap();
    let caso = &almacen.casos()[&app];
    assert_ne!(caso.paso(), Paso::Cerrado);
    assert_eq!(caso.evidencia(), None);
}

/// Escritos con el formato de la entrega 3, en cada punto del camino. Uno que no se leyera los perdería todos.
#[test]
fn s10_r22_abre_los_casos_antiguos() {
    let caso = |ruta: &str,
                troyano: bool,
                hechos: &str,
                cierre: &str,
                retirada: bool,
                intentos: u8| {
        format!(
            r#"{{"contrato":1,"tipo":"casos_respuesta","casos":[{{"paquete":"a.troyano","abierto":"2026-12-26","actualizado":"2026-12-26","ruta":"{ruta}","troyano":{troyano},"hechos":[{hechos}],"cierre":{cierre},"retirada":{retirada},"accesos_sin_comprobar":false,"intentos":{intentos},"evidencia":{{"fecha":"2026-12-26","version_codigo":7,"certificados_sha256":["{0}"],"instalador":"pe.ejemplo.tienda","origen":"otro","declarados":{{"si":[],"no":[]}},"concedidos":{{"si":[],"no":[]}},"reglas":[{{"id":"TRO-01","version":2}}]}},"visto":{{"version_codigo":7,"certificados_sha256":["{0}"],"declarados":{{"si":[],"no":[]}},"concedidos":{{"si":[],"no":[]}},"reglas":[{{"id":"TRO-01","version":2}}],"detras":[]}}}}]}}"#,
            "ab".repeat(32)
        )
    };
    let banco = r#""cortar_conexion","llamar_al_banco""#;
    let ayuda = r#""pedir_ayuda","cortar_conexion","llamar_al_banco","usar_otro_telefono","guardar_evidencia""#;
    for (texto, paso) in [
        (
            caso("troyano", true, "", "null", false, 0),
            Paso::CortarConexion,
        ),
        (
            caso("troyano", true, banco, "null", false, 0),
            Paso::GuardarEvidencia,
        ),
        (
            caso(
                "troyano",
                true,
                &format!("{banco},\"guardar_evidencia\",\"quitar_accesos\""),
                "null",
                false,
                1,
            ),
            Paso::Desinstalar,
        ),
        (
            caso(
                "troyano",
                true,
                &format!("{banco},\"guardar_evidencia\""),
                "\"retirada\"",
                true,
                0,
            ),
            Paso::Cerrado,
        ),
        (
            caso("reconocer", false, "", "\"conservada\"", false, 0),
            Paso::Cerrado,
        ),
        (
            caso("reconocer", false, "", "null", false, 0),
            Paso::Reconocer,
        ),
        (
            caso(
                "reconocer",
                false,
                r#""reconocer","pedir_ayuda","usar_otro_telefono","guardar_evidencia""#,
                "null",
                false,
                0,
            ),
            Paso::QuitarAccesos,
        ),
        (
            caso("pedir_ayuda", true, ayuda, "null", false, 2),
            Paso::QuitarAccesos,
        ),
        (
            caso(
                "pedir_ayuda",
                true,
                &ayuda.replace(r#""pedir_ayuda","#, ""),
                "null",
                false,
                3,
            ),
            Paso::PedirAyuda,
        ),
    ] {
        let mut bytes = texto.into_bytes();
        let mut leidos = leer_casos(&bytes);
        if leidos.is_err() {
            bytes.push(b'\n');
            leidos = leer_casos(&bytes);
        }
        let leidos = leidos.unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&bytes)));
        let caso = &leidos[&paquete("a.troyano")];
        assert_eq!(caso.paso(), paso);
        if caso.progreso().intentos == 3 {
            assert_eq!(caso.plan().bloqueo, Some(MotivoBloqueo::Intentos));
        }
        assert!(caso.evidencia().is_some());
    }
}

#[test]
fn s10_r25_recuperar_sin_promesas() {
    let recuperar = Paso::RecuperarCuentas.descripcion();
    assert!(recuperar.contains("claves") && recuperar.contains("desde otro teléfono"));
    let reconectar = AvisoPlan::Reconectar.descripcion();
    assert!(reconectar.contains("solo después de cambiar las claves"));
    let textos = (Paso::TODOS.iter().map(|p| p.descripcion()))
        .chain(Cierre::TODOS.iter().map(|c| c.descripcion()))
        .chain(AvisoPlan::TODOS.iter().map(|a| a.descripcion()))
        .chain(UltimoRecurso::TODOS.iter().map(|u| u.descripcion()))
        .chain(MotivoBloqueo::TODOS.iter().map(|m| m.descripcion()))
        .chain(InstaladorDelGrupo::TODOS.iter().map(|i| i.descripcion()));
    for texto in textos {
        for promesa in ["limpio", "limpia", "seguro o", "protegido", "a salvo del"] {
            let pregunta = texto.contains("no estoy segura o seguro");
            assert!(pregunta || !texto.contains(promesa), "{texto}");
        }
        assert!(!texto.contains("MDM"), "{texto}");
    }
}

#[test]
fn s10_r27_abandonar_no_calma() {
    let informe = una_vez(vec![mixta()]);
    let mut almacen = Memoria::default();
    abrir(&mut almacen, &informe, "espia.mixta");
    assert_eq!(una_vez(vec![mixta()]), informe);
    actualizar_casos(&mut almacen, &informe, Caducidad::PROPUESTA).unwrap();
    assert_eq!(
        almacen.casos()[&paquete("espia.mixta")].paso(),
        Paso::PedirAyuda
    );
}

#[test]
fn s10_r36_sin_canal_no_hay_planes() {
    let dia = hoy();
    assert_eq!(PlanesActivos::con_canales(vec![]), None);
    for (nombre, telefono) in [
        ("", "123"),
        ("Ayuda", ""),
        ("Ayuda", "12"),
        ("Ayuda", "llamar"),
        ("Ayuda", "+"),
    ] {
        assert_eq!(CanalDeAyuda::nuevo(nombre, telefono, dia), None);
    }
    // Un número inventado para la prueba, no un teléfono de ayuda.
    let canal = CanalDeAyuda::nuevo("Prueba", "000", dia).unwrap();
    let planes = PlanesActivos::con_canales(vec![canal.clone()]).unwrap();
    assert_eq!(planes.canales(), [canal]);
    // Las reglas se compilan igual, y las guías de cada hallazgo siguen ahí.
    compilar(&archivos())
        .unwrap()
        .para(reglas::Canal::Publicacion)
        .unwrap();
    assert!(!Guia::Prudente.pasos().is_empty());
}

// ---- Lo que encontraron los revisores --------------------------------------------------------------------------------

/// Persona ciega con un lector de pantalla de fuera de Google Play: cumple lo mismo que un troyano.
#[test]
fn s10_r34_no_apagar_un_lector_de_pantalla_sin_avisar() {
    let mut caso = en_memoria(troyano("a.lector", "a.tienda"));
    proteger(&mut caso);
    let plan = caso.plan();
    assert!(plan.avisos.contains(&AvisoPlan::SiLaNecesitas) && plan.puede_conservarla);
    dar(
        &mut caso,
        &[Evento::Conservar, Evento::LaPidio(Quien::Nadie)],
    );
    // Se queda con ella, pero no se le dice que ya puede usar el banco aquí.
    let avisos = caso.plan().avisos;
    assert_eq!(avisos, [AvisoPlan::NoUsarElBanco].into());
}

#[test]
fn s10_r32_llamada_en_curso() {
    let mut caso = en_memoria(mixta());
    let plan = caso.plan();
    assert!(plan.preguntar_si_hay_alguien && plan.avisos.contains(&AvisoPlan::Cuelga));
    dar(&mut caso, &[Evento::HayAlguien(true), Evento::Teme(false)]);
    assert_eq!(caso.paso(), Paso::CortarConexion);
    assert!(!caso.plan().preguntar_si_hay_alguien);
    // Pedir ayuda siempre puede ir antes.
    dar(&mut caso, &[Evento::NecesitaAyuda]);
    assert_eq!(caso.paso(), Paso::PedirAyuda);
    assert!(
        Paso::LlamarAlBanco
            .descripcion()
            .contains("número de tu tarjeta")
    );
}

#[test]
fn s10_r35_cerrar_no_tranquiliza() {
    let mut caso = en_memoria(mixta());
    proteger(&mut caso);
    dar(&mut caso, &[Evento::SeguridadSeEncarga]);
    let avisos = caso.plan().avisos;
    for aviso in [
        AvisoPlan::NoUsarElBanco,
        AvisoPlan::SeguirSinConexion,
        AvisoPlan::CambiarClaves,
        AvisoPlan::ClavesCompartidas,
    ] {
        assert!(avisos.contains(&aviso), "{aviso:?}");
    }
    assert!(!Paso::Cerrado.descripcion().contains("Nada"));
}

#[test]
fn s10_r25_claves_y_reconexion() {
    for (app, cortada, vigilada) in [
        (mixta(), true, true),
        (troyano("a.b", "a.nav"), true, false),
        (app("espia.b", &[]), false, true),
    ] {
        let mut caso = bloqueado(app);
        dar(&mut caso, &[Evento::AyudaRecibida]);
        let _ = caso.aplicar(Evento::OtroTelefonoListo, hoy());
        dar(
            &mut caso,
            &[
                quitados(false),
                Evento::DialogoCerrado,
                Evento::DiceQueNoEsta,
            ],
        );
        let plan = caso.plan();
        assert_eq!(plan.paso, Paso::RecuperarCuentas);
        assert_eq!(plan.avisos.contains(&AvisoPlan::Reconectar), cortada);
        // Un troyano que se bloqueó pasó a pedir ayuda, y ya cuenta que puedan notarlo.
        assert!(plan.avisos.contains(&AvisoPlan::ClavesCompartidas) || !vigilada);
        // Nada que contradiga: ni bloqueada ni «sigue sin conexión».
        assert_eq!(plan.bloqueo, None);
        assert!(!plan.avisos.contains(&AvisoPlan::SeguirSinConexion));
    }
}

#[test]
fn s10_r33_sin_otro_telefono_no_atrapa() {
    let mut caso = en_memoria(app("espia.b", &[]));
    dar(&mut caso, &[Evento::AyudaRecibida, Evento::SinOtroTelefono]);
    assert_eq!(caso.paso(), Paso::GuardarEvidencia);
    assert!(caso.plan().avisos.contains(&AvisoPlan::OtraVia));
}

#[test]
fn s10_r03_supervision_dice_que_podra_conservarla() {
    let mut caso = en_memoria(app("supervision.b", &[]));
    assert!(caso.plan().avisos.contains(&AvisoPlan::PodrasConservarla));
    dar(&mut caso, &[Evento::AyudaRecibida]);
    assert!(caso.plan().puede_conservarla);
}

// ---- Evasiones ------------------------------------------------------------------------------------------------------

#[test]
fn s10_r13_evasion_recupera_accesos() {
    let mut caso = en_memoria(mixta());
    proteger(&mut caso);
    dar(&mut caso, &[quitados(false)]);
    let otra_vez = AccesosVistos {
        notificaciones: SI,
        ..SIN_ACCESOS
    };
    let evento = Evento::AccesosObservados {
        vistos: otra_vez,
        segun_la_persona: false,
    };
    dar(&mut caso, &[evento]);
    assert_eq!(
        (caso.paso(), caso.progreso().intentos),
        (Paso::QuitarAccesos, 1)
    );
}

#[test]
fn s10_r22_evasion_cambia_de_nombre() {
    let mut almacen = Memoria::default();
    abrir(&mut almacen, &una_vez(vec![mixta()]), "espia.mixta");
    let mut otra = mixta();
    otra.etiqueta = Lectura::Presente("Ajustes".to_owned());
    actualizar_casos(&mut almacen, &una_vez(vec![otra]), Caducidad::PROPUESTA).unwrap();
    assert_eq!(almacen.casos().len(), 1);
    assert_eq!(
        almacen.casos()[&paquete("espia.mixta")].paso(),
        Paso::PedirAyuda
    );
}

// ---- Propiedades ----------------------------------------------------------------------------------------------------

fn evento() -> impl Strategy<Value = Evento> {
    use Evento::*;
    let valor = || prop_oneof![Just(SI), Just(NO), Just(Lectura::NoComprobable(DUDA))];
    prop_oneof![
        prop::sample::select(vec![
            LaReconoce,
            NoLaReconoce,
            AyudaRecibida,
            ConexionCortada,
            BancoAvisado,
            OtroTelefonoListo,
            SinOtroTelefono,
            AceptaGuardar,
            EvidenciaOmitida,
            DialogoCerrado,
            DiceQueNoEsta,
            CuentasRevisadas,
            NecesitaAyuda,
        ]),
        any::<bool>().prop_map(Teme),
        any::<bool>().prop_map(HayAlguien),
        prop::sample::select(Quien::TODOS).prop_map(LaPidio),
        prop::sample::select(MotivoBloqueo::TODOS).prop_map(NoSePuede),
        valor().prop_map(PresenciaObservada),
        (valor(), valor(), valor(), valor(), any::<bool>()).prop_map(|(a, b, c, d, dice)| {
            AccesosObservados {
                vistos: AccesosVistos {
                    accesibilidad: a,
                    administrador: b,
                    notificaciones: c,
                    superposicion: d,
                },
                segun_la_persona: dice,
            }
        }),
    ]
}

fn cualquier_caso() -> impl Strategy<Value = Caso> {
    let apps = vec![
        mixta(),
        nfc(),
        acc_03("a.b", "a.nav"),
        app("espia.b", &[]),
        app("doble.b", &[]),
        app("supervision.b", &[]),
        troyano("a.b", "a.nav"),
        app("familia.b", &[]),
        app("nombre.b", &[]),
    ];
    let casos: Vec<_> = apps
        .into_iter()
        .filter(|a| {
            !una_vez(vec![a.clone()]).apps[0]
                .resultado
                .hallazgos
                .is_empty()
        })
        .map(en_memoria)
        .collect();
    (
        prop::sample::select(casos),
        prop::collection::vec(evento(), 0..40),
    )
        .prop_map(|(mut caso, eventos)| {
            for evento in eventos {
                let _ = caso.aplicar(evento, hoy());
            }
            caso
        })
}

proptest! {
    #[test]
    fn s10_r04_nunca_empieza_por_retirar(caso in cualquier_caso()) {
        let p = caso.progreso();
        let tocar = matches!(caso.paso(), Paso::QuitarAccesos | Paso::Desinstalar | Paso::Comprobar);
        // Se llega con ayuda o, si es solo un troyano, con el banco avisado.
        prop_assert!(!tocar || p.hechos.contains(&Paso::PedirAyuda) || p.hechos.contains(&Paso::LlamarAlBanco));
        prop_assert!(!tocar || !p.camino.troyano() || p.hechos.contains(&Paso::CortarConexion));
    }

    #[test]
    fn s10_r07_ayuda_siempre(caso in cualquier_caso()) {
        prop_assume!(caso.paso() != Paso::Cerrado);
        let mut otro = caso;
        prop_assert!(otro.aplicar(Evento::NecesitaAyuda, hoy()).is_ok());
        prop_assert_eq!(otro.paso(), Paso::PedirAyuda);
    }

    #[test]
    fn s10_r17_solo_tras_bloqueo_y_ayuda(caso in cualquier_caso()) {
        let plan = caso.plan();
        if !plan.ultimo_recurso.is_empty() {
            prop_assert!(plan.bloqueo.is_some());
            prop_assert!(caso.progreso().hechos.contains(&Paso::PedirAyuda));
        }
        // Mientras no se quite, cortar la conexión está a la vista si puede ser un troyano.
        let falta = caso.progreso().camino.troyano() && !caso.progreso().hechos.contains(&Paso::CortarConexion);
        let responde = matches!(plan.paso, Paso::Cerrado | Paso::Reconocer | Paso::QuienLaPidio);
        prop_assert!(!falta || responde || plan.paso == Paso::CortarConexion || plan.tambien.contains(&Paso::CortarConexion));
    }

    #[test]
    fn s10_r24_borrar_siempre(caso in cualquier_caso()) {
        let nombre = caso.paquete.clone();
        let mut almacen = Memoria::default();
        almacen.guardar(&[(nombre.clone(), caso.clone())].into()).unwrap();
        prop_assert_eq!(&almacen.casos()[&nombre], &caso);
        borrar_caso(&mut almacen, &nombre).unwrap();
        prop_assert_eq!(almacen.bytes, None);
    }
}
