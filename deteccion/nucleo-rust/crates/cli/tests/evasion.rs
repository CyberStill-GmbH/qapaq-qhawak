//! S07: maneras generales de esconderse, con las reglas del repositorio.
#![allow(
    missing_docs,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic
)]

mod comun;

use std::collections::BTreeSet;

use aplicacion::contrato::{ErrorContrato, leer_observacion_app, limites};
use aplicacion::*;
use comun::*;
use dominio::*;
use proptest::prelude::*;
use reglas::Canal;

fn retirado(t: &mut Telefono, dia: i64, app: ObservacionApp) -> Option<String> {
    let informe = t.dia(dia, vec![app]);
    let fecha = informe.apps[0].icono_retirado?;
    Some(fecha.to_string())
}

const SIN_ICONO: &str = "app.sin_icono_visible";

#[test]
fn s07_r01_todas_las_reglas_del_repositorio() {
    // Compilar ya ejecuta cada evasión: aquí se comprueba que todas tengan las suyas.
    let fuentes = compilar(&archivos()).unwrap();
    let catalogo = fuentes.catalogo();
    let conjunto = fuentes.para(Canal::Laboratorio).unwrap();
    let de_apps = (conjunto.reglas().iter()).filter(|r| r.ambito() == Ambito::App);
    // SUP-01 es de apps y no entra en ningún canal, pero también tiene las suyas.
    let inactivas = conjunto.sin_activar().len();
    assert_eq!(
        catalogo.matches("Cómo se puede burlar").count(),
        de_apps.count() + inactivas
    );
}

#[test]
fn s07_r05_repartir_no_suma() {
    let informe = una_vez(vec![
        servicio(
            por(app("a.uno", &["accesibilidad.activo"]), "a.x"),
            &TODO_EL_CONTROL,
        ),
        por(
            app("a.dos", &["sms.concedido", "superposicion.concedido"]),
            "a.x",
        ),
    ]);
    for nombre in ["a.uno", "a.dos"] {
        let reglas = reglas_de(&informe, nombre);
        assert!(!reglas.iter().any(|r| r.starts_with("TRO")), "{reglas:?}");
    }
}

#[test]
fn s07_r06_nombre_del_sistema() {
    let mut falsa = troyano("com.android.settings.x", "a.trae");
    falsa.etiqueta = Lectura::Presente("Ajustes del sistema".to_owned());
    let informe = una_vez(vec![falsa]);
    assert_eq!(reglas_de(&informe, "com.android.settings.x"), ["TRO-01"]);
    assert!(!informe.apps[0].del_sistema);
}

#[test]
fn s07_r07_icono_retirado() {
    let mut t = Telefono::nuevo();
    let (con_icono, sin) = (|| app("a.b", &[]), || app("a.b", &[SIN_ICONO]));
    assert_eq!(retirado(&mut t, 1, con_icono()), None);
    let visto = Some("2026-12-01".to_owned());
    assert_eq!(retirado(&mut t, 5, sin()), visto);
    let informe = t.dia(9, vec![sin()]);
    assert_eq!(informe.apps[0].icono_retirado.map(|f| f.to_string()), visto);
    let salida = contrato::escribir_informe(&informe).unwrap();
    let salida = String::from_utf8(salida).unwrap();
    assert!(salida.contains("no la quites todavía. Pide ayuda a Seguridad desde otro teléfono"));
    // Solo se cuenta: ninguna regla lo usa.
    assert!(informe.apps[0].resultado.hallazgos.is_empty());
    aceptar_cambios(&mut t, &informe.apps[0]).unwrap();
    assert_eq!(retirado(&mut t, 12, sin()), None);
}

#[test]
fn s07_r07_icono_que_no_se_sabe() {
    let ver = |antes: ObservacionApp, ahora: ObservacionApp| {
        let mut t = Telefono::nuevo();
        t.dia(1, vec![antes]);
        retirado(&mut t, 5, ahora)
    };
    let sin = || app("a.b", &[SIN_ICONO]);
    assert!(ver(app("a.b", &[]), sin()).is_some());
    assert_eq!(ver(duda(app("a.b", &[]), SIN_ICONO), sin()), None);
    assert_eq!(ver(app("a.b", &[]), duda(sin(), SIN_ICONO)), None);
    assert_eq!(
        ver(app("a.b", &[]), con(sin(), &["app.app_del_sistema"])),
        None
    );
    assert_eq!(
        ver(app("a.b", &[]), duda(sin(), "app.app_del_sistema")),
        None
    );
    for habilitada in [Lectura::Presente(false), Lectura::NoComprobable(DUDA)] {
        let mut apagada = sin();
        apagada.instalacion.habilitada = habilitada;
        assert_eq!(ver(app("a.b", &[]), apagada), None);
    }
}

