//! S02: de accesos técnicos a ocho capacidades.
#![allow(missing_docs, clippy::unwrap_used, clippy::indexing_slicing)]

use std::collections::{BTreeMap, BTreeSet};

use dominio::CapacidadReal::*;
use dominio::CapacidadServicio::{Captura, Gestos, LeerVentana};
use dominio::*;
use proptest::prelude::*;

const SI: Valor = Lectura::Presente(());
const NO: Valor = Lectura::Ausente;
const DUDA: Valor = Lectura::NoComprobable(Motivo::ErrorLectura);

fn paquete(texto: &str) -> Paquete {
    Paquete::nuevo(texto).unwrap()
}

/// App con todo leído y nada presente, salvo lo que se nombra.
fn app(presentes: &[&str]) -> ObservacionApp {
    let mut senales = Senales::default();
    for id in IdSenal::todas().filter(|s| s.ambito() == Ambito::App && !s.es_derivada()) {
        senales.fijar(
            id,
            if presentes.contains(&&*id.nombre()) {
                SI
            } else {
                NO
            },
        );
    }
    ObservacionApp {
        paquete: paquete("pe.ejemplo.app"),
        version_codigo: Lectura::Presente(1),
        etiqueta: Lectura::Ausente,
        instalador: Lectura::Ausente,
        iniciador: Lectura::Ausente,
        certificados_anteriores: Lectura::Ausente,
        iniciador_certificados_sha256: Lectura::Ausente,
        certificados_sha256: DUDA_HUELLAS,
        certificados_sha1: Lectura::NoComprobable(Motivo::ErrorLectura),
        senales,
        instalacion: dominio::InstalacionApp::default(),
        visible: Default::default(),
        detalle: DetalleAccesos {
            accesibilidad: Lectura::Presente(DetalleAccesibilidad {
                servicios: vec![],
                omitidos: 0,
            }),
            nfc: DetalleNfc {
                permiso: NO,
                categorias: Lectura::Ausente,
                elegida_para_pagar: NO,
            },
        },
    }
}

const DUDA_HUELLAS: Lectura<BTreeSet<HuellaSha256>> = Lectura::NoComprobable(Motivo::ErrorLectura);

fn fijar(app: &mut ObservacionApp, senal: &str, valor: Valor) {
    app.senales
        .fijar(IdSenal::desde_nombre(senal).unwrap(), valor);
}

fn configuracion(
    capacidades: &[CapacidadServicio],
    eventos: &[EventoServicio],
) -> ConfiguracionServicio {
    ConfiguracionServicio {
        capacidades: capacidades.iter().copied().collect(),
        eventos: eventos.iter().copied().collect(),
        objetivo: Lectura::Presente(Objetivo::Todas),
        herramienta: NO,
    }
}

fn servicio(
    autorizado: Valor,
    manifiesto: ConfiguracionServicio,
    enlazada: Lectura<ConfiguracionServicio>,
) -> ServicioAccesibilidad {
    ServicioAccesibilidad {
        autorizado,
        manifiesto: Lectura::Presente(manifiesto),
        enlazada,
    }
}

const ACCESIBILIDAD: [&str; 3] = [
    "accesibilidad.declarado",
    "accesibilidad.concedido",
    "accesibilidad.activo",
];

/// App con un servicio en marcha, configurado como dice su manifiesto.
fn con_servicio(capacidades: &[CapacidadServicio], eventos: &[EventoServicio]) -> ObservacionApp {
    let c = configuracion(capacidades, eventos);
    con_servicios(
        &ACCESIBILIDAD,
        vec![servicio(SI, c.clone(), Lectura::Presente(c))],
    )
}

fn con_servicios(senales: &[&str], servicios: Vec<ServicioAccesibilidad>) -> ObservacionApp {
    let mut app = app(senales);
    app.detalle.accesibilidad = Lectura::Presente(DetalleAccesibilidad {
        servicios,
        omitidos: 0,
    });
    app
}

