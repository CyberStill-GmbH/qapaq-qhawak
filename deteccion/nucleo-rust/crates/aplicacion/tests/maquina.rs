//! Caminos de la respuesta: completos, abandonados a mitad y retomados.
#![allow(missing_docs, clippy::unwrap_used)]

use dominio::*;
use proptest::prelude::*;

const SI: Valor = Lectura::Presente(());
const NO: Valor = Lectura::Ausente;
const DUDA: Valor = Lectura::NoComprobable(Motivo::ErrorLectura);

const SIN_ACCESOS: Evento = accesos(NO, NO, false);

const fn accesos(accesibilidad: Valor, administrador: Valor, segun_la_persona: bool) -> Evento {
    Evento::AccesosObservados {
        vistos: AccesosVistos {
            accesibilidad,
            administrador,
            notificaciones: NO,
            superposicion: NO,
        },
        segun_la_persona,
    }
}

fn hoy() -> Fecha {
    Fecha::desde_texto("2026-12-26").unwrap()
}

fn caso(camino: impl Into<Camino>) -> Caso {
    let visto = Observado {
        version_codigo: Some(7),
        certificados: None,
        permisos: Permisos::new(),
        reglas: [regla("TRO-01", 1)].into(),
        detras: Default::default(),
        anteriores: Default::default(),
        pudo_instalar: false,
    };
    Caso::abrir(
        Paquete::nuevo("pe.ejemplo.app").unwrap(),
        camino.into(),
        visto,
        hoy(),
    )
}

fn regla(id: &str, version: u32) -> ReferenciaRegla {
    ReferenciaRegla {
        id: IdRegla::nuevo(id).unwrap(),
        version,
    }
}

fn paso(caso: &Caso) -> Paso {
    caso.paso()
}

/// Aplica los eventos y devuelve los pasos por los que pasa.
fn recorrer(caso: &mut Caso, eventos: &[Evento]) -> Vec<Paso> {
    let mut pasos = vec![paso(caso)];
    for evento in eventos {
        caso.aplicar(*evento, hoy()).unwrap();
        pasos.push(paso(caso));
    }
    pasos
}

const FINAL: [Evento; 5] = [
    Evento::EvidenciaOmitida,
    SIN_ACCESOS,
    Evento::DialogoCerrado,
    Evento::PresenciaObservada(NO),
    Evento::CuentasRevisadas,
];

#[test]
fn camino_completo_de_un_posible_troyano() {
    let mut caso = caso(Ruta::Troyano);
    let eventos = [&[Evento::ConexionCortada, Evento::BancoAvisado][..], &FINAL].concat();
    use Paso::*;
    assert_eq!(
        recorrer(&mut caso, &eventos),
        [
            CortarConexion,
            LlamarAlBanco,
            GuardarEvidencia,
            QuitarAccesos,
            Desinstalar,
            Comprobar,
            RecuperarCuentas,
            Cerrado
        ]
    );
    assert_eq!(caso.progreso().cierre, Some(Cierre::Retirada));
    assert!(!caso.progreso().accesos_sin_comprobar);
}

#[test]
fn camino_completo_con_ayuda_y_tras_no_reconocerla() {
    use Paso::*;
    let ayuda = [
        &[Evento::AyudaRecibida, Evento::OtroTelefonoListo][..],
        &FINAL,
    ]
    .concat();
    let esperado = [
        PedirAyuda,
        UsarOtroTelefono,
        GuardarEvidencia,
        QuitarAccesos,
        Desinstalar,
        Comprobar,
        RecuperarCuentas,
        Cerrado,
    ];
    assert_eq!(recorrer(&mut caso(Ruta::PedirAyuda), &ayuda), esperado);
    let dudosa = [&[Evento::NoLaReconoce][..], &ayuda].concat();
    let pasos = recorrer(&mut caso(Ruta::Reconocer), &dudosa);
    assert_eq!(pasos, [&[Reconocer][..], &esperado].concat());
}