#[test]
fn s07_r08_datos_enormes() {
    const EJEMPLO: &str =
        include_str!("../../../../contratos/v1/ejemplos/validos/app-completa.json");
    let base: serde_json::Value = serde_json::from_str(EJEMPLO).unwrap();
    let leer = |campo: &str, valor: serde_json::Value| {
        let mut otra = base.clone();
        otra[campo] = serde_json::json!({"estado": "presente", "valor": valor});
        leer_observacion_app(otra.to_string().as_bytes())
    };
    let largo = |n| serde_json::Value::from("a".repeat(n));
    assert!(leer("etiqueta", largo(limites::ETIQUETA_CARACTERES)).is_ok());
    assert!(leer("etiqueta", largo(limites::ETIQUETA_CARACTERES + 1)).is_err());
    assert!(leer("instalador", largo(256)).is_err());
    let huellas = |n: usize| {
        let todas = (0..n).map(|i| serde_json::Value::from(format!("{i:064x}")));
        serde_json::Value::Array(todas.collect())
    };
    assert!(leer("certificados_sha256", huellas(limites::CERTIFICADOS)).is_ok());
    assert!(leer("certificados_sha256", huellas(limites::CERTIFICADOS + 1)).is_err());
    let enorme = vec![b' '; limites::OBSERVACION_BYTES + 1];
    let error = ErrorContrato::DemasiadoGrande(limites::OBSERVACION_BYTES);
    assert_eq!(leer_observacion_app(&enorme), Err(error));

    let muchas = |n| (0..n).map(|i| app(&format!("a.a{i}"), &[])).collect();
    let mut t = Telefono::nuevo();
    let error = t.intentar("2026-12-20", Some(mediodia(20)), muchas(MAXIMO_APPS + 1));
    let error = error.unwrap_err();
    assert_eq!(error, ErrorRevision::DemasiadasApps);
    assert!(error.to_string().contains("2000"));
}

#[test]
fn s07_r09_reloj_movido() {
    let vistas = |dias: [i64; 3]| {
        let mut t = Telefono::nuevo();
        let mut informe = None;
        for dia in dias {
            informe = Some(t.dia(dia, vec![troyano("a.mala", "a.trae"), app("espia.x", &[])]));
        }
        let apps = informe.unwrap().apps.into_iter();
        apps.map(|a| a.resultado).collect::<Vec<_>>()
    };
    let normal = vistas([10, 11, 12]);
    assert!(normal.iter().all(|r| !r.hallazgos.is_empty()));
    assert_eq!(normal, vistas([10, 11, 28]));
    assert_eq!(normal, vistas([10, 11, 2]));
    assert_eq!(normal, vistas([28, 1, 15]));
}

#[test]
fn s07_r14_no_cambia_la_revision() {
    // Los avisos no entran en la revisión, así que ni el informe ni lo guardado pueden depender de ellos.
    let mut base = Telefono::nuevo();
    let antes = base.dia(20, vec![troyano("a.mala", "a.trae")]);
    let propia = ObservacionPropia {
        paquete: antes.apps[0].paquete.clone(),
        certificados: Lectura::Presente(BTreeSet::new()),
        depurable: SI,
        depurador: SI,
        accesibilidad_en_marcha: Lectura::Presente(BTreeSet::from([paquete("a.lector")])),
        accesibilidad_autorizada: Lectura::NoComprobable(DUDA),
        ventana_tapada: SI,
        datos_danados: vec![SI],
    };
    let mut otro = Telefono::nuevo();
    assert!(propia.avisos(None).iter().any(|(_, v)| *v == SI));
    assert_eq!(otro.dia(20, vec![troyano("a.mala", "a.trae")]), antes);
    assert_eq!(otro.base, base.base);
    assert!(
        !String::from_utf8(otro.base.unwrap())
            .unwrap()
            .contains("a.lector")
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    /// Se quita la lectura de algunas señales de una app cualquiera.
    #[test]
    fn s07_r04_no_poder_leer_no_rebaja(
        valores in proptest::collection::vec(any::<(bool, bool)>(), IdSenal::todas().count()),
        nombre in prop::sample::select(vec!["a.b", "espia.b", "supervision.b", "doble.b", "familia.b", "nombre.b"]),
        de_otra in any::<bool>(),
        detalle in any::<bool>(),
    ) {
        let mut clara = app(nombre, &[]);
        if de_otra {
            clara = por(clara, "a.trae");
        }
        if detalle {
            clara = servicio(clara, &TODO_EL_CONTROL);
        }
        let mut ciega = clara.clone();
        for (id, (presente, ilegible)) in IdSenal::todas().zip(valores) {
            if id.ambito() == Ambito::App && !id.es_derivada() {
                if presente {
                    clara.senales.fijar(id, SI);
                    ciega.senales.fijar(id, SI);
                }
                if ilegible {
                    ciega.senales.fijar(id, Lectura::NoComprobable(DUDA));
                }
            }
        }
        let mirar = |app| {
            let r = una_vez(vec![app]).apps.remove(0).resultado;
            let guias = (r.hallazgos.iter().map(|h| h.guia))
                .chain(r.sin_comprobar.iter().map(|s| s.guia));
            let pasos: BTreeSet<_> = guias.flat_map(|g| g.proteccion().to_vec()).collect();
            (r.gravedad().max(r.gravedad_sin_comprobar()), pasos)
        };
        let (antes, despues) = (mirar(clara), mirar(ciega));
        prop_assert!(despues.0 >= antes.0, "{antes:?} {despues:?}");
        prop_assert!(despues.1.is_superset(&antes.1), "{antes:?} {despues:?}");
    }
}

#[test]
fn s07_r07_icono_tras_cambiar_el_certificado() {
    let mut t = Telefono::nuevo();
    let otra = |mut a: ObservacionApp| {
        a.certificados_sha256 = Lectura::Presente(certificado("otra"));
        a
    };
    t.dia(1, vec![app("a.b", &[])]);
    // La persona no llega a aceptar el cambio.
    for dia in [3, 4] {
        t.dia(dia, vec![otra(app("a.b", &[]))]);
    }
    let informe = t.dia(5, vec![otra(app("a.b", &["app.sin_icono_visible"]))]);
    let visto = informe.apps[0].icono_retirado.map(|f| f.to_string());
    assert_eq!(visto.as_deref(), Some("2026-12-04"));
}