fn perfil(app: &ObservacionApp) -> Perfil {
    Perfil::nuevo(app, None)
}

fn si(alcance: Alcance, raices: &[Raiz]) -> NivelReal {
    NivelReal::Si {
        alcance,
        raices: raices.iter().copied().collect(),
    }
}

fn alcance(nivel: &NivelReal) -> Option<Alcance> {
    match nivel {
        NivelReal::Si { alcance, .. } => Some(*alcance),
        _ => None,
    }
}

const RAIZ: Raiz = Raiz::Acceso(Capacidad::Accesibilidad);

fn cualquier_valor() -> impl Strategy<Value = Valor> {
    prop_oneof![Just(SI), Just(NO), Just(DUDA)]
}

fn cualquier_configuracion() -> impl Strategy<Value = ConfiguracionServicio> {
    (
        proptest::sample::subsequence(CapacidadServicio::TODOS, 0..=7),
        proptest::sample::subsequence(EventoServicio::TODOS, 0..=4),
    )
        .prop_map(|(c, e)| configuracion(&c, &e))
}

fn cualquier_servicio() -> impl Strategy<Value = ServicioAccesibilidad> {
    let lectura = || {
        prop_oneof![
            3 => cualquier_configuracion().prop_map(Lectura::Presente),
            1 => Just(Lectura::Ausente),
            1 => Just(Lectura::NoComprobable(Motivo::ErrorLectura)),
        ]
    };
    (cualquier_valor(), lectura(), lectura()).prop_map(|(autorizado, manifiesto, enlazada)| {
        ServicioAccesibilidad {
            autorizado,
            manifiesto,
            enlazada,
        }
    })
}

fn cualquier_app() -> impl Strategy<Value = ObservacionApp> {
    let cuantas = app(&[]).senales.iter().count();
    (
        prop::collection::vec(cualquier_valor(), cuantas),
        prop::option::of(prop::collection::vec(cualquier_servicio(), 0..4)),
        cualquier_valor(),
    )
        .prop_map(|(valores, servicios, permiso)| {
            let mut app = app(&[]);
            let ids: Vec<_> = app.senales.iter().map(|(id, _)| id).collect();
            for (id, valor) in ids.into_iter().zip(valores) {
                app.senales.fijar(id, valor);
            }
            app.detalle.accesibilidad =
                servicios.map_or(Lectura::NoComprobable(Motivo::ErrorLectura), |servicios| {
                    Lectura::Presente(DetalleAccesibilidad {
                        servicios,
                        omitidos: 0,
                    })
                });
            app.detalle.nfc.permiso = permiso;
            app
        })
}

fn niveles(perfil: &Perfil) -> Vec<(CapacidadReal, &NivelReal)> {
    perfil
        .capacidades
        .iter()
        .flat_map(|(&c, e)| [&e.declarada, &e.concedida, &e.activa].map(|n| (c, n)))
        .collect()
}

proptest! {
    #[test]
    fn s02_r01_siempre_ocho(app in cualquier_app()) {
        let perfil = perfil(&app);
        prop_assert_eq!(perfil.capacidades.len(), 8);
        for (c, nivel) in niveles(&perfil) {
            if let NivelReal::Si { raices, .. } = nivel {
                prop_assert!(!raices.is_empty(), "{:?}", c);
            }
        }
    }

    #[test]
    fn s02_r02_ilegible_no_es_ausente(app in cualquier_app(), cual in any::<prop::sample::Index>()) {
        let antes = perfil(&app);
        let mut ciega = app.clone();
        let ids: Vec<_> = app.senales.iter().map(|(id, _)| id).collect();
        ciega.senales.fijar(ids[cual.index(ids.len())], DUDA);
        for ((c, a), (_, b)) in niveles(&antes).into_iter().zip(niveles(&perfil(&ciega))) {
            prop_assert!(*b != NivelReal::No || *a == NivelReal::No, "{:?}: {:?} pasó a no", c, a);
        }
    }

    #[test]
    fn s02_r02_sin_detalle_no_aparece_ningun_no(app in cualquier_app()) {
        let mut ciega = app.clone();
        ciega.detalle.accesibilidad = Lectura::NoComprobable(Motivo::ErrorLectura);
        if app.senales.valor(IdSenal::Capacidad(Capacidad::Accesibilidad, Nivel::Activo)) == SI {
            for (c, estado) in perfil(&ciega).capacidades {
                let ajena = matches!(c, InstalarApps | Ocultarse | UsarNfc);
                prop_assert!(ajena || estado.activa != NivelReal::No, "{:?}", c);
            }
        }
    }

    #[test]
    fn s02_r18_orden_indiferente(app in cualquier_app()) {
        let mut otra = app.clone();
        if let Lectura::Presente(d) = &mut otra.detalle.accesibilidad {
            d.servicios.reverse();
        }
        prop_assert_eq!(perfil(&app), perfil(&otra));
    }
}

