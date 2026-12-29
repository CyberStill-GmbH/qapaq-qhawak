//! Estado del teléfono (S08).
#![allow(missing_docs, clippy::unwrap_used, clippy::indexing_slicing)]

mod comun;

use aplicacion::contrato::escribir_informe;
use aplicacion::*;
use comun::*;
use dominio::*;
use proptest::prelude::*;
use serde_json::Value;

const NO_SE: Valor = Lectura::NoComprobable(DUDA);

fn telefono(valor: impl Fn(SenalDispositivo) -> Valor) -> ObservacionDispositivo {
    let mut senales = Senales::default();
    for &dato in SenalDispositivo::TODOS {
        let id = IdSenal::Dispositivo(dato);
        if !id.es_derivada() {
            senales.fijar(id, valor(dato));
        }
    }
    ObservacionDispositivo {
        nivel_api: 34,
        parche_seguridad: Lectura::Presente(Fecha::desde_texto("2026-12-05").unwrap()),
        senales,
    }
}

fn solo(presentes: &'static [SenalDispositivo]) -> ObservacionDispositivo {
    telefono(move |d| if presentes.contains(&d) { SI } else { NO })
}

fn con_telefono(apps: Vec<ObservacionApp>, d: Option<ObservacionDispositivo>) -> InformeRevision {
    let mut t = Telefono::nuevo();
    let reglas = t.reglas.clone();
    let mut s = solicitud("2026-12-20", Some(mediodia(20)), apps);
    s.dispositivo = d;
    revisar(&reglas, &Indicadores, &mut t, &motor::GRAFO, s).unwrap()
}

fn salida(informe: &InformeRevision) -> Value {
    serde_json::from_slice(&escribir_informe(informe).unwrap()).unwrap()
}

fn avisos(d: ObservacionDispositivo) -> Vec<String> {
    let r = con_telefono(vec![], Some(d)).dispositivo.unwrap();
    r.hallazgos.iter().map(|h| h.regla.id.to_string()).collect()
}

#[test]
fn s08_r01_nueve_datos() {
    let esquema: Value = serde_json::from_slice(
        &std::fs::read(carpeta().join("../contratos/v1/informe-revision.schema.json")).unwrap(),
    )
    .unwrap();
    let esquema = jsonschema::validator_for(&esquema).unwrap();
    for (valor, estado) in [(SI, "presente"), (NO, "ausente"), (NO_SE, "no_comprobable")] {
        let informe = salida(&con_telefono(
            vec![app("a.b", &[])],
            Some(telefono(|_| valor)),
        ));
        assert!(esquema.is_valid(&informe));
        let datos = informe["estado_del_telefono"]["datos"].as_array().unwrap();
        assert_eq!(datos.len(), 9);
        for d in datos {
            let esperado = match d["dato"].as_str().unwrap() {
                "parche_antiguo" => continue,
                "indicios_root" if estado == "ausente" => "no_comprobable",
                _ => estado,
            };
            assert_eq!(d["estado"], esperado, "{d}");
            assert_eq!(d["estado"] == "no_comprobable", d["motivo"].is_string());
            for texto in ["texto", "por_que", "cuando_es_normal"] {
                assert!(d[texto].as_str().unwrap().len() > 10);
            }
        }
    }
    assert!(salida(&con_telefono(vec![], None))["estado_del_telefono"].is_null());
}

/// Un teléfono corriente: Android nunca deja descartar el root. Eso no puede dejar toda revisión «incompleta».
#[test]
fn s08_r01_un_telefono_corriente_no_queda_incompleto() {
    let corriente = telefono(|d| match d {
        SenalDispositivo::IndiciosRoot | SenalDispositivo::DepuracionInalambrica => NO_SE,
        _ => NO,
    });
    let informe = con_telefono(vec![app("a.b", &[])], Some(corriente));
    assert!(!informe.incompleta());
    // Lo que falta consta en su sitio.
    let datos = salida(&informe)["estado_del_telefono"]["datos"].clone();
    let sin_saber = datos
        .as_array()
        .unwrap()
        .iter()
        .filter(|d| d["estado"] == "no_comprobable");
    assert_eq!(sin_saber.count(), 2);
}

