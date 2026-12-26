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
        accesibilidad,
        administrador,
        segun_la_persona,
    }
}

fn hoy() -> Fecha {
    Fecha::desde_texto("2026-12-26").unwrap()
}

fn caso(ruta: Ruta) -> Caso {
    let evidencia = Evidencia {
        fecha: hoy(),
        version_codigo: Some(7),
        certificados: None,
        instalador: None,
        origen: Origen::Desconocido,
        reglas: [ReferenciaRegla {
            id: IdRegla::nuevo("TRO-01").unwrap(),
            version: 1,
        }]
        .into(),
    };
    Caso::abrir(
        Paquete::nuevo("pe.ejemplo.app").unwrap(),
        ruta,
        evidencia,
        hoy(),
    )
}

fn paso(caso: &Caso) -> Paso {
    caso.progreso().paso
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
    Evento::EvidenciaEntregada,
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
    recorrer(&mut caso, &[Evento::LaReconoce]);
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
            Evento::EvidenciaEntregada,
        ],
    );
    for evento in [
        accesos(SI, NO, true),
        accesos(DUDA, SI, true),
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
            Evento::EvidenciaEntregada,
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
                Evento::EvidenciaEntregada,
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
    recorrer(&mut con_ayuda, &[Evento::AyudaRecibida, Evento::Conservar]);
    assert_eq!(con_ayuda.progreso().cierre, Some(Cierre::Conservada));
}

#[test]
fn agravar_solo_aumenta_la_prudencia() {
    let mut troyano = caso(Ruta::Troyano);
    recorrer(
        &mut troyano,
        &[Evento::ConexionCortada, Evento::BancoAvisado],
    );
    troyano.agravar(Ruta::Reconocer, hoy());
    assert_eq!(paso(&troyano), Paso::GuardarEvidencia);
    troyano.agravar(Ruta::PedirAyuda, hoy());
    assert_eq!(paso(&troyano), Paso::PedirAyuda);
    troyano.agravar(Ruta::Troyano, hoy());
    assert_eq!(troyano.progreso().ruta, Ruta::PedirAyuda);

    let mut dudoso = caso(Ruta::Reconocer);
    recorrer(&mut dudoso, &[Evento::NoLaReconoce, Evento::AyudaRecibida]);
    dudoso.agravar(Ruta::Troyano, hoy());
    assert_eq!(
        (dudoso.progreso().ruta, paso(&dudoso)),
        (Ruta::PedirAyuda, Paso::UsarOtroTelefono)
    );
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
        Just(DialogoCerrado),
        Just(CuentasRevisadas),
        Just(Conservar),
        valor().prop_map(PresenciaObservada),
        (valor(), valor(), any::<bool>()).prop_map(|(a, b, c)| accesos(a, b, c)),
    ]
}

proptest! {
    /// Con cualquier orden de eventos, guardando y recuperando el caso en cada paso como si se abandonara.
    #[test]
    fn ningun_orden_salta_un_paso(
        ruta in prop::sample::select(Ruta::TODOS),
        eventos in prop::collection::vec((evento(), prop::option::weighted(0.1, prop::sample::select(Ruta::TODOS))), 0..60),
    ) {
        let mut caso = caso(ruta);
        let evidencia = caso.evidencia.clone();
        let (mut ayuda, mut banco, mut guardada, mut accesos_vistos, mut vista) = (false, false, false, false, None);
        for (evento, agravada) in eventos {
            let antes = caso.clone();
            if caso.aplicar(evento, hoy()).is_err() {
                prop_assert_eq!(&caso, &antes);
            } else {
                match evento {
                    Evento::AyudaRecibida => ayuda = true,
                    Evento::BancoAvisado => banco = true,
                    Evento::EvidenciaEntregada => guardada = true,
                    Evento::AccesosObservados { accesibilidad, administrador, segun_la_persona } =>
                        accesos_vistos = accesibilidad != SI && administrador != SI
                            && (segun_la_persona || paso(&antes) == Paso::Desinstalar && accesos_vistos
                                || accesibilidad == NO && administrador == NO),
                    Evento::PresenciaObservada(v) if v != DUDA => vista = Some(v),
                    _ => {}
                }
            }
            if let Some(nueva) = agravada {
                let previa = caso.progreso().ruta;
                caso.agravar(nueva, hoy());
                prop_assert!(caso.progreso().ruta >= previa);
            }
            let p = caso.progreso();
            if matches!(p.paso, Paso::QuitarAccesos | Paso::Desinstalar | Paso::Comprobar | Paso::RecuperarCuentas) {
                prop_assert!(guardada && (ayuda || banco));
                prop_assert!(p.ruta != Ruta::Reconocer || ayuda);
            }
            if matches!(p.paso, Paso::Desinstalar) {
                prop_assert!(accesos_vistos);
            }
            if p.paso == Paso::RecuperarCuentas {
                prop_assert_eq!(vista, Some(NO));
            }
            if p.cierre == Some(Cierre::Conservada) {
                prop_assert!(ruta == Ruta::Reconocer || ayuda || banco);
            }
            prop_assert_eq!(&caso.evidencia, &evidencia);
            let recuperado = Caso::restaurar(
                caso.paquete.clone(), (caso.abierto, caso.actualizado), caso.evidencia.clone(), p,
            );
            prop_assert_eq!(recuperado.as_ref(), Some(&caso));
        }
    }

    /// Desde cualquier caso abierto y coherente se puede terminar: no hay callejones sin salida.
    #[test]
    fn siempre_se_puede_terminar(
        ruta in prop::sample::select(Ruta::TODOS),
        eventos in prop::collection::vec(evento(), 0..40),
    ) {
        let mut caso = caso(ruta);
        for evento in eventos {
            let _ = caso.aplicar(evento, hoy());
        }
        for _ in 0..12 {
            let evento = match paso(&caso) {
                Paso::Cerrado => break,
                Paso::Reconocer => Evento::NoLaReconoce,
                Paso::PedirAyuda => Evento::AyudaRecibida,
                Paso::CortarConexion => Evento::ConexionCortada,
                Paso::LlamarAlBanco => Evento::BancoAvisado,
                Paso::UsarOtroTelefono => Evento::OtroTelefonoListo,
                Paso::GuardarEvidencia => Evento::EvidenciaEntregada,
                Paso::QuitarAccesos => SIN_ACCESOS,
                Paso::Desinstalar => Evento::DialogoCerrado,
                Paso::Comprobar => Evento::PresenciaObservada(NO),
                Paso::RecuperarCuentas => Evento::CuentasRevisadas,
            };
            caso.aplicar(evento, hoy()).unwrap();
        }
        prop_assert_eq!(paso(&caso), Paso::Cerrado);
    }
}