#[test]
fn s02_r03_tabla_de_fuentes() {
    use Alcance::Total;
    use NivelReal::{NoAplica, NoComprobable};
    let restringido = || NoComprobable(Motivo::RestringidoPorSistema);
    let raiz = |c| vec![Raiz::Acceso(c)];
    // Cada acceso concedido, con lo que se espera de su capacidad en los tres niveles.
    for (acceso, capacidad, de, activa) in [
        ("sms", InterceptarCodigos, Capacidad::Sms, false),
        (
            "notificaciones",
            InterceptarCodigos,
            Capacidad::Notificaciones,
            true,
        ),
        (
            "superposicion",
            CubrirOtrasApps,
            Capacidad::Superposicion,
            false,
        ),
        (
            "instalar_apps",
            InstalarApps,
            Capacidad::InstalarApps,
            false,
        ),
        (
            "administrador",
            ImpedirSuRetirada,
            Capacidad::Administrador,
            true,
        ),
    ] {
        let nombres = ["declarado", "concedido", "activo"].map(|n| format!("{acceso}.{n}"));
        let mut a = app(&[&nombres[0], &nombres[1]]);
        fijar(
            &mut a,
            &nombres[2],
            if activa {
                SI
            } else {
                Lectura::NoComprobable(Motivo::RestringidoPorSistema)
            },
        );
        let p = perfil(&a);
        let e = &p.capacidades[&capacidad];
        assert_eq!(e.declarada, si(Total, &raiz(de)), "{acceso}");
        assert_eq!(e.concedida, si(Total, &raiz(de)), "{acceso}");
        let esperada = if activa {
            si(Total, &raiz(de))
        } else {
            restringido()
        };
        assert_eq!(e.activa, esperada, "{acceso}");
        // Solo pedirlo no lo concede.
        let p = perfil(&app(&[&nombres[0]]));
        assert_eq!(p.capacidades[&capacidad].concedida, NivelReal::No);
        assert_eq!(p.capacidades[&capacidad].activa, NivelReal::No);
    }
    for (caps, eventos, capacidad, esperado) in [
        (&[LeerVentana][..], &[][..], LeerPantalla, Total),
        (&[Captura], &[], LeerPantalla, Total),
        (
            &[],
            &[EventoServicio::Texto],
            LeerPantalla,
            Alcance::Parcial,
        ),
        (&[Gestos], &[], TocarPorLaPersona, Total),
        (&[], &[], TocarPorLaPersona, Alcance::Parcial),
        (&[Captura], &[], InterceptarCodigos, Total),
        (&[], &[], CubrirOtrasApps, Total),
        (&[], &[], ImpedirSuRetirada, Total),
    ] {
        let p = perfil(&con_servicio(caps, eventos));
        let e = &p.capacidades[&capacidad];
        for nivel in [&e.declarada, &e.concedida, &e.activa] {
            assert_eq!(*nivel, si(esperado, &[RAIZ]), "{capacidad:?} {caps:?}");
        }
    }
    let oculta = perfil(&app(&["app.sin_icono_visible"]));
    assert_eq!(
        oculta.capacidades[&Ocultarse].activa,
        si(Total, &[Raiz::Apariencia])
    );
    let del_sistema = perfil(&app(&["app.sin_icono_visible", "app.app_del_sistema"]));
    assert_eq!(del_sistema.capacidades[&Ocultarse].activa, NoAplica);
    let emula = perfil(&app(&["app.emula_tarjeta_nfc"]));
    assert_eq!(emula.nfc.emular.declarada, si(Total, &[Raiz::Nfc]));
    assert_eq!(emula.nfc.emular.concedida, NoAplica);
    assert_eq!(emula.nfc.emular.activa, restringido());
    assert_eq!(emula.nfc.leer.declarada, NivelReal::No);
}

