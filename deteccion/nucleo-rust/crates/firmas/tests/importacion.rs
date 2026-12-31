//! Importación estricta y paquete compilado. Ejecutar con `--all-features`.
#![cfg(feature = "compilador")]
#![allow(missing_docs, clippy::unwrap_used, clippy::indexing_slicing)]

use std::collections::BTreeSet;

use aplicacion::CatalogoIndicadores;
use dominio::{HuellaSha1, Paquete};
use firmas::compilador::{Fuentes, Totales, contar, importar};
use firmas::{
    ErrorIndicador, ErrorIndicadores, Familia, Indicadores, Tienda, Tipo, escribir_indicadores,
    leer_indicadores, limites,
};

/// Commit `426156175adc84af7fbdd41486c046f9ecb40436`.
const REALES: Fuentes<'static> = Fuentes {
    espionaje: include_bytes!("../../../../firmas/stalkerware-indicators/ioc.yaml"),
    supervision: include_bytes!("../../../../firmas/stalkerware-indicators/watchware.yaml"),
    fuente: include_bytes!("../../../../firmas/stalkerware-indicators/fuente.yaml"),
    reclasificacion: include_bytes!("../../../../firmas/reclasificacion.yaml"),
    tiendas: include_bytes!("../../../../firmas/tiendas.yaml"),
};

const IOC: &str = include_str!("datos/stalkerware-indicators/ioc.yaml");
const WATCHWARE: &str = include_str!("datos/stalkerware-indicators/watchware.yaml");
const FUENTE: &str = include_str!("datos/stalkerware-indicators/fuente.yaml");
const RECLASIFICACION: &str = include_str!("datos/reclasificacion.yaml");
const TIENDAS: &str = include_str!("datos/tiendas.yaml");

fn sinteticos() -> Indicadores {
    importar(3, fuentes(IOC, WATCHWARE, FUENTE, TIENDAS)).unwrap()
}

fn fuentes<'a>(ioc: &'a str, watchware: &'a str, fuente: &'a str, tiendas: &'a str) -> Fuentes<'a> {
    Fuentes {
        espionaje: ioc.as_bytes(),
        supervision: watchware.as_bytes(),
        fuente: fuente.as_bytes(),
        reclasificacion: RECLASIFICACION.as_bytes(),
        tiendas: tiendas.as_bytes(),
    }
}

fn cambiar(texto: &str, antes: &str, despues: &str) -> String {
    assert!(texto.contains(antes), "{antes}");
    texto.replacen(antes, despues, 1)
}

/// Si la fuente fijada cambia, estos números cambian y el CI falla.
#[test]
fn los_totales_del_commit_fijado_no_cambian() {
    let [espionaje, supervision] = contar(REALES).unwrap();
    assert_eq!(espionaje.familias, 149);
    assert_eq!(espionaje.paquete_y_certificado, 108);
    // Las 41 a las que les falta el paquete, el certificado o los dos.
    let sin_ambos = espionaje.solo_paquete + espionaje.solo_certificado + espionaje.ninguno;
    assert_eq!(sin_ambos, 41);
    let detalle = (
        espionaje.solo_paquete,
        espionaje.solo_certificado,
        espionaje.ninguno,
    );
    assert_eq!(detalle, (22, 2, 17));
    assert_eq!(
        supervision,
        Totales {
            familias: 27,
            paquete_y_certificado: 13,
            solo_paquete: 14,
            solo_certificado: 0,
            ninguno: 0,
        }
    );
}