#[test]
fn s08_r02_solo_informan() {
    let conjunto = laboratorio();
    let del_telefono: Vec<_> = (conjunto.reglas().iter())
        .filter(|r| r.ambito() == Ambito::Dispositivo)
        .collect();
    assert_eq!(del_telefono.len(), 4);
    for r in del_telefono {
        assert_eq!(r.gravedad, Gravedad::Informativa, "{}", r.id);
        assert_eq!(r.clasificacion, Clasificacion::ConfiguracionDeRiesgo);
        assert_eq!(r.estado, reglas::Estado::Experimental);
        assert!(
            r.explicacion.contains("Es información, no un ataque"),
            "{}",
            r.id
        );
    }
    let texto = salida(&con_telefono(vec![], Some(telefono(|_| SI)))).to_string();
    for puntaje in ["puntaje", "puntos", "%"] {
        assert!(!texto.contains(puntaje));
    }
}

#[test]
fn s08_r04_antiguedad_del_parche() {
    let con = |parche: Lectura<&str>| {
        let parche_seguridad = match parche {
            Lectura::Presente(p) => Lectura::Presente(Fecha::desde_texto(p).unwrap()),
            Lectura::Ausente => Lectura::Ausente,
            Lectura::NoComprobable(m) => Lectura::NoComprobable(m),
        };
        let d = ObservacionDispositivo {
            parche_seguridad,
            ..telefono(|_| NO)
        };
        let senales = d.senales_completas(Fecha::desde_texto("2026-12-20").unwrap());
        senales.valor(senal("dispositivo.parche_antiguo"))
    };
    assert_eq!(con(Lectura::Presente("2025-12-20")), NO, "365 días");
    assert_eq!(con(Lectura::Presente("2025-12-19")), SI, "366 días");
    // Un reloj anterior al propio parche no sirve para saberlo.
    assert!(matches!(
        con(Lectura::Presente("2026-12-21")),
        Lectura::NoComprobable(_)
    ));
    assert_eq!(
        con(Lectura::NoComprobable(Motivo::ErrorLectura)),
        Lectura::NoComprobable(Motivo::ErrorLectura)
    );
}

#[test]
fn s08_r05_root_nunca_descartado() {
    for valor in [NO, NO_SE] {
        let dato = DatoDelTelefono {
            dato: SenalDispositivo::IndiciosRoot,
            valor,
        };
        assert_eq!(dato.frase(), "No se puede saber si tiene acceso root");
    }
    assert!(!avisos(telefono(|_| SI)).iter().any(|r| r.contains("root")));
    let root = senal("dispositivo.indicios_root");
    let hoy = Fecha::desde_texto("2026-12-20").unwrap();
    let valor = telefono(|_| NO).senales_completas(hoy).valor(root);
    assert!(matches!(valor, Lectura::NoComprobable(_)));
}

#[test]
fn s08_r06_con_administracion() {
    for (valor, dice) in [(SI, true), (NO, false), (NO_SE, true)] {
        let d = telefono(|d| {
            if d == SenalDispositivo::ConAdministracion {
                valor
            } else {
                NO
            }
        });
        let nota = salida(&con_telefono(vec![], Some(d)))["estado_del_telefono"]["nota"].clone();
        assert_eq!(nota.is_string(), dice);
        assert!(!dice || nota.as_str().unwrap().contains("empresa"));
    }
}

fn cadena_03(quien: &str) -> ObservacionApp {
    con(
        servicio(
            por(
                app(
                    "a.oculta",
                    &[
                        "accesibilidad.activo",
                        "administrador.activo",
                        "app.sin_icono_visible",
                    ],
                ),
                quien,
            ),
            &TODO_EL_CONTROL,
        ),
        &[],
    )
}

