//! Suplantación en el motor (S05), con una entidad inventada. En el repositorio la lista está vacía.
#![allow(missing_docs, clippy::unwrap_used, clippy::indexing_slicing)]

mod comun;

use std::collections::BTreeSet;

use aplicacion::*;
use comun::*;
use dominio::*;
use reglas::{Canal, ConjuntoReglas};
use similitud::*;

const NO_SE: Lectura<String> = Lectura::NoComprobable(DUDA);

fn dibujo(x: usize, y: usize) -> u8 {
    if (12..20).contains(&x) || (12..20).contains(&y) {
        220
    } else {
        40
    }
}

fn icono(pintar: fn(usize, usize) -> u8) -> Icono {
    Icono::nuevo((0..1024).map(|i| pintar(i % 32, i / 32)).collect()).unwrap()
}

fn entidad() -> Protegida {
    Protegida {
        entidad: "Banco Ejemplar".to_owned(),
        paquetes: ["pe.ejemplar.app", "pe.ejemplar.negocios"]
            .map(paquete)
            .into(),
        certificados: certificado("firma del banco"),
        nombres: ["Banco Ejemplar", "Ejemplar Negocios"]
            .map(|n| Nombre::nuevo(n).unwrap())
            .into(),
        iconos: vec![HuellaDeIcono::nueva(&icono(dibujo)).unwrap()],
    }
}

fn catalogo(lista: Vec<Protegida>) -> ConApariencia<Indicadores> {
    ConApariencia {
        indicadores: Indicadores,
        protegidas: Protegidas::nuevas(lista).unwrap(),
    }
}

/// App con este paquete, firma, nombre e icono.
fn vista(quien: &str, firma: &str, nombre: &str, con_icono: bool) -> ObservacionApp {
    let mut a = por(app(quien, &[]), "a.nav");
    a.certificados_sha256 = Lectura::Presente(certificado(firma));
    a.etiqueta = Lectura::Presente(nombre.to_owned());
    a.visible = Visible {
        nombre: Lectura::Presente(nombre.to_owned()),
        icono: if con_icono {
            Lectura::Presente(icono(dibujo))
        } else {
            Lectura::Ausente
        },
    };
    a
}

/// SUP-01 como si la lista ya estuviera aprobada.
fn con_sup_01() -> ConjuntoReglas {
    let mut todos = archivos();
    let sup = todos.iter_mut().find(|(n, _)| n == "SUP-01.yaml").unwrap();
    let texto = String::from_utf8(sup.1.clone()).unwrap();
    sup.1 = texto
        .replacen("estado: inactiva", "estado: experimental", 1)
        .into_bytes();
    compilar(&todos).unwrap().para(Canal::Laboratorio).unwrap()
}

fn revisada(a: ObservacionApp) -> InformeRevision {
    let mut t = Telefono::nuevo();
    let s = solicitud("2026-12-20", Some(mediodia(20)), vec![a]);
    revisar(
        &con_sup_01(),
        &catalogo(vec![entidad()]),
        &mut t,
        &motor::GRAFO,
        s,
    )
    .unwrap()
}

fn apariencia(a: &ObservacionApp) -> [Valor; 3] {
    let v = catalogo(vec![entidad()]).comparar(a).apariencia;
    [v.nombre, v.icono, v.paquete]
}

#[test]
fn s05_r01_sin_lista_no_hace_nada() {
    let falsa = vista("a.falsa", "otra", "Banco Ejemplar", true);
    let sin = Indicadores.comparar(&falsa);
    let vacia = catalogo(vec![]);
    assert_eq!(vacia.comparar(&falsa), sin);
    assert_eq!(vacia.parecida(&falsa), None);
    for canal in [Canal::Laboratorio, Canal::Publicacion] {
        let conjunto = compilar(&archivos()).unwrap().para(canal).unwrap();
        assert!(!conjunto.reglas().iter().any(|r| r.id.texto() == "SUP-01"));
        assert!(
            conjunto
                .sin_activar()
                .iter()
                .any(|d| d.regla.id.texto() == "SUP-01")
        );
    }
    // Nadie queda «sin comprobar» por una lista que no existe.
    assert!(!una_vez(vec![falsa]).incompleta());
}