#[test]
fn los_indicadores_reales_se_importan_enteros() {
    let indicadores = importar(1, REALES).unwrap();
    let de = |tipo| {
        indicadores
            .familias()
            .iter()
            .filter(move |f| f.tipo == tipo)
    };
    assert_eq!(de(Tipo::Supervision).count(), 27);
    // 149 menos las 17 sin datos y las 2 que cuentan como supervisión. La de doble uso es una parte de `Traccar`.
    assert_eq!(de(Tipo::Espionaje).count(), 130);
    assert_eq!(de(Tipo::DobleUso).count(), 1);
    assert_eq!(de(Tipo::DeQuienSupervisa).count(), 1);
    let confirmables = de(Tipo::Espionaje)
        .filter(|f| !f.paquetes.is_empty() && !f.certificados.is_empty())
        .count();
    assert_eq!(confirmables, 106);
    // Reclasificar no pierde ningún paquete.
    let paquetes: BTreeSet<&Paquete> = indicadores
        .familias()
        .iter()
        .filter(|f| matches!(f.tipo, Tipo::Espionaje | Tipo::DobleUso))
        .flat_map(|f| &f.paquetes)
        .collect();
    assert_eq!(paquetes.len(), 611);
    assert_eq!(indicadores.tiendas(), [], "cada tienda necesita aprobación");
    assert!(indicadores.atribucion().contains("CC BY 4.0"));
}

#[test]
fn el_paquete_es_reproducible_y_se_lee_igual() {
    for indicadores in [importar(1, REALES).unwrap(), sinteticos()] {
        let bytes = escribir_indicadores(&indicadores).unwrap();
        assert_eq!(leer_indicadores(&bytes).unwrap(), indicadores);
        assert_eq!(
            escribir_indicadores(&leer_indicadores(&bytes).unwrap()).unwrap(),
            bytes
        );
    }
    assert_eq!(sinteticos().version(), 3);
}

#[test]
fn rechaza_claves_desconocidas_duplicados_y_formatos_invalidos() {
    let certificado = "C1C1C1C1C1C1C1C1C1C1C1C1C1C1C1C1C1C1C1C1";
    let casos = [
        (
            "  names: [EspiaUno, Uno]\n",
            "  nombres: [Uno]\n",
            "nombres",
        ),
        // Con espacio antes de los dos puntos también es una clave: contar texto no la vería.
        (
            "  names: [EspiaUno, Uno]\n",
            "  nombres : [Uno]\n",
            "nombres",
        ),
        ("    ips: [192.0.2.1]\n", "    puertos: [80]\n", "puertos"),
        (
            "  type: stalkerware\n",
            "  type: stalkerware\n  type: stalkerware\n",
            "type",
        ),
        ("  type: stalkerware\n", "", "type"),
        ("type: stalkerware", "type: adware", "tipo inesperado"),
        ("name: EspiaDos", "name: EspiaUno", "familia repetida"),
        ("name: EspiaDos", "name: ESPIAUNO", "familia repetida"),
        (
            "[pe.ejemplo.espia, pe.ejemplo.espia.dos]",
            "[pe.ejemplo.espia, pe.ejemplo.espia]",
            "packages repetido",
        ),
        ("pe.ejemplo.espia,", "pe.ejemplo espia,", "paquete inválido"),
        ("pe.ejemplo.espia,", "sinpuntos,", "paquete inválido"),
        (certificado, "C1C1", "certificado inválido"),
        (
            certificado,
            "c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1",
            "certificado inválido",
        ),
        ("192.0.2.1", "192.0.2.999", "c2.ips con formato inválido"),
        (
            "espia.ejemplo.test",
            "\"espia ejemplo\"",
            "websites con formato",
        ),
        ("packages: [pe.ejemplo.espia,", "packages: [[pe.a],", ""),
        ("- name: EspiaUno", "- name: [EspiaUno]", ""),
    ];
    for (antes, despues, esperado) in casos {
        let ioc = cambiar(IOC, antes, despues);
        let error = importar(1, fuentes(&ioc, WATCHWARE, FUENTE, TIENDAS)).unwrap_err();
        assert_eq!(error.archivo, "ioc.yaml", "{despues}");
        assert!(error.motivo.contains(esperado), "{despues}: {error}");
    }
    assert!(importar(1, fuentes("[]", WATCHWARE, FUENTE, TIENDAS)).is_err());
    assert!(importar(1, fuentes("", WATCHWARE, FUENTE, TIENDAS)).is_err());
}