#[test]
fn s02_r03_pulsar_sin_pedir_gestos() {
    let p = perfil(&con_servicio(&[LeerVentana], &[]));
    assert_eq!(
        alcance(&p.capacidades[&TocarPorLaPersona].activa),
        Some(Alcance::Total)
    );
}

#[test]
fn s02_r03_servicio_sin_capacidades() {
    for (eventos, intercepta, lee) in [
        (&[EventoServicio::Texto][..], true, true),
        (&[EventoServicio::Escritura], true, true),
        (&[EventoServicio::Notificacion], true, true),
        // Abrir una ventana o pulsar una tecla también trae su texto.
        (&[EventoServicio::Ventana], true, true),
        (&[EventoServicio::Otros], true, true),
        (&[], false, false),
    ] {
        let p = perfil(&con_servicio(&[], eventos));
        let activa = |c| alcance(&p.capacidades[&c].activa);
        assert_eq!(activa(InterceptarCodigos).is_some(), intercepta);
        assert_eq!(activa(LeerPantalla), lee.then_some(Alcance::Parcial));
        assert_eq!(activa(TocarPorLaPersona), Some(Alcance::Parcial));
        assert_eq!(activa(ImpedirSuRetirada), Some(Alcance::Total));
    }
}

#[test]
fn s02_r17_la_frase_no_afirma_mas_de_lo_que_abarca() {
    let frase = |a: &ObservacionApp, c: CapacidadReal| c.frase(&perfil(a).capacidades[&c]);
    let sin_nada = con_servicio(&[], &[]);
    assert!(frase(&sin_nada, TocarPorLaPersona).starts_with("Puede pulsar Atrás o Inicio por ti."));
    let de_texto = con_servicio(&[], &[EventoServicio::Texto]);
    assert!(frase(&de_texto, LeerPantalla).starts_with("Puede ver parte"));
    let completo = con_servicio(&[LeerVentana], &[]);
    for c in [LeerPantalla, TocarPorLaPersona] {
        assert_eq!(frase(&completo, c), c.descripcion());
    }
    let mut sin_detalle = app(&ACCESIBILIDAD);
    sin_detalle.detalle = DetalleAccesos::default();
    assert!(frase(&sin_detalle, TocarPorLaPersona).contains("No se sabe si también"));
}

#[test]
fn s02_r03_no_aplica_no_es_no() {
    let p = perfil(&app(&[]));
    assert_eq!(p.capacidades[&Ocultarse].declarada, NivelReal::NoAplica);
    assert_eq!(p.capacidades[&Ocultarse].concedida, NivelReal::NoAplica);
    assert_eq!(p.capacidades[&UsarNfc].concedida, NivelReal::NoAplica);
}

#[test]
fn s02_r03_nfc_que_solo_lee() {
    let mut a = app(&[]);
    a.detalle.nfc.permiso = SI;
    let p = perfil(&a);
    assert_eq!(p.nfc.emular.declarada, NivelReal::No);
    assert_eq!(p.nfc.leer.declarada, si(Alcance::Total, &[Raiz::Nfc]));
    assert_eq!(p.capacidades[&UsarNfc].declarada, p.nfc.leer.declarada);
}