#[test]
fn reconocerla_cierra_el_caso_sin_tocarla() {
    let mut caso = caso(Ruta::Reconocer);
    let pasos = recorrer(
        &mut caso,
        &[Evento::LaReconoce, Evento::LaPidio(Quien::Nadie)],
    );
    assert_eq!(pasos, [Paso::Reconocer, Paso::QuienLaPidio, Paso::Cerrado]);
    assert_eq!(caso.progreso().cierre, Some(Cierre::Conservada));
    assert_eq!(
        caso.aplicar(Evento::NoLaReconoce, hoy()),
        Err(EventoFueraDeLugar)
    );
}

#[test]
fn espionaje_y_casos_ambiguos_empiezan_pidiendo_ayuda() {
    for (guia, primero) in [
        (Guia::RevisarEnAjustes, Paso::Reconocer),
        (Guia::ConfirmarSiLaReconoces, Paso::Reconocer),
        (Guia::CortarConexionYLlamarAlBanco, Paso::CortarConexion),
        (Guia::PedirAyudaAntesDeDesinstalar, Paso::PedirAyuda),
        (Guia::Prudente, Paso::PedirAyuda),
    ] {
        assert_eq!(paso(&caso(Ruta::de_guia(guia))), primero, "{guia:?}");
    }
}

#[test]
fn los_accesos_se_comprueban_y_la_palabra_de_la_persona_solo_cubre_la_duda() {
    let mut caso = caso(Ruta::Troyano);
    recorrer(
        &mut caso,
        &[
            Evento::ConexionCortada,
            Evento::BancoAvisado,
            Evento::EvidenciaOmitida,
        ],
    );
    for evento in [
        accesos(SI, NO, true),
        accesos(DUDA, SI, false),
        accesos(DUDA, NO, false),
    ] {
        caso.aplicar(evento, hoy()).unwrap();
        assert_eq!(paso(&caso), Paso::QuitarAccesos);
    }
    caso.aplicar(accesos(DUDA, NO, true), hoy()).unwrap();
    assert_eq!(paso(&caso), Paso::Desinstalar);
    assert!(caso.progreso().accesos_sin_comprobar);
    // Los recupera antes de desinstalarla.
    caso.aplicar(accesos(SI, NO, false), hoy()).unwrap();
    assert_eq!(paso(&caso), Paso::QuitarAccesos);
}

#[test]
fn el_dialogo_no_basta_y_tres_fallos_piden_ayuda() {
    let mut caso = caso(Ruta::Troyano);
    recorrer(
        &mut caso,
        &[
            Evento::ConexionCortada,
            Evento::BancoAvisado,
            Evento::EvidenciaOmitida,
        ],
    );
    for intento in 1..=3 {
        recorrer(&mut caso, &[SIN_ACCESOS, Evento::DialogoCerrado]);
        caso.aplicar(Evento::PresenciaObservada(DUDA), hoy())
            .unwrap();
        assert_eq!(
            paso(&caso),
            Paso::Comprobar,
            "no saberlo no la da por quitada"
        );
        caso.aplicar(Evento::PresenciaObservada(SI), hoy()).unwrap();
        let esperado = if intento < 3 {
            Paso::QuitarAccesos
        } else {
            Paso::PedirAyuda
        };
        assert_eq!(paso(&caso), esperado);
    }
    caso.aplicar(Evento::AyudaRecibida, hoy()).unwrap();
    assert_eq!(caso.progreso().intentos, 0);
}

#[test]
fn si_desaparece_sola_no_se_saltan_la_ayuda_ni_el_banco() {
    let mut caso = caso(Ruta::Troyano);
    use Paso::*;
    assert_eq!(
        recorrer(
            &mut caso,
            &[
                Evento::PresenciaObservada(NO),
                Evento::ConexionCortada,
                Evento::BancoAvisado,
                Evento::EvidenciaOmitida,
            ]
        ),
        [
            CortarConexion,
            CortarConexion,
            LlamarAlBanco,
            GuardarEvidencia,
            RecuperarCuentas
        ]
    );
    // Si vuelve, hay que quitarla otra vez.
    caso.aplicar(Evento::PresenciaObservada(SI), hoy()).unwrap();
    assert_eq!(paso(&caso), QuitarAccesos);
}