/// Un dato compartido entre familias puede ser un error de la fuente: alguien debe revisarlo antes de admitirlo.
#[test]
fn una_rareza_nueva_o_que_ya_no_existe_detiene_la_importacion() {
    let c1 = "C1C1C1C1C1C1C1C1C1C1C1C1C1C1C1C1C1C1C1C1";
    let c2 = "C2C2C2C2C2C2C2C2C2C2C2C2C2C2C2C2C2C2C2C2";
    let c4 = "C4C4C4C4C4C4C4C4C4C4C4C4C4C4C4C4C4C4C4C4";
    let compartido = cambiar(IOC, c2, c1);
    let paquete = cambiar(IOC, "pe.ejemplo.sincertificado", "pe.ejemplo.otra");
    let nombre = cambiar(IOC, "name: SinCertificado", "name: Parental");
    let con_supervision = cambiar(IOC, c1, c4);
    let otra_grafia = cambiar(IOC, "name: SinCertificado", "name: PARENTAL");
    let mismo_sitio = cambiar(IOC, "espia.ejemplo.test", "Parental.ejemplo.test");
    let con_guion = cambiar(IOC, "name: SinCertificado", "name: Paren-tal");
    let otro_nombre = cambiar(IOC, "[EspiaUno, Uno]", "[EspiaUno, Parental]");
    let con_www = cambiar(IOC, "espia.ejemplo.test", "www.parental.ejemplo.test");
    let sin_rareza = cambiar(
        IOC,
        "pe.ejemplo.otra, pe.ejemplo.espia.dos",
        "pe.ejemplo.otra",
    );
    for (ioc, esperado) in [
        (&compartido, "certificados_en_varias_familias: sin declarar"),
        (
            &con_supervision,
            "certificados_en_varias_familias: sin declarar",
        ),
        (&paquete, "paquetes_en_varias_familias: sin declarar"),
        (&nombre, "en_las_dos_listas: sin declarar"),
        (&otra_grafia, "en_las_dos_listas: sin declarar PARENTAL"),
        (&mismo_sitio, "sitios_en_las_dos_listas: sin declarar"),
        (&con_guion, "en_las_dos_listas: sin declarar Paren-tal"),
        (
            &otro_nombre,
            "nombres_en_las_dos_listas: sin declarar parental",
        ),
        (&con_www, "sitios_en_las_dos_listas: sin declarar"),
        (&sin_rareza, "paquetes_en_varias_familias: ya no existe"),
    ] {
        let error = importar(1, fuentes(ioc, WATCHWARE, FUENTE, TIENDAS)).unwrap_err();
        assert!(error.motivo.starts_with(esperado), "{error}");
    }
}

#[test]
fn la_procedencia_y_las_tiendas_tambien_se_validan() {
    for (antes, despues) in [
        ("licencia: CC-BY-4.0", "licencia: GPL-3.0"),
        ("https://ejemplo.test", "http://ejemplo.test"),
        ("importado: 2026-12-26", "importado: 2026-02-30"),
        ("0000000000000000000000000000000000000000", "main"),
        ("licencia: CC-BY-4.0", "licencia: CC-BY-4.0\nnota: x"),
    ] {
        let fuente = cambiar(FUENTE, antes, despues);
        assert!(importar(1, fuentes(IOC, WATCHWARE, &fuente, TIENDAS)).is_err());
    }
    let sin_prueba = "tiendas: [{ paquete: pe.a, fuente: \"https://a.test\" }]";
    let sin_fuente = cambiar(TIENDAS, "https://ejemplo.test/tienda", "de memoria");
    let sin_dominio = cambiar(TIENDAS, "https://ejemplo.test/tienda", "https://");
    let play = cambiar(TIENDAS, "pe.ejemplo.tienda", "com.android.vending");
    let adb = cambiar(TIENDAS, "pe.ejemplo.tienda", "com.android.shell");
    // Clave «testkey» de AOSP.
    let publica = cambiar(
        TIENDAS,
        &"d1".repeat(32),
        "a40da80a59d170caa950cf15c18c454d47a39b26989d8b640ecd745ba71bf5dc",
    );
    for tiendas in [sin_prueba, &sin_fuente, &sin_dominio, &play, &adb, &publica] {
        assert!(importar(1, fuentes(IOC, WATCHWARE, FUENTE, tiendas)).is_err());
    }
}