#[test]
fn s05_r02_protegida_completa() {
    let quitar: [fn(&mut Protegida); 4] = [
        |p| p.paquetes.clear(),
        |p| p.certificados.clear(),
        |p| p.nombres.clear(),
        |p| p.entidad = "  ".to_owned(),
    ];
    for quitar in quitar {
        let mut p = entidad();
        quitar(&mut p);
        assert_eq!(Protegidas::nuevas(vec![p]), Err(ErrorProtegida::Incompleta));
    }
    assert_eq!(
        Protegidas::nuevas(vec![entidad(), entidad()]),
        Err(ErrorProtegida::Repetida)
    );
}

#[test]
fn s05_r03_la_original_nunca() {
    let banco = "firma del banco";
    // La original, otra app suya, y una que ni siquiera está en la lista: las tres van con su firma.
    for (quien, nombre) in [
        ("pe.ejemplar.app", "Banco Ejemplar"),
        ("pe.ejemplar.negocios", "Ejemplar Negocios"),
        ("pe.ejemplar.beneficios", "Ejemplar Beneficios"),
    ] {
        assert_eq!(
            apariencia(&vista(quien, banco, nombre, true)),
            [NO; 3],
            "{quien}"
        );
    }
    // Cambió de clave con permiso de la anterior, y la lista aún no tiene la nueva.
    let mut rotada = vista("pe.ejemplar.app", "clave nueva", "Banco Ejemplar", true);
    rotada.certificados_anteriores = Lectura::Presente(certificado(banco));
    assert_eq!(apariencia(&rotada), [NO; 3]);
    rotada.certificados_anteriores = Lectura::NoComprobable(DUDA);
    assert_eq!(apariencia(&rotada), [Lectura::NoComprobable(DUDA); 3]);
    // Sin poder leer su firma no se sabe si es ella.
    let mut sin_firma = vista("pe.ejemplar.app", banco, "Banco Ejemplar", true);
    sin_firma.certificados_sha256 = Lectura::NoComprobable(DUDA);
    assert!(
        apariencia(&sin_firma)
            .iter()
            .all(|v| matches!(v, Lectura::NoComprobable(_)))
    );
    assert!(revisada(sin_firma).apps[0].parecida.is_none());
    assert_eq!(
        apariencia(&vista("pe.ejemplar.app", "otra", "Otra cosa", false)),
        [NO, NO, SI]
    );
}

#[test]
fn s05_r08_uno_solo_no_basta() {
    for (a, avisa) in [
        (vista("a.a", "otra", "Cupones Ejemplar", false), false),
        (vista("a.a", "otra", "Notas", true), false),
        (vista("pe.ejemplar.app", "otra", "Notas", false), false),
        (vista("a.a", "otra", "Ejemplar Perú", true), true),
        (
            vista("pe.ejemplar.app", "otra", "Banco Ejemplar", false),
            true,
        ),
    ] {
        let informe = revisada(a);
        let reglas = reglas_de(&informe, informe.apps[0].paquete.texto());
        assert_eq!(
            reglas.contains(&"SUP-01".to_owned()),
            avisa,
            "{:?}",
            informe.apps[0].paquete
        );
        assert_eq!(informe.apps[0].parecida.is_some(), avisa);
    }
}

/// El nombre inocente está en la app, y el que se ve, en el lanzador.
#[test]
fn s05_r08_mira_lo_que_ve_la_persona() {
    let mut a = vista("a.a", "otra", "Notas", true);
    a.visible.nombre = Lectura::Presente("Banco Ejemplar".to_owned());
    assert_eq!(reglas_de(&revisada(a), "a.a"), ["SUP-01"]);
}