#[test]
fn no_se_conserva_antes_de_la_ayuda_ni_del_banco() {
    for ruta in [Ruta::Troyano, Ruta::PedirAyuda] {
        let mut nuevo = caso(ruta);
        assert_eq!(
            nuevo.aplicar(Evento::Conservar, hoy()),
            Err(EventoFueraDeLugar)
        );
        assert_eq!(
            nuevo.aplicar(Evento::LaReconoce, hoy()),
            Err(EventoFueraDeLugar)
        );
        assert_eq!(nuevo, caso(ruta));
    }
    let mut con_ayuda = caso(Ruta::PedirAyuda);
    recorrer(
        &mut con_ayuda,
        &[
            Evento::AyudaRecibida,
            Evento::Conservar,
            Evento::LaPidio(Quien::Nadie),
        ],
    );
    assert_eq!(con_ayuda.progreso().cierre, Some(Cierre::Conservada));
}

#[test]
fn agravar_solo_aumenta_la_prudencia() {
    let mut troyano = caso(Ruta::Troyano);
    recorrer(
        &mut troyano,
        &[Evento::ConexionCortada, Evento::BancoAvisado],
    );
    troyano.agravar(Ruta::Reconocer.into(), hoy());
    assert_eq!(paso(&troyano), Paso::GuardarEvidencia);
    troyano.agravar(Ruta::PedirAyuda.into(), hoy());
    assert_eq!(paso(&troyano), Paso::PedirAyuda);
    troyano.agravar(Ruta::Troyano.into(), hoy());
    assert_eq!(troyano.progreso().camino.ruta(), Ruta::PedirAyuda);
    // Lo hecho sigue hecho: no hay que llamar dos veces al banco.
    recorrer(&mut troyano, &[Evento::AyudaRecibida]);
    assert_eq!(paso(&troyano), Paso::UsarOtroTelefono);

    // Los accesos se vuelven a mirar aunque ya se hubieran quitado.
    let mut avanzado = caso(Ruta::Troyano);
    recorrer(
        &mut avanzado,
        &[
            Evento::ConexionCortada,
            Evento::BancoAvisado,
            Evento::EvidenciaOmitida,
            SIN_ACCESOS,
        ],
    );
    avanzado.agravar(Ruta::PedirAyuda.into(), hoy());
    recorrer(
        &mut avanzado,
        &[Evento::AyudaRecibida, Evento::OtroTelefonoListo],
    );
    assert_eq!(paso(&avanzado), Paso::QuitarAccesos);

    let mut dudoso = caso(Ruta::Reconocer);
    recorrer(&mut dudoso, &[Evento::NoLaReconoce, Evento::AyudaRecibida]);
    dudoso.agravar(Ruta::Troyano.into(), hoy());
    assert_eq!(
        (dudoso.progreso().camino.ruta(), paso(&dudoso)),
        (Ruta::PedirAyuda, Paso::LlamarAlBanco)
    );
}

#[test]
fn un_troyano_que_puede_ser_espionaje_pide_ayuda_y_avisa_al_banco() {
    let mut caso = caso(Camino::nuevo(Ruta::PedirAyuda, true));
    let eventos = [
        &[
            Evento::Teme(false),
            Evento::AyudaRecibida,
            Evento::ConexionCortada,
            Evento::BancoAvisado,
            Evento::OtroTelefonoListo,
        ][..],
        &FINAL,
    ]
    .concat();
    use Paso::*;
    assert_eq!(
        recorrer(&mut caso, &eventos),
        [
            PedirAyuda,
            PedirAyuda,
            CortarConexion,
            LlamarAlBanco,
            UsarOtroTelefono,
            GuardarEvidencia,
            QuitarAccesos,
            Desinstalar,
            Comprobar,
            RecuperarCuentas,
            Cerrado
        ]
    );
}