fn familia(tipo: Tipo, paquete: &str, certificado: &str) -> Familia {
    Familia {
        tipo,
        paquetes: BTreeSet::from([Paquete::nuevo(paquete).unwrap()]),
        certificados: BTreeSet::from([HuellaSha1::desde_hex(certificado).unwrap()]),
    }
}

/// El teléfono no confía en que el compilador excluyó los certificados que no identifican a nadie.
#[test]
fn el_telefono_repite_las_exclusiones() {
    let nuevo = |familias| Indicadores::nuevo(1, "Fuente".to_owned(), familias, vec![]).map(drop);
    let (a, b) = ("a".repeat(40), "b".repeat(40));
    let espia = familia(Tipo::Espionaje, "pe.a", &a);
    assert_eq!(nuevo(vec![espia.clone()]), Ok(()));
    // Clave «testkey» de AOSP.
    let prueba = "61ed377e85d386a8dfee6b864bd85b0bfaa5af81";
    for tipo in [Tipo::Espionaje, Tipo::Supervision] {
        assert_eq!(
            nuevo(vec![espia.clone(), familia(tipo, "pe.b", prueba)]),
            Err(ErrorIndicador::CertificadoPublico)
        );
    }
    for tipo in [Tipo::Espionaje, Tipo::Supervision] {
        assert_eq!(
            nuevo(vec![espia.clone(), familia(tipo, "pe.b", &a)]),
            Err(ErrorIndicador::CertificadoCompartido)
        );
    }
    // El doble uso es una parte de una familia de espionaje. Así ninguna entrada puede anular a otra familia.
    assert_eq!(
        nuevo(vec![espia.clone(), familia(Tipo::DobleUso, "pe.a", &a)]),
        Ok(())
    );
    for ajena in [
        familia(Tipo::DobleUso, "pe.b", &a),
        familia(Tipo::DobleUso, "pe.a", &b),
        Familia {
            certificados: BTreeSet::new(),
            ..familia(Tipo::DobleUso, "pe.a", &a)
        },
    ] {
        assert_eq!(
            nuevo(vec![espia.clone(), ajena]),
            Err(ErrorIndicador::RevisadaSuelta)
        );
    }
    assert_eq!(
        nuevo(vec![espia.clone(), familia(Tipo::Supervision, "pe.a", &b)]),
        Err(ErrorIndicador::PaqueteEnVariosTipos)
    );
    assert_eq!(
        nuevo(vec![espia.clone(), espia]),
        Err(ErrorIndicador::CertificadoCompartido)
    );
    assert_eq!(nuevo(vec![]), Err(ErrorIndicador::SinFamilias));
    assert_eq!(
        nuevo(vec![familia(Tipo::Supervision, "pe.a", &a)]),
        Err(ErrorIndicador::SinFamilias)
    );
}

#[test]
fn una_tienda_sin_forma_de_verificarse_se_rechaza() {
    let a = "a".repeat(40);
    let tienda = |paquete: &str, sistema| Tienda {
        paquete: Paquete::nuevo(paquete).unwrap(),
        certificados: BTreeSet::new(),
        admite_app_del_sistema: sistema,
    };
    let nuevo = |tiendas| {
        let familias = vec![familia(Tipo::Espionaje, "pe.a", &a)];
        Indicadores::nuevo(1, "Fuente".to_owned(), familias, tiendas).map(drop)
    };
    assert_eq!(nuevo(vec![tienda("pe.t", true)]), Ok(()));
    let mal = Err(ErrorIndicador::Tienda);
    assert_eq!(nuevo(vec![tienda("pe.t", false)]), mal);
    assert_eq!(nuevo(vec![tienda("pe.t", true), tienda("pe.t", true)]), mal);
    for paquete in [
        "com.android.vending",
        "com.google.android.packageinstaller",
        "com.android.packageinstaller",
    ] {
        assert_eq!(nuevo(vec![tienda(paquete, true)]), mal, "{paquete}");
    }
}