#[test]
fn s08_r08_solo_con_relacion() {
    use SenalDispositivo::{
        CertificadosAnadidos, DepuracionUsb, SinBloqueoPantalla, VpnEnRedActiva,
    };
    let contexto = |app: ObservacionApp, d, cual: &str| {
        let informe = con_telefono(vec![app], Some(solo(d)));
        cadena(&informe, cual).map(|c| c.contexto.clone())
    };
    let adb = "com.android.shell";
    let depura = Some(vec![ContextoDeCadena::DepuracionActivada]);
    assert_eq!(contexto(cadena_03(adb), &[DepuracionUsb], "CAD-03"), depura);
    assert_eq!(
        contexto(cadena_03("a.nav"), &[DepuracionUsb], "CAD-03"),
        Some(vec![])
    );
    assert_eq!(
        contexto(cadena_03("a.nav"), &[SinBloqueoPantalla], "CAD-03"),
        Some(vec![ContextoDeCadena::SinBloqueo])
    );
    assert_eq!(
        contexto(troyano("a.b", "a.nav"), &[SinBloqueoPantalla], "CAD-01"),
        Some(vec![])
    );
    assert_eq!(
        contexto(
            cadena_03(adb),
            &[CertificadosAnadidos, VpnEnRedActiva],
            "CAD-03"
        ),
        Some(vec![])
    );
    // No culpa a nadie de haberlo tenido en la mano.
    assert_eq!(
        ContextoDeCadena::SinBloqueo.descripcion(),
        "Hoy el teléfono no tiene bloqueo de pantalla"
    );
}

#[test]
fn s04_r30_el_contexto_va_aparte() {
    let con = |d| {
        let informe = con_telefono(vec![cadena_03("com.android.shell")], Some(solo(d)));
        historias(&informe).grupos.clone()
    };
    let (sin, mut todo) = (con(&[]), con(SenalDispositivo::TODOS));
    let mut mayor = 0;
    for cadena in todo.iter_mut().flat_map(|g| &mut g.cadenas) {
        mayor = mayor.max(cadena.contexto.len());
        cadena.contexto.clear();
    }
    assert_eq!(mayor, 2);
    assert_eq!(sin, todo);
}

#[test]
fn s08_r09_sin_identificadores() {
    let esquema = std::fs::read_to_string(
        carpeta().join("../contratos/v1/observacion-dispositivo.schema.json"),
    )
    .unwrap();
    let esquema: Value = serde_json::from_str(&esquema).unwrap();
    let campos: Vec<_> = esquema["properties"]
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    assert_eq!(
        campos,
        [
            "contrato",
            "nivel_api",
            "parche_seguridad",
            "senales",
            "tipo"
        ]
    );
    assert_eq!(esquema["additionalProperties"], false);
}

#[test]
fn s08_r10_sin_regla() {
    use SenalDispositivo::{
        ConAdministracion, IndiciosRoot, OpcionesDesarrollador, VpnEnRedActiva,
    };
    assert!(
        avisos(solo(&[
            VpnEnRedActiva,
            ConAdministracion,
            OpcionesDesarrollador,
            IndiciosRoot
        ]))
        .is_empty()
    );
    assert_eq!(avisos(telefono(|_| SI)), ["DIS-01", "DIS-02", "DIS-03"]);
}

#[test]
fn s08_r11_cada_regla_abre_su_ajuste() {
    let mut d = telefono(|_| SI);
    d.parche_seguridad = Lectura::Presente(Fecha::desde_texto("2020-01-01").unwrap());
    let informe = con_telefono(vec![], Some(d));
    let ajustes = ajustes_de_riesgo(&informe);
    assert_eq!(ajustes.len(), 4);
    for a in ajustes {
        assert!(a.aviso.contains("puede notar") && a.aviso.contains("pide ayuda"));
        assert!(!a.pasos.is_empty());
        for paso in a.pasos {
            assert_ne!(
                paso.ficha(34).accion,
                AccionSistema::Indicaciones,
                "{paso:?}"
            );
        }
    }
}

proptest! {
    #[test]
    fn s08_r07_no_toca_las_apps(valores in prop::collection::vec(0usize..3, SenalDispositivo::TODOS.len())) {
        let apps = || vec![cadena_03("com.android.shell"), troyano("a.b", "a.nav"), app("doble.b", &[])];
        let d = telefono(|d| [SI, NO, NO_SE][valores[d as usize]]);
        let (sin, con) = (con_telefono(apps(), None), con_telefono(apps(), Some(d)));
        prop_assert_eq!(&sin.apps, &con.apps);
        prop_assert_eq!(sin.incompleta(), con.incompleta());
        let grupos = |i: &InformeRevision| {
            let mut g = historias(i).grupos.clone();
            g.iter_mut().flat_map(|g| &mut g.cadenas).for_each(|c| c.contexto.clear());
            g
        };
        prop_assert_eq!(grupos(&sin), grupos(&con));
    }
}
