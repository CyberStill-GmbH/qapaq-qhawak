//! S03: peso de cada evidencia y confianza que dan juntas.
#![allow(missing_docs, clippy::unwrap_used, clippy::indexing_slicing)]

use std::collections::{BTreeMap, BTreeSet};

use dominio::*;
use proptest::prelude::*;

const SI: Valor = Lectura::Presente(());
const NO: Valor = Lectura::Ausente;
const DUDA: Valor = Lectura::NoComprobable(Motivo::ErrorLectura);

fn id(nombre: &str) -> IdSenal {
    IdSenal::desde_nombre(nombre).unwrap()
}

/// Todas las señales leídas, y presentes solo las que se nombran.
fn senales(presentes: &[&str]) -> Senales {
    let mut senales = Senales::default();
    for s in IdSenal::todas().filter(|s| s.ambito() == Ambito::App) {
        senales.fijar(
            s,
            if presentes.contains(&&*s.nombre()) {
                SI
            } else {
                NO
            },
        );
    }
    senales
}

fn servicio(capacidades: &[CapacidadServicio], enlazada: bool) -> ServicioAccesibilidad {
    let c = ConfiguracionServicio {
        capacidades: capacidades.iter().copied().collect(),
        eventos: BTreeSet::new(),
        objetivo: Lectura::Presente(Objetivo::Todas),
        herramienta: NO,
    };
    ServicioAccesibilidad {
        autorizado: SI,
        manifiesto: Lectura::Presente(c.clone()),
        enlazada: if enlazada {
            Lectura::Presente(c)
        } else {
            Lectura::NoComprobable(Motivo::RestringidoPorSistema)
        },
    }
}

fn evidencias(
    senales: &Senales,
    servicios: Option<Vec<ServicioAccesibilidad>>,
    analisis: Option<&AnalisisApk>,
) -> Evidencias {
    let app = ObservacionApp {
        paquete: Paquete::nuevo("pe.ejemplo.app").unwrap(),
        version_codigo: Lectura::Presente(1),
        etiqueta: Lectura::Ausente,
        instalador: Lectura::Ausente,
        iniciador: Lectura::Ausente,
        certificados_anteriores: Lectura::Ausente,
        iniciador_certificados_sha256: Lectura::Ausente,
        certificados_sha256: Lectura::NoComprobable(Motivo::ErrorLectura),
        certificados_sha1: Lectura::NoComprobable(Motivo::ErrorLectura),
        senales: senales.clone(),
        instalacion: dominio::InstalacionApp::default(),
        visible: Default::default(),
        detalle: DetalleAccesos {
            accesibilidad: servicios.map_or(
                Lectura::NoComprobable(Motivo::ErrorLectura),
                |servicios| {
                    Lectura::Presente(DetalleAccesibilidad {
                        servicios,
                        omitidos: 0,
                    })
                },
            ),
            ..DetalleAccesos::default()
        },
    };
    Evidencias::nuevas(senales, &Perfil::nuevo(&app, analisis), analisis)
}

/// Evidencias inventadas, cada una con su raíz.
fn con_fuerzas(fuertes: usize, apoyos: usize, determinantes: usize) -> Evidencias {
    let raices = Capacidad::TODOS.iter().map(|&c| Raiz::Acceso(c));
    let fuerzas = std::iter::repeat_n(Fuerza::Fuerte, fuertes)
        .chain(std::iter::repeat_n(Fuerza::Apoyo, apoyos))
        .chain(std::iter::repeat_n(Fuerza::Determinante, determinantes));
    Evidencias {
        comprobadas: raices.zip(fuerzas).map(|(r, f)| indicio(r, f)).collect(),
        en_duda: BTreeMap::new(),
    }
}

fn indicio(raiz: Raiz, fuerza: Fuerza) -> Indicio {
    Indicio {
        raiz,
        fuerza,
        fuente: FuenteIndicio::Archivo,
        sostiene: Hipotesis::TODOS,
    }
}