#[test]
fn el_paquete_se_valida_aunque_venga_compilado() {
    let bytes = escribir_indicadores(&sinteticos()).unwrap();
    let texto = String::from_utf8(bytes.clone()).unwrap();
    let leer = |t: String| leer_indicadores(t.as_bytes()).unwrap_err();
    let c1 = "c1".repeat(20);
    assert_eq!(
        leer(cambiar(&texto, "\"formato\":2", "\"formato\":3")),
        ErrorIndicadores::FormatoDesconocido(3)
    );
    assert_eq!(
        leer(cambiar(&texto, "{", "{ ")),
        ErrorIndicadores::NoCanonico
    );
    assert_eq!(
        leer(cambiar(
            &texto,
            &format!("\"{c1}\""),
            &format!("\"{c1}\",\"{c1}\"")
        )),
        ErrorIndicadores::NoCanonico
    );
    assert_eq!(
        leer(cambiar(&texto, "\"tiendas\"", "\"x\":1,\"tiendas\"")),
        ErrorIndicadores::Estructura
    );
    assert_eq!(
        leer(cambiar(&texto, "\"espionaje\"", "\"otro\"")),
        ErrorIndicadores::Indicador(ErrorIndicador::Campo("tipo"))
    );
    assert_eq!(
        leer_indicadores(&vec![b' '; limites::PAQUETE_BYTES + 1]),
        Err(ErrorIndicadores::DemasiadoGrande)
    );
    for corte in 0..bytes.len() {
        assert!(leer_indicadores(&bytes[..corte]).is_err(), "{corte}");
    }
}

/// Cada reclasificación rebaja un aviso, así que exige motivo, fuente, fecha y paquetes concretos.
#[test]
fn una_reclasificacion_incompleta_se_rechaza() {
    const LOCALIZADOR: &str = "C5C5C5C5C5C5C5C5C5C5C5C5C5C5C5C5C5C5C5C5";
    let leer = |reclasificacion: &str| {
        let fuentes = Fuentes {
            reclasificacion: reclasificacion.as_bytes(),
            ..fuentes(IOC, WATCHWARE, FUENTE, TIENDAS)
        };
        importar(1, fuentes).map(drop)
    };
    assert_eq!(leer(RECLASIFICACION), Ok(()));
    let bloque = RECLASIFICACION
        .split_once("reclasificaciones:\n")
        .unwrap()
        .1;
    let repetida = format!("{RECLASIFICACION}{bloque}");
    assert!(
        leer(&repetida)
            .unwrap_err()
            .motivo
            .contains("familia repetida")
    );
    for (antes, despues, esperado) in [
        ("familia: Localizador", "familia: Otra", "no figura"),
        ("familia: Localizador", "familia: Doble", "de esa familia"),
        ("doble_uso", "supervision", "categoría"),
        ("[pe.ejemplo.localizador]", "[]", "de esa familia"),
        (
            "[pe.ejemplo.localizador]",
            "[pe.ejemplo.espia]",
            "de esa familia",
        ),
        (
            "App visible con un uso legítimo publicado.",
            "Sí.",
            "motivo",
        ),
        (
            "App visible con un uso legítimo publicado.",
            "....................",
            "motivo",
        ),
        (
            "https://ejemplo.test/localizador",
            "https://192.0.2.1/a",
            "fuente",
        ),
        ("commit: \"00", "commit: \"11", "commit"),
        (LOCALIZADOR, "", "certificados"),
        (
            LOCALIZADOR,
            "C1C1C1C1C1C1C1C1C1C1C1C1C1C1C1C1C1C1C1C1",
            "certificados",
        ),
        ("[https://ejemplo.test/localizador]", "[]", "fuente"),
        ("https://ejemplo.test/localizador", "de memoria", "fuente"),
        ("2026-12-26", "2026-02-30", "fecha"),
        ("    fecha:", "    nota: x\n    fecha:", "nota"),
    ] {
        let error = leer(&cambiar(RECLASIFICACION, antes, despues)).unwrap_err();
        assert_eq!(error.archivo, "reclasificacion.yaml", "{despues}");
        assert!(error.motivo.contains(esperado), "{despues}: {error}");
    }
    // Una que está en las dos listas ya cuenta como supervisión.
    let doble = cambiar(RECLASIFICACION, "familia: Localizador", "familia: Doble");
    let doble = cambiar(&doble, "[pe.ejemplo.localizador]", "[pe.ejemplo.doble]");
    let doble = cambiar(
        &doble,
        LOCALIZADOR,
        "CFCFCFCFCFCFCFCFCFCFCFCFCFCFCFCFCFCFCFCF",
    );
    assert!(leer(&doble).unwrap_err().motivo.contains("supervisión"));
}