#[test]
fn si_la_app_no_se_deja_quitar_los_accesos_se_pide_ayuda() {
    let mut caso = caso(Ruta::Troyano);
    recorrer(
        &mut caso,
        &[
            Evento::ConexionCortada,
            Evento::BancoAvisado,
            Evento::EvidenciaOmitida,
        ],
    );
    // Solo mirar no cuenta como intento.
    for _ in 0..10 {
        caso.aplicar(accesos(SI, NO, false), hoy()).unwrap();
    }
    assert_eq!(
        (paso(&caso), caso.progreso().intentos),
        (Paso::QuitarAccesos, 0)
    );
    for _ in 0..3 {
        assert_eq!(paso(&caso), Paso::QuitarAccesos);
        caso.aplicar(accesos(SI, NO, true), hoy()).unwrap();
    }
    assert_eq!(paso(&caso), Paso::PedirAyuda);
    assert_eq!(
        caso.aplicar(Evento::SeguridadSeEncarga, hoy()),
        Err(EventoFueraDeLugar)
    );
    recorrer(
        &mut caso,
        &[Evento::AyudaRecibida, Evento::SeguridadSeEncarga],
    );
    assert_eq!(caso.progreso().cierre, Some(Cierre::Derivada));
}

#[test]
fn se_puede_pedir_ayuda_en_cualquier_paso() {
    let mut caso = caso(Ruta::Troyano);
    let eventos = [&[Evento::ConexionCortada, Evento::BancoAvisado][..], &FINAL].concat();
    for evento in eventos {
        let mut otro = caso.clone();
        otro.aplicar(Evento::NecesitaAyuda, hoy()).unwrap();
        assert_eq!(paso(&otro), Paso::PedirAyuda, "{:?}", paso(&caso));
        assert!(otro.progreso().camino.troyano());
        caso.aplicar(evento, hoy()).unwrap();
    }
    assert_eq!(
        caso.aplicar(Evento::NecesitaAyuda, hoy()),
        Err(EventoFueraDeLugar)
    );
}

#[test]
fn la_evidencia_se_completa_sin_reemplazar_nada() {
    let mut caso = caso(Ruta::Troyano);
    recorrer(&mut caso, &[Evento::ConexionCortada, Evento::BancoAvisado]);
    let certificados: std::collections::BTreeSet<_> = [Huella::desde_bytes([1; 32])].into();
    let primera = Evidencia {
        fecha: hoy(),
        version_codigo: Some(7),
        certificados: None,
        instalador: None,
        origen: Origen::Desconocido,
        permisos: Permisos::new(),
        reglas: [regla("TRO-01", 1)].into(),
    };
    caso.guardar_evidencia(primera.clone(), hoy()).unwrap();
    caso.completar_evidencia(
        Evidencia {
            version_codigo: Some(8),
            certificados: Some(certificados.clone()),
            origen: Origen::Otro,
            reglas: [regla("TRO-01", 2), regla("ESP-01", 1)].into(),
            ..primera
        },
        hoy(),
    );
    let e = caso.evidencia().unwrap();
    assert_eq!((e.version_codigo, e.origen), (Some(7), Origen::Otro));
    assert_eq!(e.certificados, Some(certificados));
    assert_eq!(e.reglas, [regla("TRO-01", 1), regla("ESP-01", 1)].into());
}

#[test]
fn mientras_llega_la_ayuda_se_puede_cortar_la_conexion_y_avisar_al_banco() {
    let mut caso = caso(Ruta::Troyano);
    use Paso::*;
    assert_eq!(
        recorrer(
            &mut caso,
            &[
                Evento::NecesitaAyuda,
                Evento::ConexionCortada,
                Evento::BancoAvisado,
                Evento::AyudaRecibida,
            ]
        ),
        [
            CortarConexion,
            PedirAyuda,
            PedirAyuda,
            PedirAyuda,
            UsarOtroTelefono
        ]
    );
}

#[test]
fn parecer_un_troyano_no_quita_la_ayuda_pendiente() {
    let mut dudosa = caso(Ruta::Reconocer);
    recorrer(&mut dudosa, &[Evento::NoLaReconoce]);
    dudosa.agravar(Ruta::Troyano.into(), hoy());
    assert_eq!(paso(&dudosa), Paso::PedirAyuda);
    assert!(dudosa.progreso().camino.troyano());
}

fn camino() -> impl Strategy<Value = Camino> {
    (prop::sample::select(Ruta::TODOS), any::<bool>()).prop_map(|(r, t)| Camino::nuevo(r, t))
}