#[test]
fn s03_r14_toda_senal_clasificada() {
    let tabla: String = IdSenal::todas()
        .map(|id| match peso(id) {
            None => format!("{} no_es_evidencia\n", id.nombre()),
            Some(p) => {
                let sostiene = if p.sostiene == Hipotesis::TODOS {
                    "cualquiera".to_owned()
                } else {
                    let nombres: Vec<_> = p.sostiene.iter().map(|h| h.nombre()).collect();
                    nombres.join("+")
                };
                let (raiz, fuerza) = (p.raiz.nombre(), p.fuerza.nombre());
                format!("{} {raiz} {fuerza} {sostiene}\n", id.nombre())
            }
        })
        .collect();
    // Cambiar un peso exige cambiar también este archivo, que revisa una persona.
    assert_eq!(tabla, include_str!("datos/fuerzas.txt").replace('\r', ""));
}

#[test]
fn s03_r15_una_raiz_una_vez() {
    let analisis = AnalisisApk {
        vistas: BTreeMap::from([(Referencia::Sms, Aparicion::Metodo)]),
        ..AnalisisApk::default()
    };
    let e = evidencias(
        &senales(&[
            "sms.declarado",
            "sms.concedido",
            "app.cambio_permisos_concedidos",
        ]),
        Some(vec![]),
        Some(&analisis),
    );
    let de = |f| {
        let raices = e.comprobadas.iter().filter(|i| i.fuerza == f);
        raices.map(|i| i.raiz).collect::<BTreeSet<_>>()
    };
    let sms = Raiz::Acceso(Capacidad::Sms);
    assert_eq!(de(Fuerza::Apoyo), BTreeSet::from([sms]));
    assert!(de(Fuerza::Contexto).contains(&Raiz::Senal(id("app.cambio_permisos_concedidos"))));
    // Un solo apoyo no sostiene nada.
    assert_eq!(e.confianza(Hipotesis::Troyano), None);
}

#[test]
fn s03_r15_codigo_con_acceso_solo_declarado() {
    let analisis = AnalisisApk {
        vistas: BTreeMap::from([(Referencia::Sms, Aparicion::Metodo)]),
        ..AnalisisApk::default()
    };
    let e = evidencias(&senales(&["sms.declarado"]), Some(vec![]), Some(&analisis));
    assert!(e.comprobadas.iter().all(|i| i.fuerza == Fuerza::Contexto));
}

#[test]
fn s03_r19_la_primera_revision_no_infla_la_confianza() {
    for (motivo, cuenta) in [
        (Motivo::PrimeraRevision, false),
        (Motivo::RegistroAusente, false),
        (Motivo::ErrorLectura, true),
    ] {
        let mut s = senales(&[]);
        s.fijar(id("app.cambio_certificado"), Lectura::NoComprobable(motivo));
        let e = evidencias(&s, None, None);
        assert_eq!(!e.en_duda.is_empty(), cuenta, "{motivo:?}");
    }
}

#[test]
fn s02_r09_el_cambio_en_marcha_es_contexto() {
    let mut cambiante = servicio(&[], true);
    cambiante.manifiesto = servicio(&[CapacidadServicio::Gestos], true).manifiesto;
    let e = evidencias(&senales(&[]), Some(vec![cambiante]), None);
    let cambio = |i: &&Indicio| i.fuente == FuenteIndicio::CambioEnMarcha;
    let i = e.comprobadas.iter().find(cambio).unwrap();
    assert_eq!(i.fuerza, Fuerza::Contexto);
}

#[test]
fn s03_r16_tabla_de_combinaciones() {
    use Confianza::{Alta, Baja, Media};
    for (determinantes, fuertes, apoyos, esperada) in [
        (1, 0, 0, Some(Alta)),
        (0, 2, 0, Some(Alta)),
        (0, 1, 1, Some(Media)),
        (0, 1, 5, Some(Media)),
        (0, 1, 0, Some(Baja)),
        (0, 0, 2, Some(Baja)),
        (0, 0, 9, Some(Baja)),
        (0, 0, 1, None),
        (0, 0, 0, None),
    ] {
        let e = con_fuerzas(fuertes, apoyos, determinantes);
        assert_eq!(e.confianza(Hipotesis::Troyano), esperada);
    }
}

#[test]
fn s03_r16_contenido_oculto_no_sube() {
    let protegida = AnalisisApk {
        anomalias: Anomalia::TODOS.iter().copied().collect(),
        vistas: BTreeMap::from([(Referencia::CargaDinamica, Aparicion::Metodo)]),
        datos_cifrados: true,
        ..AnalisisApk::default()
    };
    let asistencia = senales(&["accesibilidad.concedido", "accesibilidad.activo"]);
    let lee = || Some(vec![servicio(&[CapacidadServicio::LeerVentana], true)]);
    for analisis in [None, Some(&protegida)] {
        let e = evidencias(&asistencia, lee(), analisis);
        assert_eq!(e.confianza(Hipotesis::ControlAmplio), Some(Confianza::Baja));
    }
}