/// Solo el paquete exacto con su certificado deja de contar como supervisión, y solo si es de esa familia.
#[test]
fn la_app_de_quien_supervisa_es_parte_de_su_familia() {
    let leer = |watchware: &str, cambio: (&str, &str)| {
        let revisada = RECLASIFICACION
            .replace("familia: Localizador", "familia: Parental")
            .replace("doble_uso", "de_quien_supervisa")
            .replace("pe.ejemplo.localizador", "pe.ejemplo.padres")
            .replace("C5", "C4")
            .replace(cambio.0, cambio.1);
        let fuentes = Fuentes {
            reclasificacion: revisada.as_bytes(),
            ..fuentes(IOC, watchware, FUENTE, TIENDAS)
        };
        importar(1, fuentes)
    };
    let watchware = cambiar(
        WATCHWARE,
        "[pe.ejemplo.parental]",
        "[pe.ejemplo.parental, pe.ejemplo.padres]",
    );
    let familias = leer(&watchware, ("", "")).unwrap().familias().to_vec();
    let de = |tipo, paquete: &str| {
        (familias.iter())
            .filter(|f| f.tipo == tipo && f.paquetes.iter().any(|p| p.texto() == paquete))
            .count()
    };
    assert_eq!(de(Tipo::DeQuienSupervisa, "pe.ejemplo.padres"), 1);
    assert_eq!(de(Tipo::DeQuienSupervisa, "pe.ejemplo.parental"), 0);
    assert_eq!(de(Tipo::Supervision, "pe.ejemplo.padres"), 1);

    for (lista, cambio) in [
        (WATCHWARE, ("", "")),
        (watchware.as_str(), ("C4C4", "C5C5")),
        (watchware.as_str(), ("familia: Parental", "familia: Espia")),
    ] {
        let error = leer(lista, cambio).unwrap_err();
        assert_eq!(error.archivo, "reclasificacion.yaml", "{cambio:?}");
    }
}

/// La semilla de fuzzing con reclasificación debe llegar hasta el final, o no serviría.
#[test]
fn la_semilla_de_reclasificacion_se_importa() {
    let guion = include_str!("../../../fuzz/preparar-semillas.sh");
    let ioc = guion
        .lines()
        .find_map(|l| l.trim().strip_prefix("printf %s \"- {name: Localizador"))
        .unwrap();
    let ioc = format!("- {{name: Localizador{}", ioc.trim_end_matches('"'));
    let supervision = "[{name: Parental, type: watchware, packages: [pe.ejemplo.parental]}]";
    let fuente = "{repositorio: 'https://a.test', commit: '0000000000000000000000000000000000000000', \
        importado: 2026-12-26, licencia: CC-BY-4.0, atribucion: Prueba, en_las_dos_listas: [], \
        paquetes_en_varias_familias: [], certificados_en_varias_familias: [], \
        sitios_en_las_dos_listas: [], nombres_en_las_dos_listas: []}";
    let indicadores = importar(1, fuentes(&ioc, supervision, fuente, TIENDAS)).unwrap();
    assert!(
        indicadores
            .familias()
            .iter()
            .any(|f| f.tipo == Tipo::DobleUso)
    );
}