/// El nombre de una entidad y el icono de otra no imitan a ninguna.
#[test]
fn s05_r08_en_la_misma_entidad() {
    let otra = Protegida {
        entidad: "Caja Distinta".to_owned(),
        paquetes: [paquete("pe.distinta.app")].into(),
        certificados: certificado("firma de la caja"),
        nombres: vec![Nombre::nuevo("Caja Distinta").unwrap()],
        iconos: vec![],
    };
    let a = vista("a.a", "otra", "Caja Distinta", true);
    let lista = catalogo(vec![entidad(), otra]);
    let v = lista.comparar(&a).apariencia;
    assert_eq!(
        [v.nombre, v.icono, v.paquete]
            .iter()
            .filter(|v| **v == SI)
            .count(),
        1
    );
    assert_eq!(lista.parecida(&a), None);
}

/// De Google Play no se pide dejar de usar el banco por un parecido.
#[test]
fn s05_r08_fuera_de_play() {
    let fuera = vista("a.a", "otra", "Ejemplar Perú", true);
    let de_play = ObservacionApp {
        certificados_sha256: fuera.certificados_sha256.clone(),
        etiqueta: fuera.etiqueta.clone(),
        visible: fuera.visible.clone(),
        ..app("a.a", &[])
    };
    let avisa = |a| reglas_de(&revisada(a), "a.a").contains(&"SUP-01".to_owned());
    assert!(avisa(fuera));
    assert!(!avisa(de_play));
}

#[test]
fn s05_r10_ilegible_no_es_ausente() {
    let mut a = vista("a.a", "otra", "Notas", false);
    (a.etiqueta, a.visible.nombre) = (NO_SE, NO_SE);
    a.visible.icono = Lectura::NoComprobable(DUDA);
    let duda = Lectura::NoComprobable(DUDA);
    assert_eq!(apariencia(&a), [duda, duda, NO]);
    // Un texto en el que no queda ninguna letra no es «no se parece».
    a.etiqueta = Lectura::Presente("\u{200B}★".to_owned());
    a.visible.nombre = Lectura::Ausente;
    assert_eq!(
        apariencia(&a)[0],
        Lectura::NoComprobable(Motivo::ErrorLectura)
    );
    // Un nombre leído que coincide basta, aunque el otro falte.
    a.etiqueta = Lectura::Presente("Banco Ejemplar".to_owned());
    assert_eq!(apariencia(&a), [SI, duda, NO]);
}

#[test]
fn s05_r11_no_afirma_que_es_falsa() {
    let informe = revisada(vista("a.a", "otra", "Banco Ejemplar", true));
    assert_eq!(informe.apps[0].parecida.as_deref(), Some("Banco Ejemplar"));
    let h = &informe.apps[0].resultado.hallazgos[0];
    assert!(h.titulo.starts_with("Posible") && h.explicacion.contains("app legítima"));
    assert!(!h.explicacion.contains("falsa"));
    // Quien la instaló creyendo que era su banco diría que la reconoce: no se le pregunta, se protege.
    let camino = clasificar(&informe, &Casos::new(), &paquete("a.a")).unwrap();
    assert_eq!((camino.ruta(), camino.troyano()), (Ruta::PedirAyuda, true));
}

#[test]
fn s05_r12_limites() {
    let muchas = |n: usize| -> Vec<Protegida> {
        (0..n)
            .map(|i| Protegida {
                paquetes: [paquete(&format!("a.p{i}"))].into(),
                ..entidad()
            })
            .collect()
    };
    assert!(Protegidas::nuevas(muchas(MAXIMO_PROTEGIDAS)).is_ok());
    assert_eq!(
        Protegidas::nuevas(muchas(MAXIMO_PROTEGIDAS + 1)),
        Err(ErrorProtegida::Demasiadas)
    );
    let nombres = vec![Nombre::nuevo("Ejemplar").unwrap(); 17];
    assert_eq!(
        Protegidas::nuevas(vec![Protegida {
            nombres,
            ..entidad()
        }]),
        Err(ErrorProtegida::Demasiadas)
    );
    let _: BTreeSet<Paquete> = entidad().paquetes;
}