#[test]
fn s03_r18_doble_uso_no_es_troyano() {
    let e = evidencias(
        &senales(&["identidad.doble_uso_confirmado"]),
        Some(vec![]),
        None,
    );
    assert_eq!(e.confianza(Hipotesis::DobleUso), Some(Confianza::Alta));
    assert_eq!(e.confianza(Hipotesis::Troyano), None);
    assert_eq!(e.confianza(Hipotesis::Espionaje), None);
}

#[test]
fn s03_r21_acc_03_dos_raices() {
    let acc_03 = senales(&[
        "accesibilidad.activo",
        "administrador.activo",
        "app.instalador_fuera_de_play",
    ]);
    let lee = [CapacidadServicio::LeerVentana];
    for (servicios, confianza, podria) in [
        (
            Some(vec![servicio(&lee, true)]),
            Confianza::Media,
            Confianza::Media,
        ),
        (
            Some(vec![servicio(&lee, false)]),
            Confianza::Media,
            Confianza::Media,
        ),
        (None, Confianza::Baja, Confianza::Media),
    ] {
        let r = evidencias(&acc_03, servicios, None).respaldo(Hipotesis::ControlAmplio);
        assert_eq!(r.confianza, Some(confianza));
        assert_eq!(r.podria_llegar_a, Some(podria));
        let raices: BTreeSet<_> = r
            .indicios
            .iter()
            .filter(|i| i.fuerza >= Fuerza::Apoyo)
            .map(|i| i.raiz)
            .collect();
        assert_eq!(raices.len(), 2);
        assert_eq!(confianza == podria, r.faltan.is_empty());
    }
}

fn cualquier_senales() -> impl Strategy<Value = Senales> {
    let ids: Vec<_> = IdSenal::todas()
        .filter(|s| s.ambito() == Ambito::App)
        .collect();
    let valor = prop_oneof![1 => Just(SI), 3 => Just(NO), 1 => Just(DUDA)];
    prop::collection::vec(valor, ids.len()).prop_map(move |valores| {
        let mut senales = Senales::default();
        for (&id, valor) in ids.iter().zip(valores) {
            senales.fijar(id, valor);
        }
        senales
    })
}

proptest! {
    #[test]
    fn s03_r15_propiedad_repetir_no_suma(s in cualquier_senales(), h in prop::sample::select(Hipotesis::TODOS)) {
        let mut e = evidencias(&s, None, None);
        let antes = e.confianza(h);
        let copias: Vec<_> = e
            .comprobadas
            .iter()
            .map(|i| Indicio { fuente: FuenteIndicio::Codigo(Referencia::Reflexion), ..*i })
            .collect();
        e.comprobadas.extend(copias);
        prop_assert_eq!(e.confianza(h), antes);
    }

    #[test]
    fn s03_r17_contexto_no_eleva(s in cualquier_senales(), h in prop::sample::select(Hipotesis::TODOS)) {
        let mut e = evidencias(&s, None, None);
        let antes = e.confianza(h);
        e.comprobadas.extend(IdSenal::todas().map(|id| indicio(Raiz::Senal(id), Fuerza::Contexto)));
        e.comprobadas.insert(indicio(Raiz::ContenidoOculto, Fuerza::Apoyo));
        prop_assert_eq!(e.confianza(h), antes);
    }

    #[test]
    fn s03_r19_dice_a_cuanto_llegaria(s in cualquier_senales(), cual in any::<prop::sample::Index>(),
                                      h in prop::sample::select(Hipotesis::TODOS)) {
        let antes = evidencias(&s, None, None).respaldo(h);
        let ids: Vec<_> = s.iter().map(|(id, _)| id).collect();
        let id = ids[cual.index(ids.len())];
        let mut ciega = s.clone();
        ciega.fijar(id, DUDA);
        let despues = evidencias(&ciega, None, None).respaldo(h);
        prop_assert!(despues.confianza <= antes.confianza);
        prop_assert!(despues.podria_llegar_a >= antes.confianza);
        if despues.confianza < antes.confianza {
            prop_assert!(despues.faltan.iter().any(|(i, _)| i.fuente == FuenteIndicio::Senal(id)));
        }
    }
}