fn valor() -> impl Strategy<Value = Valor> {
    prop_oneof![Just(SI), Just(NO), Just(DUDA)]
}

fn evento() -> impl Strategy<Value = Evento> {
    use Evento::*;
    prop_oneof![
        Just(LaReconoce),
        Just(NoLaReconoce),
        Just(AyudaRecibida),
        Just(ConexionCortada),
        Just(BancoAvisado),
        Just(OtroTelefonoListo),
        Just(EvidenciaEntregada),
        Just(EvidenciaOmitida),
        Just(SinOtroTelefono),
        Just(AceptaGuardar),
        Just(DiceQueNoEsta),
        any::<bool>().prop_map(Teme),
        prop::sample::select(Quien::TODOS).prop_map(LaPidio),
        prop::sample::select(MotivoBloqueo::TODOS).prop_map(NoSePuede),
        Just(DialogoCerrado),
        Just(CuentasRevisadas),
        Just(Conservar),
        Just(NecesitaAyuda),
        Just(SeguridadSeEncarga),
        valor().prop_map(PresenciaObservada),
        (valor(), valor(), any::<bool>()).prop_map(|(a, b, c)| accesos(a, b, c)),
    ]
}

/// Lo que cada paso exige haber hecho antes, contado fuera de la máquina.
#[derive(Default)]
struct Hecho {
    no_la_reconoce: bool,
    ayuda: bool,
    conexion: bool,
    banco: bool,
    evidencia: bool,
}

impl Hecho {
    fn anotar(&mut self, evento: Evento) {
        match evento {
            Evento::NoLaReconoce => self.no_la_reconoce = true,
            Evento::AyudaRecibida => self.ayuda = true,
            Evento::NecesitaAyuda => self.ayuda = false,
            Evento::ConexionCortada => self.conexion = true,
            Evento::BancoAvisado => self.banco = true,
            Evento::EvidenciaEntregada | Evento::EvidenciaOmitida => self.evidencia = true,
            Evento::NoSePuede(_) => self.ayuda = false,
            _ => {}
        }
    }

    /// Ayuda si el caso la pide, y banco si puede ser un troyano. Los dos si es ambas cosas.
    fn basta(&self, camino: Camino) -> bool {
        (camino.ruta() == Ruta::Troyano && !self.no_la_reconoce || self.ayuda)
            && (!camino.troyano() || self.conexion && self.banco)
    }
}