#[test]
fn s02_r04_una_raiz_por_acceso() {
    let todas = CapacidadServicio::TODOS;
    let p = perfil(&con_servicio(todas, EventoServicio::TODOS));
    for c in [
        LeerPantalla,
        TocarPorLaPersona,
        InterceptarCodigos,
        CubrirOtrasApps,
        ImpedirSuRetirada,
    ] {
        assert_eq!(
            p.capacidades[&c].activa,
            si(Alcance::Total, &[RAIZ]),
            "{c:?}"
        );
    }
    // Con dos accesos, se nombran los dos.
    let mut dos = con_servicio(&[], &[]);
    fijar(&mut dos, "administrador.activo", SI);
    assert_eq!(
        perfil(&dos).capacidades[&ImpedirSuRetirada].activa,
        si(
            Alcance::Total,
            &[RAIZ, Raiz::Acceso(Capacidad::Administrador)]
        )
    );
}

#[test]
fn s02_r05_codigo_no_crea_capacidad() {
    let analisis = AnalisisApk {
        vistas: BTreeMap::from([
            (Referencia::Gestos, Aparicion::Metodo),
            (Referencia::Sms, Aparicion::Texto),
        ]),
        ..AnalisisApk::default()
    };
    let p = Perfil::nuevo(&app(&["sms.declarado"]), Some(&analisis));
    let sin = Perfil::nuevo(&app(&["sms.declarado"]), None);
    let tocar = &p.capacidades[&TocarPorLaPersona];
    assert_eq!(tocar.declarada, NivelReal::No);
    assert!(tocar.codigo.is_empty());
    let interceptar = &p.capacidades[&InterceptarCodigos];
    assert_eq!(interceptar.codigo[&Referencia::Sms], Aparicion::Texto);
    for ((_, con), (_, sin)) in niveles(&p).into_iter().zip(niveles(&sin)) {
        assert_eq!(con, sin);
    }
}

#[test]
fn s02_r08_autorizado_sin_enlazar() {
    let s = servicio(
        SI,
        configuracion(&[Gestos], &[EventoServicio::Texto]),
        Lectura::NoComprobable(Motivo::RestringidoPorSistema),
    );
    let p = perfil(&con_servicios(&ACCESIBILIDAD, vec![s]));
    let activa = |c| p.capacidades[&c].activa.clone();
    assert_eq!(activa(TocarPorLaPersona), si(Alcance::Total, &[RAIZ]));
    // El manifiesto pide eventos de texto, pero la app pudo cambiarlos en marcha.
    let duda = NivelReal::NoComprobable(Motivo::RestringidoPorSistema);
    assert_eq!(activa(InterceptarCodigos), duda);
    assert_eq!(activa(LeerPantalla), duda);
    assert!(alcance(&p.capacidades[&InterceptarCodigos].declarada).is_some());
}

#[test]
fn s02_r08_sin_ningun_detalle() {
    let mut a = app(&ACCESIBILIDAD);
    a.detalle.accesibilidad = Lectura::NoComprobable(Motivo::ErrorLectura);
    let p = perfil(&a);
    let activa = |c| p.capacidades[&c].activa.clone();
    assert_eq!(activa(ImpedirSuRetirada), si(Alcance::Total, &[RAIZ]));
    assert_eq!(
        activa(TocarPorLaPersona),
        si(Alcance::SinComprobar, &[RAIZ])
    );
    assert_eq!(
        activa(LeerPantalla),
        NivelReal::NoComprobable(Motivo::ErrorLectura)
    );
    // Un detalle vacío que contradice la señal tampoco tranquiliza.
    let contradice = perfil(&app(&ACCESIBILIDAD));
    assert_ne!(contradice.capacidades[&LeerPantalla].activa, NivelReal::No);
}

fn concretas(total: u32, nombres: &[&str]) -> Lectura<Objetivo> {
    Lectura::Presente(Objetivo::Concretas {
        total,
        instaladas: Lectura::Presente(3),
        paquetes: Lectura::Presente(nombres.iter().map(|n| paquete(n)).collect()),
    })
}

