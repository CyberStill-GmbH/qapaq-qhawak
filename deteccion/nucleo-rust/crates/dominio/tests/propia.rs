//! S07: avisos sobre la propia Qhawak.
#![allow(missing_docs, clippy::unwrap_used)]

use std::collections::BTreeSet;

use dominio::*;

const SI: Valor = Lectura::Presente(());
const NO: Valor = Lectura::Ausente;
const DUDA: Valor = Lectura::NoComprobable(Motivo::ErrorLectura);

fn huella(byte: u8) -> HuellaSha256 {
    HuellaSha256::desde_bytes([byte; 32])
}

fn apps(nombres: &[&str]) -> Lectura<BTreeSet<Paquete>> {
    Lectura::Presente(nombres.iter().map(|n| Paquete::nuevo(n).unwrap()).collect())
}

fn tranquila() -> ObservacionPropia {
    ObservacionPropia {
        paquete: Paquete::nuevo("pe.qhawak").unwrap(),
        certificados: Lectura::Presente(BTreeSet::from([huella(1)])),
        depurable: NO,
        depurador: NO,
        accesibilidad_en_marcha: apps(&["pe.qhawak"]),
        accesibilidad_autorizada: apps(&[]),
        ventana_tapada: NO,
        datos_danados: vec![NO, NO, NO],
    }
}

fn valor(propia: &ObservacionPropia, cual: AvisoPropio) -> Valor {
    let avisos = propia.avisos(Some(&huella(1)));
    avisos.into_iter().find(|(a, _)| *a == cual).unwrap().1
}

fn esperado(valores: &[Valor]) -> Option<bool> {
    if valores.contains(&SI) {
        Some(true)
    } else if valores.iter().all(|v| *v == NO) {
        Some(false)
    } else {
        None
    }
}

#[test]
fn s07_r11_lo_ilegible_no_es_ausente() {
    let avisos = tranquila().avisos(Some(&huella(1)));
    assert_eq!(avisos.len(), 5);
    assert!(avisos.iter().all(|(_, v)| *v == NO), "{avisos:?}");
    let lista = |v| match v {
        Lectura::Presente(()) => apps(&["a.b"]),
        Lectura::Ausente => apps(&[]),
        Lectura::NoComprobable(m) => Lectura::NoComprobable(m),
    };
    for a in [SI, NO, DUDA] {
        for b in [SI, NO, DUDA] {
            let mut p = tranquila();
            (p.depurable, p.depurador) = (a, b);
            assert_eq!(
                valor(&p, AvisoPropio::Depuracion).comprobado(),
                esperado(&[a, b])
            );
            let mut p = tranquila();
            (p.accesibilidad_en_marcha, p.accesibilidad_autorizada) = (lista(a), lista(b));
            let ajena = valor(&p, AvisoPropio::AccesibilidadAjena).comprobado();
            assert_eq!(ajena, esperado(&[a, b]));
            // Con accesibilidad ajena, o sin saberlo, nunca se afirma que nada tape la ventana.
            let tapada = valor(&p, AvisoPropio::VentanaTapada).comprobado();
            assert_eq!(tapada, (ajena == Some(false)).then_some(false));
            for c in [SI, NO, DUDA] {
                let mut p = tranquila();
                p.datos_danados = vec![a, b, c];
                let danados = valor(&p, AvisoPropio::DatosDanados).comprobado();
                assert_eq!(danados, esperado(&[a, b, c]));
            }
        }
    }
    let mut p = tranquila();
    p.datos_danados.clear();
    assert_eq!(valor(&p, AvisoPropio::DatosDanados).comprobado(), None);
    p.accesibilidad_en_marcha = apps(&["a.b"]);
    p.ventana_tapada = SI;
    assert_eq!(valor(&p, AvisoPropio::VentanaTapada), SI);
}

#[test]
fn s07_r12_sin_huella_no_se_sabe() {
    let sin_huella = tranquila().avisos(None);
    assert_eq!(sin_huella.first().unwrap().0, AvisoPropio::FirmaDistinta);
    assert_eq!(sin_huella.first().unwrap().1.comprobado(), None);
    let firma = |certificados| {
        let p = ObservacionPropia {
            certificados,
            ..tranquila()
        };
        valor(&p, AvisoPropio::FirmaDistinta).comprobado()
    };
    assert_eq!(
        firma(Lectura::Presente(BTreeSet::from([huella(2)]))),
        Some(true)
    );
    // La oficial acompañada de otra tampoco es la nuestra.
    let dos = BTreeSet::from([huella(1), huella(2)]);
    assert_eq!(firma(Lectura::Presente(dos)), Some(true));
    assert_eq!(firma(Lectura::Ausente), None);
    assert_eq!(firma(Lectura::NoComprobable(Motivo::ErrorLectura)), None);
}

#[test]
fn s07_r13_lector_de_pantalla() {
    let mut p = tranquila();
    p.accesibilidad_en_marcha = apps(&["pe.qhawak", "a.lector"]);
    assert_eq!(valor(&p, AvisoPropio::AccesibilidadAjena), SI);
    let nombres: Vec<_> = p.con_accesibilidad().iter().map(|a| a.texto()).collect();
    assert_eq!(nombres, ["a.lector"]);
    let texto = AvisoPropio::AccesibilidadAjena.descripcion();
    for parte in [
        "lector de pantalla",
        "no la quites todavía",
        "desde otro teléfono",
    ] {
        assert!(texto.contains(parte), "{parte}");
    }
    for aviso in AvisoPropio::TODOS {
        let texto = aviso.descripcion().to_lowercase();
        for palabra in ["peligros", "comprometid", "hacke", "a salvo"] {
            assert!(!texto.contains(palabra), "{texto}");
        }
    }
}

#[test]
fn s07_r16_no_se_guarda() {
    let mut p = tranquila();
    p.accesibilidad_en_marcha = apps(&["a.lector"]);
    let registrado = format!("{p:?} {:?}", p.avisos(None));
    assert!(!registrado.contains("a.lector") && !registrado.contains("qhawak"));
}