proptest! {
    /// Con cualquier orden de eventos, guardando y recuperando el caso en cada paso como si se abandonara.
    #[test]
    fn ningun_orden_salta_un_paso(
        inicial in camino(),
        eventos in prop::collection::vec((evento(), prop::option::weighted(0.1, camino())), 0..80),
    ) {
        let mut caso = caso(inicial);
        let mut hecho = Hecho::default();
        let mut vista = None;
        let mut dicho = false;
        for (evento, agravado) in eventos {
            let antes = caso.clone();
            if caso.aplicar(evento, hoy()).is_err() {
                prop_assert_eq!(&caso, &antes);
            } else {
                hecho.anotar(evento);
                match evento {
                    Evento::PresenciaObservada(v) if v != DUDA => vista = Some(v),
                    Evento::DiceQueNoEsta => dicho = true,
                    _ => {}
                }
                if caso.progreso().intentos == 3 {
                    hecho.ayuda = false;
                }
            }
            match caso.progreso().cierre {
                Some(Cierre::Conservada) if antes.paso() == Paso::QuienLaPidio =>
                    prop_assert!(
                    evento == Evento::LaPidio(Quien::Nadie)
                        // Fue alguien que conoce: solo después de la ayuda.
                        || hecho.ayuda && matches!(evento, Evento::LaPidio(Quien::AlguienConocido | Quien::MiTrabajo))),
                Some(Cierre::Conservada) => prop_assert!(hecho.basta(caso.progreso().camino)),
                Some(Cierre::Derivada) => prop_assert!(hecho.ayuda && hecho.basta(caso.progreso().camino)),
                Some(Cierre::Retirada) => prop_assert_eq!(vista, Some(NO)),
                Some(Cierre::SinComprobar) => prop_assert!(dicho),
                // Aquí ninguna venía con el teléfono.
                Some(Cierre::Desactivada) => prop_assert!(false),
                None => {}
            }
            if caso.paso() == Paso::Cerrado {
                break;
            }
            if let Some(nuevo) = agravado {
                let previo = caso.progreso().camino;
                caso.agravar(nuevo, hoy());
                prop_assert!(caso.progreso().camino.ruta() >= previo.ruta().max(nuevo.ruta()));
                prop_assert!(caso.progreso().camino.troyano() == previo.troyano() || nuevo.troyano());
            }
            if matches!(caso.paso(), Paso::QuitarAccesos | Paso::Desinstalar | Paso::Comprobar | Paso::RecuperarCuentas) {
                prop_assert!(hecho.evidencia && hecho.basta(caso.progreso().camino));
            }
            // Dejar sin conservar una app vuelve al paso en que se estaba, con los accesos ya quitados.
            let vuelve = antes.paso() == Paso::QuienLaPidio
                && antes.progreso().hechos.contains(&Paso::QuitarAccesos);
            if caso.paso() == Paso::Desinstalar && antes.paso() != Paso::Desinstalar && !vuelve {
                prop_assert_eq!(antes.paso(), Paso::QuitarAccesos);
                let sin_verlos = matches!(evento, Evento::AccesosObservados { vistos: v, segun_la_persona }
                    if v.accesibilidad != SI && v.administrador != SI
                        && (segun_la_persona || v.accesibilidad == NO && v.administrador == NO));
                prop_assert!(sin_verlos);
            }
            if caso.paso() == Paso::RecuperarCuentas {
                prop_assert!(vista == Some(NO) || dicho);
            }
            prop_assert_eq!(caso.evidencia(), None);
            let recuperado = Caso::restaurar(
                caso.paquete.clone(),
                (caso.abierto, caso.actualizado),
                (caso.evidencia().cloned(), caso.visto().clone()),
                caso.progreso().clone(),
            );
            prop_assert_eq!(recuperado.as_ref(), Some(&caso));
        }
    }

    /// Desde cualquier caso abierto se puede terminar, también si la app no se deja quitar nunca.
    #[test]
    fn siempre_se_puede_terminar(
        inicial in camino(),
        eventos in prop::collection::vec(evento(), 0..40),
        hostil in any::<bool>(),
    ) {
        let mut caso = caso(inicial);
        for evento in eventos {
            let _ = caso.aplicar(evento, hoy());
        }
        if caso.paso() == Paso::Cerrado {
            return Ok(());
        }
        if hostil {
            let _ = caso.aplicar(Evento::PresenciaObservada(SI), hoy());
        }
        let mut agotado = false;
        for _ in 0..40 {
            agotado |= caso.progreso().intentos == 3;
            let evento = match caso.paso() {
                Paso::Cerrado => break,
                Paso::Reconocer | Paso::QuienLaPidio => Evento::NoLaReconoce,
                Paso::PedirAyuda => Evento::AyudaRecibida,
                Paso::CortarConexion => Evento::ConexionCortada,
                Paso::LlamarAlBanco => Evento::BancoAvisado,
                Paso::UsarOtroTelefono => Evento::OtroTelefonoListo,
                Paso::GuardarEvidencia => Evento::EvidenciaOmitida,
                // Con ayuda ya recibida, Seguridad decide cómo seguir.
                Paso::QuitarAccesos if agotado => Evento::SeguridadSeEncarga,
                Paso::QuitarAccesos if hostil => accesos(SI, DUDA, true),
                Paso::QuitarAccesos => SIN_ACCESOS,
                Paso::Desinstalar => Evento::DialogoCerrado,
                Paso::Comprobar => Evento::PresenciaObservada(if hostil { SI } else { NO }),
                Paso::RecuperarCuentas => Evento::CuentasRevisadas,
            };
            caso.aplicar(evento, hoy()).unwrap();
        }
        prop_assert_eq!(caso.paso(), Paso::Cerrado);
        let esperado = if hostil { Cierre::Derivada } else { Cierre::Retirada };
        prop_assert!(agotado || caso.progreso().cierre == Some(esperado) || caso.progreso().retirada_sin_comprobar);
    }
}