#[test]
fn s02_r09_cambio_en_marcha() {
    let mut dos = configuracion(&[], &[EventoServicio::Ventana]);
    dos.objetivo = concretas(2, &["a.uno", "a.dos"]);
    let todas = configuracion(&[], &[EventoServicio::Ventana]);
    let con = |enlazada| servicio(SI, dos.clone(), enlazada).cambio_en_marcha();
    assert_eq!(con(Lectura::Presente(todas)), SI);
    assert_eq!(con(Lectura::Presente(dos.clone())), NO);
    assert_eq!(con(Lectura::NoComprobable(Motivo::ErrorLectura)), DUDA);
    assert_eq!(con(Lectura::Ausente), NO);
    let mut recortada = dos.clone();
    recortada.objetivo = Lectura::Presente(Objetivo::Concretas {
        total: 2,
        instaladas: Lectura::Presente(3),
        paquetes: Lectura::NoComprobable(Motivo::ErrorLectura),
    });
    assert_eq!(con(Lectura::Presente(recortada)), DUDA);
}

#[test]
fn s02_r10_cuenta_objetivos() {
    let protegidas = BTreeSet::from([paquete("a.banco"), paquete("a.otro")]);
    let Lectura::Presente(cinco) = concretas(5, &["a.1x", "a.2x", "a.3x", "a.4x", "a.banco"])
    else {
        unreachable!()
    };
    assert_eq!(cinco.cuantas_de(&protegidas), Lectura::Presente(1));
    assert_eq!(
        Objetivo::Todas.cuantas_de(&protegidas),
        Lectura::Presente(2)
    );
    let recortada = Objetivo::Concretas {
        total: 5000,
        instaladas: Lectura::Presente(3),
        paquetes: Lectura::NoComprobable(Motivo::ErrorLectura),
    };
    assert_eq!(
        recortada.cuantas_de(&protegidas),
        Lectura::NoComprobable(Motivo::ErrorLectura)
    );
}

#[test]
fn s02_r12_control_amplio() {
    for (accesibilidad, administrador, esperado) in
        [(SI, SI, SI), (SI, NO, NO), (NO, DUDA, NO), (DUDA, SI, DUDA)]
    {
        let mut a = app(&[]);
        fijar(&mut a, "accesibilidad.activo", accesibilidad);
        fijar(&mut a, "administrador.activo", administrador);
        let p = perfil(&a);
        assert_eq!(p.control_amplio, esperado);
        if esperado == SI {
            assert!(alcance(&p.capacidades[&ImpedirSuRetirada].activa).is_some());
        }
    }
}

#[test]
fn s02_r12_control_amplio_en_duda() {
    let mut a = app(&["accesibilidad.activo"]);
    fijar(&mut a, "administrador.activo", DUDA);
    assert_eq!(perfil(&a).control_amplio, DUDA);
}

#[test]
fn s02_r19_lo_omitido_no_es_ausente() {
    let mut a = app(&["accesibilidad.declarado"]);
    a.detalle.accesibilidad = Lectura::Presente(DetalleAccesibilidad {
        servicios: vec![servicio(NO, configuracion(&[], &[]), Lectura::Ausente)],
        omitidos: 40,
    });
    let p = perfil(&a);
    assert!(matches!(
        p.capacidades[&LeerPantalla].declarada,
        NivelReal::NoComprobable(_)
    ));
    assert_eq!(p.capacidades[&LeerPantalla].activa, NivelReal::No);
}

#[test]
fn s02_r17_las_descripciones_no_acusan() {
    for c in CapacidadReal::TODOS {
        let texto = c.descripcion();
        assert!(texto.starts_with("Puede "), "{texto}");
        assert!(
            texto.contains("Lo necesitan") || texto.contains("También ocurre"),
            "{texto}"
        );
        for acusa in ["espía", "malicios", "peligro", "robar", "virus", "ataque"] {
            assert!(!texto.contains(acusa), "{texto}");
        }
    }
}
