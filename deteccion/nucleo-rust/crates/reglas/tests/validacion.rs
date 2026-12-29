//! Qué reglas y paquetes se rechazan. Ejecutar con `--all-features`.
#![cfg(feature = "compilador")]
#![allow(
    missing_docs,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use aplicacion::EvaluadorReglas;
use dominio::{
    Ambito, Clasificacion, DeteccionSinActivar, Gravedad, Guia, IdRegla, IdSenal, Lectura,
    ReferenciaRegla, Senales, Veredicto,
};
use reglas::compilador::{ARCHIVO_BYTES, Causa, Fuentes, compilar};
use reglas::{
    Canal, Condicion, ConjuntoReglas, ErrorPaquete, ErrorRegla, Estado, REGLA_DE_IDENTIDAD, Rebaja,
    Regla, Variante, escribir_paquete, leer_paquete, limites,
};

const PRU_01: &str = include_str!("datos/PRU-01.yaml");
const PRU_02: &str = include_str!("datos/PRU-02.yaml");
const PRU_03: &str = include_str!("datos/PRU-03.yaml");

fn fuentes() -> Fuentes {
    let archivos = [
        ("PRU-03.yaml", PRU_03.as_bytes()),
        ("PRU-01.yaml", PRU_01.as_bytes()),
        ("PRU-02.yaml", PRU_02.as_bytes()),
    ];
    Fuentes::nuevas(5, archivos).unwrap()
}

fn conjunto() -> ConjuntoReglas {
    fuentes().para(Canal::Laboratorio).unwrap()
}

/// Cambia un fragmento de PRU-02, que debe existir, y compila solo esa regla.
fn alterada(antes: &str, despues: &str) -> Causa {
    assert!(PRU_02.contains(antes), "{antes}");
    let texto = PRU_02.replacen(antes, despues, 1);
    compilar(1, Canal::Laboratorio, [("PRU-02.yaml", texto.as_bytes())])
        .unwrap_err()
        .causa
}

fn presentes(nombres: &[&str]) -> Senales {
    let mut senales = Senales::default();
    for id in IdSenal::todas() {
        senales.fijar(id, Lectura::Ausente);
    }
    for nombre in nombres {
        senales.fijar(
            IdSenal::desde_nombre(nombre).unwrap(),
            Lectura::Presente(()),
        );
    }
    senales
}

#[test]
fn la_regla_especifica_sustituye_a_la_general() {
    let r = conjunto().evaluar(
        Ambito::App,
        &presentes(&[
            "accesibilidad.activo",
            "app.sin_icono_visible",
            "sms.concedido",
        ]),
    );
    assert_eq!(r.hallazgos.len(), 1);
    assert_eq!(r.hallazgos[0].regla.id.texto(), "PRU-01");
    assert_eq!(r.hallazgos[0].sustituye[0].texto(), "PRU-02");
    let causas: Vec<_> = r.hallazgos[0].causas.iter().map(|s| s.nombre()).collect();
    assert_eq!(
        causas,
        [
            "accesibilidad.activo",
            "sms.concedido",
            "app.sin_icono_visible"
        ]
    );
}

#[test]
fn una_regla_excluida_no_sustituye_a_la_general() {
    let r = conjunto().evaluar(
        Ambito::App,
        &presentes(&[
            "accesibilidad.activo",
            "app.sin_icono_visible",
            "sms.concedido",
            "app.gestionada_por_mdm",
        ]),
    );
    assert_eq!(r.hallazgos[0].regla.id.texto(), "PRU-02");
    assert_eq!(r.excluidas[0].regla.id.texto(), "PRU-01");
}

#[test]
fn una_exclusion_sin_comprobar_impide_ocultar_otra_regla() {
    let mut senales = presentes(&[
        "accesibilidad.activo",
        "app.sin_icono_visible",
        "sms.concedido",
    ]);
    let mdm = IdSenal::desde_nombre("app.gestionada_por_mdm").unwrap();
    senales.fijar(mdm, Lectura::NoComprobable(dominio::Motivo::ErrorLectura));
    // Salvo que la otra sea una simple «por revisar»: repetirla no añade nada, y queda como evidencia.
    for (clasificacion, vistas) in [
        (Clasificacion::Revisar, vec!["PRU-01"]),
        (
            Clasificacion::ConfiguracionDeRiesgo,
            vec!["PRU-01", "PRU-02"],
        ),
    ] {
        let mut reglas = conjunto().reglas().to_vec();
        reglas[1].clasificacion = clasificacion;
        let conjunto = ConjuntoReglas::nuevo(1, Canal::Laboratorio, reglas).unwrap();
        let r = conjunto.evaluar(Ambito::App, &senales);
        let ids: Vec<_> = r.hallazgos.iter().map(|h| h.regla.id.texto()).collect();
        assert_eq!(ids, vistas);
        assert_eq!(r.hallazgos[0].sin_comprobar[0].senal, mdm);
    }
}

#[test]
fn sin_datos_el_resultado_es_incompleto_y_conserva_la_gravedad() {
    let r = conjunto().evaluar(Ambito::App, &Senales::default());
    assert_eq!(r.veredicto(), Veredicto::Incompleto);
    assert_eq!(r.gravedad_sin_comprobar(), Some(dominio::Gravedad::Alta));
}

#[test]
fn compilar_es_reproducible() {
    let a = escribir_paquete(&conjunto()).unwrap();
    let b = compilar(
        5,
        Canal::Laboratorio,
        [
            ("PRU-02.yaml", PRU_02.as_bytes()),
            ("PRU-01.yaml", PRU_01.as_bytes()),
            ("PRU-03.yaml", PRU_03.as_bytes()),
        ],
    )
    .unwrap();
    assert_eq!(a, escribir_paquete(&b).unwrap());
    assert_eq!(leer_paquete(&a, Canal::Laboratorio).unwrap(), b);
}

#[test]
fn rechaza_yaml_mal_escrito() {
    assert!(matches!(
        alterada("version: 1", "version: 1\nversion: 2"),
        Causa::Yaml(_)
    ));
    assert!(matches!(
        alterada("version: 1", "version: 1\notro: 2"),
        Causa::Yaml(_)
    ));
    assert!(matches!(
        alterada("version: 1", "version: -1"),
        Causa::Yaml(_)
    ));
    assert!(matches!(alterada("gravedad: media\n", ""), Causa::Yaml(_)));
    assert_eq!(alterada("PRU-02", "PRU-09"), Causa::NombreDistinto);
    let grande = format!("{PRU_02}#{}", "x".repeat(ARCHIVO_BYTES));
    let error = compilar(1, Canal::Laboratorio, [("PRU-02.yaml", grande.as_bytes())]).unwrap_err();
    assert_eq!(error.causa, Causa::DemasiadoGrande);
    // Expansión de alias: el analizador o los límites de la regla deben detenerla.
    let bomba = "a: &a [x,x,x,x,x,x,x,x,x]\nb: &b [*a,*a,*a,*a,*a,*a,*a,*a,*a]\nc: &c [*b,*b,*b,*b,*b,*b,*b,*b,*b]\nd: &d [*c,*c,*c,*c,*c,*c,*c,*c,*c]\ne: [*d,*d,*d,*d,*d,*d,*d,*d,*d]\n";
    assert!(compilar(1, Canal::Laboratorio, [("a.yaml", bomba.as_bytes())]).is_err());
}

#[test]
fn rechaza_reglas_no_validas() {
    let campo = |c| Causa::Regla(ErrorRegla::Campo(c));
    let casos = [
        (
            "Servicio de accesibilidad activo",
            "\"Oculto\\u00AD\"",
            campo("titulo"),
        ),
        ("version: 1", "version: 0", campo("version")),
        ("gravedad: media", "gravedad: enorme", campo("gravedad")),
        (
            "Servicio de accesibilidad activo",
            "\"Invertido\\u202E\"",
            campo("titulo"),
        ),
        (
            "confianza: baja",
            "confianza: baja\ntecnicas: [X1]",
            campo("tecnicas"),
        ),
        (
            "  senal: accesibilidad.activo\n",
            "  senal: accesibilidad.usado\n",
            Causa::Regla(ErrorRegla::SenalDesconocida),
        ),
        (
            "  senal: accesibilidad.activo\n",
            "  todas: []\n",
            Causa::Regla(ErrorRegla::Condicion),
        ),
        (
            "  senal: accesibilidad.activo\n",
            "  senal: accesibilidad.activo\n  todas: []\n",
            Causa::Regla(ErrorRegla::Condicion),
        ),
        (
            "guia: revisar_en_ajustes",
            "guia: pedir_ayuda_antes_de_desinstalar",
            Causa::Regla(ErrorRegla::GuiaIncompatible),
        ),
        (
            "pruebas:",
            "salvo: [accesibilidad.activo]\npruebas:",
            Causa::Regla(ErrorRegla::ExclusionContradictoria),
        ),
        (
            "pruebas:",
            "salvo: [dispositivo.depuracion_usb]\npruebas:",
            Causa::Regla(ErrorRegla::AmbitoMezclado),
        ),
        (
            "pruebas:",
            "sustituye: [PRU-77]\npruebas:",
            Causa::Regla(ErrorRegla::SustituyeDesconocida),
        ),
        (
            "caso: incompleto",
            "caso: detecta",
            Causa::FaltaCaso("incompleto"),
        ),
        (
            "estado: ausente",
            "estado: presente",
            Causa::PruebaFallida("servicio declarado pero apagado".to_owned()),
        ),
    ];
    for (antes, despues, esperado) in casos {
        assert_eq!(alterada(antes, despues), esperado, "{despues}");
    }
    let profunda = format!(
        "  {}senal: sms.activo{}\n",
        "todas: [{ ".repeat(limites::PROFUNDIDAD),
        " }]".repeat(limites::PROFUNDIDAD)
    );
    assert_eq!(
        alterada("  senal: accesibilidad.activo\n", &profunda),
        Causa::Regla(ErrorRegla::Condicion)
    );
}

#[test]
fn una_sustitucion_ciclica_se_rechaza() {
    let general = PRU_02
        .replace("pruebas:", "sustituye: [PRU-01]\npruebas:")
        .replace("gravedad: media", "gravedad: alta")
        .replace("guia: revisar_en_ajustes", "guia: prudente");
    let error = compilar(
        1,
        Canal::Laboratorio,
        [
            ("PRU-01.yaml", PRU_01.as_bytes()),
            ("PRU-02.yaml", general.as_bytes()),
        ],
    )
    .unwrap_err();
    assert_eq!(error.causa, Causa::Regla(ErrorRegla::SustitucionCiclica));
}

fn senal(nombre: &str) -> Condicion {
    Condicion::Senal(IdSenal::desde_nombre(nombre).unwrap())
}

/// Regla de PRU-02 con otra identidad, clasificación, guía y gravedad.
fn regla(id: &str, clasificacion: Clasificacion, guia: Guia, gravedad: Gravedad) -> Regla {
    let mut regla = conjunto().reglas()[1].clone();
    regla.id = IdRegla::nuevo(id).unwrap();
    regla.tecnicas = vec!["T1417".to_owned()];
    (regla.clasificacion, regla.guia, regla.gravedad) = (clasificacion, guia, gravedad);
    regla
}

fn espia(id: &str) -> Regla {
    let guia = Guia::PedirAyudaAntesDeDesinstalar;
    let mut regla = regla(id, Clasificacion::SoftwareEspia, guia, Gravedad::Critica);
    regla.condicion = Condicion::Todas(vec![senal("accesibilidad.activo"), senal("sms.activo")]);
    regla
}

/// P11 (ESP-05): un acceso no basta, ni con su origen, sus rasgos o sus cambios.
#[test]
fn software_espia_exige_dos_accesos_distintos() {
    let y = |nombres: &[&str]| Condicion::Todas(nombres.iter().map(|n| senal(n)).collect());
    let validar = |condicion| {
        let mut regla = espia("PRU-10");
        regla.condicion = condicion;
        ConjuntoReglas::nuevo(1, Canal::Laboratorio, vec![regla]).map(drop)
    };
    let debiles = [
        senal("accesibilidad.activo"),
        senal("app.instalador_fuera_de_play"),
        y(&["accesibilidad.activo", "accesibilidad.concedido"]),
        y(&["accesibilidad.activo", "app.instalador_fuera_de_play"]),
        y(&["sms.concedido", "app.cambio_permisos_concedidos"]),
        y(&[
            "app.cambio_permisos_declarados",
            "app.cambio_permisos_concedidos",
        ]),
        y(&[
            "sms.concedido",
            "app.sin_icono_visible",
            "app.instalador_fuera_de_play",
        ]),
        y(&["app.arranque_automatico", "app.exenta_de_bateria"]),
        y(&[
            "dispositivo.depuracion_usb",
            "dispositivo.opciones_desarrollador",
        ]),
        Condicion::Alguna(vec![
            y(&["sms.activo", "accesibilidad.activo"]),
            y(&["sms.activo", "app.sin_icono_visible"]),
        ]),
        Condicion::AlMenos {
            cantidad: 2,
            de: vec![
                senal("sms.activo"),
                senal("accesibilidad.activo"),
                senal("app.sin_icono_visible"),
            ],
        },
    ];
    for debil in debiles {
        let descripcion = format!("{debil:?}");
        assert_eq!(
            validar(debil),
            Err(ErrorRegla::EspionajeSinRespaldo),
            "{descripcion}"
        );
    }
    assert_eq!(validar(y(&["accesibilidad.activo", "sms.activo"])), Ok(()));
}

#[test]
fn un_paquete_manipulado_tampoco_rebaja_el_minimo_de_espionaje() {
    let bueno = ConjuntoReglas::nuevo(1, Canal::Laboratorio, vec![espia("PRU-10")]).unwrap();
    let texto = String::from_utf8(escribir_paquete(&bueno).unwrap()).unwrap();
    let malo = texto.replacen("sms.activo", "app.cambio_permisos_concedidos", 1);
    assert_ne!(malo, texto);
    assert_eq!(
        leer_paquete(malo.as_bytes(), Canal::Laboratorio),
        Err(ErrorPaquete::Regla(ErrorRegla::EspionajeSinRespaldo))
    );
}

#[test]
fn una_regla_no_oculta_otra_mas_grave_mas_prudente_o_de_espionaje() {
    let probar = |mut nueva: Regla, vieja: Regla| {
        nueva.sustituye = vec![vieja.id.clone()];
        ConjuntoReglas::nuevo(1, Canal::Laboratorio, vec![nueva, vieja]).map(drop)
    };
    let ajustes =
        |id, gravedad| regla(id, Clasificacion::Revisar, Guia::RevisarEnAjustes, gravedad);
    let insegura = Err(ErrorRegla::SustitucionInsegura);

    let grave = ajustes("PRU-11", Gravedad::Alta);
    assert_eq!(probar(ajustes("PRU-10", Gravedad::Baja), grave), insegura);
    let prudente = regla(
        "PRU-11",
        Clasificacion::Revisar,
        Guia::Prudente,
        Gravedad::Baja,
    );
    assert_eq!(
        probar(ajustes("PRU-10", Gravedad::Alta), prudente),
        insegura
    );
    let vigilancia = Clasificacion::VigilanciaOControlRemoto;
    let vigilancia = regla("PRU-10", vigilancia, Guia::Prudente, Gravedad::Critica);
    assert_eq!(probar(vigilancia, espia("PRU-11")), insegura);

    let guia = Guia::PedirAyudaAntesDeDesinstalar;
    let supervision = |id, gravedad| {
        let mut regla = regla(id, Clasificacion::AppDeSupervision, guia, gravedad);
        regla.condicion = espia(id).condicion;
        regla
    };
    // Lo previsto para ESP-04: misma gravedad y el mismo respaldo que un espionaje.
    let critica = Gravedad::Critica;
    assert_eq!(
        probar(supervision("PRU-10", critica), espia("PRU-11")),
        Ok(())
    );
    assert_eq!(
        probar(supervision("PRU-10", Gravedad::Alta), espia("PRU-11")),
        insegura
    );
    let mut debil = supervision("PRU-10", critica);
    debil.condicion = senal("sms.concedido");
    assert_eq!(probar(debil, espia("PRU-11")), insegura);

    // Una regla genérica tampoco lo oculta a través de la de supervisión.
    let mut generica = regla("PRU-09", Clasificacion::Revisar, Guia::Prudente, critica);
    generica.sustituye = vec![IdRegla::nuevo("PRU-10").unwrap()];
    let mut intermedia = supervision("PRU-10", critica);
    intermedia.sustituye = vec![IdRegla::nuevo("PRU-11").unwrap()];
    let cadena = vec![generica, intermedia, espia("PRU-11")];
    assert_eq!(
        ConjuntoReglas::nuevo(1, Canal::Laboratorio, cadena).map(drop),
        insegura
    );
}

#[test]
fn una_cadena_de_sustituciones_nombra_todas_las_ocultas() {
    let nueva = |id, sustituye: &[&str]| {
        let mut r = regla(
            id,
            Clasificacion::Revisar,
            Guia::RevisarEnAjustes,
            Gravedad::Media,
        );
        r.sustituye = sustituye
            .iter()
            .map(|s| IdRegla::nuevo(s).unwrap())
            .collect();
        r
    };
    let reglas = vec![
        nueva("PRU-10", &["PRU-11"]),
        nueva("PRU-11", &["PRU-12"]),
        nueva("PRU-12", &[]),
    ];
    let r = ConjuntoReglas::nuevo(1, Canal::Laboratorio, reglas)
        .unwrap()
        .evaluar(Ambito::App, &presentes(&["accesibilidad.activo"]));
    assert_eq!(r.hallazgos.len(), 1);
    let ocultas: Vec<_> = r.hallazgos[0]
        .sustituye
        .iter()
        .map(IdRegla::texto)
        .collect();
    assert_eq!(ocultas, ["PRU-11", "PRU-12"]);
}

#[test]
fn un_espionaje_sin_comprobar_no_deja_una_guia_menos_prudente() {
    let banco = Guia::CortarConexionYLlamarAlBanco;
    let mut troyano = regla(
        "PRU-11",
        Clasificacion::TroyanoBancario,
        banco,
        Gravedad::Alta,
    );
    troyano.condicion = senal("superposicion.declarado");
    let conjunto =
        ConjuntoReglas::nuevo(1, Canal::Laboratorio, vec![espia("PRU-10"), troyano]).unwrap();
    let mut senales = presentes(&[
        "accesibilidad.activo",
        "sms.activo",
        "superposicion.declarado",
    ]);
    let guia = |s: &Senales| conjunto.evaluar(Ambito::App, s).guia();
    assert_eq!(guia(&senales), Some(Guia::Prudente));
    let sms = IdSenal::desde_nombre("sms.activo").unwrap();
    senales.fijar(sms, Lectura::NoComprobable(dominio::Motivo::ErrorLectura));
    assert_eq!(guia(&senales), Some(Guia::Prudente));
    senales.fijar(sms, Lectura::Ausente);
    assert_eq!(guia(&senales), Some(banco));
}

#[test]
fn sin_reglas_o_con_exclusiones_no_dice_sin_coincidencias() {
    let vacio = ConjuntoReglas::nuevo(1, Canal::Laboratorio, vec![]).unwrap();
    assert_eq!(
        vacio.evaluar(Ambito::App, &Senales::default()).veredicto(),
        Veredicto::SinReglas
    );
    let mut regla = espia("PRU-10");
    regla.salvo = vec![IdSenal::desde_nombre("app.app_del_sistema").unwrap()];
    let r = ConjuntoReglas::nuevo(1, Canal::Laboratorio, vec![regla])
        .unwrap()
        .evaluar(
            Ambito::App,
            &presentes(&["accesibilidad.activo", "sms.activo", "app.app_del_sistema"]),
        );
    assert_eq!(r.veredicto(), Veredicto::ConExclusiones);
}

#[test]
fn el_paquete_se_valida_aunque_se_haya_compilado() {
    let bytes = escribir_paquete(&conjunto()).unwrap();
    let texto = String::from_utf8(bytes.clone()).unwrap();
    let leer = |t: String| leer_paquete(t.as_bytes(), Canal::Laboratorio).unwrap_err();

    assert_eq!(
        leer(texto.replacen("\"formato\":4", "\"formato\":5", 1)),
        ErrorPaquete::FormatoDesconocido(5)
    );
    assert_eq!(
        leer(texto.replacen("\"version\":5", "\"version\":0", 1)),
        ErrorPaquete::Regla(ErrorRegla::Conjunto)
    );
    assert_eq!(leer(texto.replacen("{", "{ ", 1)), ErrorPaquete::NoCanonico);
    assert_eq!(
        leer(texto.replacen("sms.concedido", "sms.robado", 1)),
        ErrorPaquete::Regla(ErrorRegla::SenalDesconocida)
    );
    assert_eq!(
        leer(texto.replacen("\"sustituye\":[]", "\"sustituye\":[],\"pruebas\":[]", 1)),
        ErrorPaquete::ConPruebas
    );
    assert_eq!(
        leer_paquete(&vec![b' '; limites::PAQUETE_BYTES + 1], Canal::Laboratorio),
        Err(ErrorPaquete::DemasiadoGrande)
    );
    for corte in 0..bytes.len() {
        assert!(
            leer_paquete(&bytes[..corte], Canal::Laboratorio).is_err(),
            "{corte}"
        );
    }
}

#[test]
fn limita_la_cantidad_de_reglas() {
    let una = conjunto().reglas()[1].clone();
    let reglas = vec![una; limites::REGLAS + 1];
    assert_eq!(
        ConjuntoReglas::nuevo(1, Canal::Laboratorio, reglas),
        Err(ErrorRegla::Conjunto)
    );
}

#[test]
fn el_catalogo_se_genera_de_las_reglas() {
    let texto = fuentes().catalogo();
    assert!(texto.contains("## PRU-01 · Accesibilidad activa junto a SMS"));
    assert!(texto.contains("(`accesibilidad.activo` y `app.sin_icono_visible` y (`sms.concedido` o `notificaciones.activo`))"));
    let vacio = Fuentes::nuevas(1, []).unwrap().catalogo();
    assert!(vacio.contains("Todavía no hay reglas"));
}

/// PRU-02 con estas evasiones, compilada con PRU-01 y PRU-03.
fn con_evasiones(evasiones: &str) -> Result<Fuentes, Causa> {
    let corte = PRU_02.find("evasiones:").unwrap();
    let texto = format!("{}evasiones:\n{evasiones}", &PRU_02[..corte]);
    let archivos = [
        ("PRU-01.yaml", PRU_01.as_bytes()),
        ("PRU-02.yaml", texto.as_bytes()),
        ("PRU-03.yaml", PRU_03.as_bytes()),
    ];
    Fuentes::nuevas(1, archivos).map_err(|e| e.causa)
}

fn evasion(nombre: &str, senales: &str, resultado: &str, resto: &str) -> String {
    format!("  - nombre: {nombre}\n    senales: [{senales}]\n    resultado: {resultado}\n{resto}")
}

const ACC: &str = "{ senal: accesibilidad.activo, estado: presente }";
const EXPLICADA: &str = "    comprobada: razonada\n    nota: Sintética.\n";

#[test]
fn s07_r01_exige_dos_evasiones() {
    let burla = evasion("uno", "", "no_detecta", EXPLICADA);
    let vista = evasion("dos", ACC, "detecta", EXPLICADA);
    let falta = Some(Causa::FaltaCaso("evasiones"));
    assert_eq!(con_evasiones(&burla).err(), falta);
    // Dos que se detectan no enseñan cómo se burla.
    assert_eq!(con_evasiones(&format!("{vista}{vista}")).err(), falta);
    assert!(con_evasiones(&format!("{burla}{vista}")).is_ok());
    let falsa = evasion("tres", ACC, "no_detecta", EXPLICADA);
    let error = con_evasiones(&format!("{burla}{falsa}")).err();
    assert_eq!(
        error,
        Some(Causa::EvasionFallida("tres".to_owned(), "detecta"))
    );
}

#[test]
fn s07_r02_lo_que_no_se_ve_se_explica() {
    let burla = evasion("uno", "", "no_detecta", EXPLICADA);
    for resto in [
        "    comprobada: razonada\n    nota: \"\"\n",
        "    comprobada: segura\n    nota: x\n",
    ] {
        let sin_explicar = evasion("dos", "", "no_detecta", resto);
        let error = con_evasiones(&format!("{burla}{sin_explicar}")).err();
        assert_eq!(error, Some(Causa::PruebaInvalida("dos".to_owned())));
    }
    let sin_origen = evasion("dos", "", "no_detecta", "    nota: x\n");
    assert!(matches!(
        con_evasiones(&sin_origen).err(),
        Some(Causa::Yaml(_))
    ));
    let texto = fuentes().catalogo();
    assert!(texto.contains("| otra que tampoco se ve | **No se detecta** |"));
}

#[test]
fn s07_r03_la_otra_regla_debe_cumplirse() {
    let burla = evasion("uno", "", "no_detecta", EXPLICADA);
    for otra in ["PRU-01", "PRU-99", "x"] {
        let resto = format!("    la_ve: [{otra}]\n{EXPLICADA}");
        let falsa = evasion("dos", "", "no_detecta", &resto);
        let error = con_evasiones(&format!("{burla}{falsa}")).err();
        let esperado = Causa::EvasionFallida("dos".to_owned(), "no_detecta");
        assert_eq!(error, Some(esperado), "{otra}");
    }
}

const IDENTIDAD: &str = "identidad.espionaje_confirmado";

/// ESP-01 tal como debe ser.
fn esp_01() -> Regla {
    let mut regla = espia(REGLA_DE_IDENTIDAD);
    regla.condicion = senal(IDENTIDAD);
    regla
}

fn validar(regla: Regla) -> Result<(), ErrorRegla> {
    ConjuntoReglas::nuevo(1, Canal::Laboratorio, vec![regla]).map(drop)
}

/// La excepción al mínimo de dos accesos es solo de ESP-01, y solo con su evidencia.
#[test]
fn la_identidad_confirmada_es_exclusiva_de_esp_01() {
    let reservada = Err(ErrorRegla::IdentidadReservada);
    assert_eq!(validar(esp_01()), Ok(()));

    // Otra regla no puede usarla, ni sola, ni combinada, ni para descartarse, ni con otra clasificación.
    let mut otra = esp_01();
    otra.id = IdRegla::nuevo("ESP-09").unwrap();
    assert_eq!(validar(otra.clone()), reservada);
    otra.condicion = Condicion::Alguna(vec![senal(IDENTIDAD), espia("PRU-10").condicion]);
    assert_eq!(validar(otra), reservada);
    let mut generica = conjunto().reglas()[1].clone();
    generica.salvo = vec![IdSenal::desde_nombre(IDENTIDAD).unwrap()];
    assert_eq!(validar(generica.clone()), reservada);
    generica.salvo.clear();
    generica.condicion = senal(IDENTIDAD);
    assert_eq!(validar(generica), reservada);

    // ESP-01 no puede pedir menos, admitir exclusiones ni clasificarse de otro modo.
    for condicion in [
        senal("identidad.solo_paquete"),
        senal("accesibilidad.activo"),
        espia("PRU-10").condicion,
        Condicion::Alguna(vec![senal(IDENTIDAD), senal("sms.activo")]),
    ] {
        let mut regla = esp_01();
        regla.condicion = condicion;
        assert_eq!(validar(regla), reservada);
    }
    let mut excluida = esp_01();
    excluida.salvo = vec![IdSenal::desde_nombre("app.app_del_sistema").unwrap()];
    assert_eq!(validar(excluida), reservada);
    let mut supervision = esp_01();
    supervision.clasificacion = Clasificacion::AppDeSupervision;
    assert_eq!(validar(supervision), reservada);
}

#[test]
fn un_paquete_manipulado_no_extiende_la_excepcion() {
    let bueno = ConjuntoReglas::nuevo(1, Canal::Laboratorio, vec![esp_01()]).unwrap();
    let texto = String::from_utf8(escribir_paquete(&bueno).unwrap()).unwrap();
    for (antes, despues) in [
        ("\"ESP-01\"", "\"ESP-02\""),
        (IDENTIDAD, "identidad.solo_paquete"),
        (IDENTIDAD, "sms.concedido"),
        ("\"salvo\":[]", "\"salvo\":[\"app.app_del_sistema\"]"),
    ] {
        let malo = texto.replacen(antes, despues, 1);
        assert_ne!(malo, texto);
        assert_eq!(
            leer_paquete(malo.as_bytes(), Canal::Laboratorio),
            Err(ErrorPaquete::Regla(ErrorRegla::IdentidadReservada)),
            "{despues}"
        );
    }
}

/// Una coincidencia parcial solo permite pedir una revisión, y la supervisión no se mezcla con otras señales.
#[test]
fn las_demas_identidades_solo_sirven_para_lo_que_demuestran() {
    let reservada = Err(ErrorRegla::IdentidadReservada);
    let con_accesos =
        |nombre: &str| Condicion::Todas(vec![senal(nombre), espia("PRU-10").condicion]);
    let mut parcial = espia("PRU-10");
    parcial.condicion = con_accesos("identidad.solo_certificado");
    assert_eq!(validar(parcial), reservada);
    let mut mezclada = espia("PRU-10");
    mezclada.clasificacion = Clasificacion::AppDeSupervision;
    mezclada.condicion = con_accesos("identidad.supervision_confirmada");
    assert_eq!(validar(mezclada.clone()), reservada);
    mezclada.condicion = senal("identidad.supervision_confirmada");
    assert_eq!(validar(mezclada), Ok(()));
}

#[test]
fn nadie_oculta_una_identidad_confirmada() {
    let guia = Guia::PedirAyudaAntesDeDesinstalar;
    let clase = Clasificacion::AppDeSupervision;
    let mut supervision = regla("PRU-10", clase, guia, Gravedad::Critica);
    supervision.condicion = espia("PRU-10").condicion;
    supervision.sustituye = vec![IdRegla::nuevo(REGLA_DE_IDENTIDAD).unwrap()];
    let reglas = vec![supervision, esp_01()];
    assert_eq!(
        ConjuntoReglas::nuevo(1, Canal::Laboratorio, reglas).map(drop),
        Err(ErrorRegla::SustitucionInsegura)
    );
}

/// Vigilancia con rebaja, que además sustituye a otra regla.
fn rebajable() -> Regla {
    let vigilancia = Clasificacion::VigilanciaOControlRemoto;
    let mut regla = regla("PRU-10", vigilancia, Guia::Prudente, Gravedad::Alta);
    regla.condicion = Condicion::Todas(vec![
        senal("accesibilidad.activo"),
        senal("app.instalador_fuera_de_play"),
    ]);
    regla.tienda_verificada = Some(Rebaja {
        titulo: "Rebajada".to_owned(),
        explicacion: "Viene de una tienda verificada.".to_owned(),
        gravedad: Gravedad::Media,
    });
    regla
}

#[test]
fn una_tienda_verificada_rebaja_pero_no_descarta() {
    let mut especifica = rebajable();
    especifica.sustituye = vec![IdRegla::nuevo("PRU-02").unwrap()];
    let mut general = conjunto().reglas()[1].clone();
    general.clasificacion = Clasificacion::ConfiguracionDeRiesgo;
    let conjunto = ConjuntoReglas::nuevo(1, Canal::Laboratorio, vec![especifica, general]).unwrap();
    let mut senales = presentes(&["accesibilidad.activo", "app.instalador_fuera_de_play"]);
    let tienda = IdSenal::desde_nombre("app.tienda_verificada").unwrap();

    let normal = conjunto.evaluar(Ambito::App, &senales);
    assert_eq!(normal.hallazgos.len(), 1);
    assert_eq!(normal.gravedad(), Some(Gravedad::Alta));
    assert!(!normal.hallazgos[0].rebajado);

    // Rebajada: sigue visible, con guía prudente, y ya no oculta a la general.
    senales.fijar(tienda, Lectura::Presente(()));
    let rebajada = conjunto.evaluar(Ambito::App, &senales);
    assert_eq!(rebajada.hallazgos.len(), 2);
    let h = rebajada.hallazgos.iter().find(|h| h.rebajado).unwrap();
    assert_eq!(h.clasificacion, Clasificacion::Revisar);
    assert_eq!((h.guia, h.gravedad), (Guia::Prudente, Gravedad::Media));
    assert_eq!(h.titulo, "Rebajada");
    assert!(h.causas.contains(&tienda));

    // Sin poder verificar la tienda no hay rebaja, y se indica qué faltó.
    senales.fijar(
        tienda,
        Lectura::NoComprobable(dominio::Motivo::ErrorLectura),
    );
    let duda = conjunto.evaluar(Ambito::App, &senales);
    assert_eq!(duda.gravedad(), Some(Gravedad::Alta));
    assert_eq!(duda.hallazgos[0].sin_comprobar[0].senal, tienda);
}

#[test]
fn la_rebaja_solo_vale_donde_tiene_sentido() {
    let casos: [fn(&mut Regla); 4] = [
        |r| r.condicion = senal("accesibilidad.activo"),
        |r| r.gravedad = Gravedad::Baja,
        |r| {
            r.clasificacion = Clasificacion::Revisar;
        },
        |r| {
            if let Some(rebaja) = &mut r.tienda_verificada {
                rebaja.titulo = " ".to_owned();
            }
        },
    ];
    assert_eq!(validar(rebajable()), Ok(()));
    for cambiar in casos {
        let mut regla = rebajable();
        cambiar(&mut regla);
        assert_eq!(validar(regla), Err(ErrorRegla::Rebaja));
    }
}

#[test]
fn lo_experimental_no_se_publica() {
    let archivos = [
        ("PRU-01.yaml", PRU_01.as_bytes()),
        ("PRU-02.yaml", PRU_02.as_bytes()),
        ("PRU-03.yaml", PRU_03.as_bytes()),
    ];
    let publicado = compilar(1, Canal::Publicacion, archivos).unwrap();
    let ids: Vec<_> = publicado.reglas().iter().map(|r| r.id.texto()).collect();
    assert_eq!(ids, ["PRU-02", "PRU-03"]);

    let experimental = conjunto().reglas()[0].clone();
    assert_eq!(experimental.estado, Estado::Experimental);
    assert_eq!(
        ConjuntoReglas::nuevo(1, Canal::Publicacion, vec![experimental]).map(drop),
        Err(ErrorRegla::ExperimentalEnPublicacion)
    );

    // Una app publicada no carga un paquete de laboratorio, ni aunque le cambien la etiqueta.
    let laboratorio = escribir_paquete(&conjunto()).unwrap();
    assert_eq!(
        leer_paquete(&laboratorio, Canal::Publicacion),
        Err(ErrorPaquete::CanalDistinto)
    );
    let disfrazado =
        String::from_utf8(laboratorio)
            .unwrap()
            .replacen("\"laboratorio\"", "\"publicacion\"", 1);
    assert_eq!(
        leer_paquete(disfrazado.as_bytes(), Canal::Publicacion),
        Err(ErrorPaquete::Regla(ErrorRegla::ExperimentalEnPublicacion))
    );
}

#[test]
fn cada_regla_declara_los_tres_escenarios() {
    let (sin, _) = PRU_02.split_once("escenarios:").unwrap();
    let error = compilar(1, Canal::Laboratorio, [("PRU-02.yaml", sin.as_bytes())]).unwrap_err();
    assert_eq!(error.causa, Causa::FaltaCaso("escenarios"));
    assert_eq!(
        alterada("tienda_fabricante: detecta", "tienda_fabricante: rebajada"),
        Causa::EscenarioFallido("tienda_fabricante", "detecta")
    );
    assert!(matches!(
        alterada("  tienda_fabricante: detecta\n", ""),
        Causa::Yaml(_)
    ));
}

/// «Doble uso» rebaja un aviso, así que solo puede decirlo la evidencia que lo demuestra.
#[test]
fn el_doble_uso_exige_su_propia_evidencia() {
    const EVIDENCIA: &str = "identidad.doble_uso_confirmado";
    let reservada = Err(ErrorRegla::IdentidadReservada);
    let mut buena = regla(
        "DOB-01",
        Clasificacion::DobleUso,
        Guia::ConfirmarSiLaReconoces,
        Gravedad::Media,
    );
    buena.condicion = senal(EVIDENCIA);
    assert_eq!(validar(buena.clone()), Ok(()));
    for condicion in [
        senal("accesibilidad.activo"),
        senal("identidad.solo_paquete_no_espia"),
        Condicion::Alguna(vec![senal(EVIDENCIA), senal("sms.activo")]),
    ] {
        let mut mala = buena.clone();
        mala.condicion = condicion;
        assert_eq!(validar(mala), reservada);
    }
    let mut otra_clase = buena.clone();
    otra_clase.clasificacion = Clasificacion::Revisar;
    assert_eq!(validar(otra_clase), reservada);

    // No oculta un posible espionaje ni un posible troyano.
    let mut encubre = buena;
    encubre.gravedad = Gravedad::Critica;
    encubre.sustituye = vec![IdRegla::nuevo("PRU-10").unwrap()];
    assert_eq!(
        ConjuntoReglas::nuevo(1, Canal::Laboratorio, vec![encubre, espia("PRU-10")]),
        Err(ErrorRegla::SustitucionInsegura)
    );
}

#[test]
fn lo_que_no_se_activa_viaja_en_el_paquete_y_se_valida() {
    let declarada = |id: &str, version, titulo: &str| DeteccionSinActivar {
        regla: ReferenciaRegla {
            id: IdRegla::nuevo(id).unwrap(),
            version,
        },
        titulo: titulo.to_owned(),
    };
    let base = |canal| ConjuntoReglas::nuevo(1, canal, vec![esp_01_activa()]).unwrap();
    let buena = declarada("TRO-01", 1, "Posible troyano");
    let publicado = base(Canal::Publicacion)
        .declarar_sin_activar(vec![buena.clone()])
        .unwrap();
    let bytes = escribir_paquete(&publicado).unwrap();
    let leido = leer_paquete(&bytes, Canal::Publicacion).unwrap();
    assert_eq!(leido.sin_activar(), std::slice::from_ref(&buena));

    let mal = Err(ErrorRegla::SinActivar);
    for lista in [
        vec![buena.clone(), declarada("TRO-01", 2, "Otra")],
        vec![declarada("TRO-01", 0, "Posible troyano")],
        vec![declarada("TRO-01", 1, "")],
        vec![declarada(REGLA_DE_IDENTIDAD, 1, "Ya está activa")],
    ] {
        assert_eq!(base(Canal::Publicacion).declarar_sin_activar(lista), mal);
    }
    // En laboratorio también: hay reglas a las que les falta algo para funcionar.
    assert!(
        base(Canal::Laboratorio)
            .declarar_sin_activar(vec![buena])
            .is_ok()
    );
}

fn esp_01_activa() -> Regla {
    let mut regla = esp_01();
    regla.estado = Estado::Activa;
    regla
}

/// Solo una tienda comprobada cambia el consejo. No saberlo no quita el de cortar la conexión.
#[test]
fn una_tienda_sin_comprobar_conserva_el_consejo_de_cortar_la_conexion() {
    let mut troyano = rebajable();
    troyano.clasificacion = Clasificacion::TroyanoBancario;
    troyano.guia = Guia::CortarConexionYLlamarAlBanco;
    let conjunto = ConjuntoReglas::nuevo(1, Canal::Laboratorio, vec![troyano]).unwrap();
    let mut senales = presentes(&["accesibilidad.activo", "app.instalador_fuera_de_play"]);
    let tienda = IdSenal::desde_nombre("app.tienda_verificada").unwrap();
    for (valor, guia) in [
        (Lectura::Ausente, Guia::CortarConexionYLlamarAlBanco),
        (Lectura::Presente(()), Guia::Prudente),
        (
            Lectura::NoComprobable(dominio::Motivo::VersionAndroid),
            Guia::CortarConexionYLlamarAlBanco,
        ),
    ] {
        senales.fijar(tienda, valor);
        let r = conjunto.evaluar(Ambito::App, &senales);
        assert_eq!(r.hallazgos[0].guia, guia, "{valor:?}");
    }
}

/// Una señal fuerte y otra débil, que solo pregunta.
fn con_variante() -> Regla {
    let mut regla = regla(
        "PRU-10",
        Clasificacion::Revisar,
        Guia::Prudente,
        Gravedad::Media,
    );
    regla.condicion = Condicion::Alguna(vec![
        senal("identidad.solo_paquete"),
        senal("identidad.firma_distinta_no_espia"),
    ]);
    regla.variante = Some(Variante {
        senal: IdSenal::desde_nombre("identidad.firma_distinta_no_espia").unwrap(),
        titulo: "Pregunta".to_owned(),
        explicacion: "¿La reconoces?".to_owned(),
        gravedad: Gravedad::Informativa,
        guia: Guia::ConfirmarSiLaReconoces,
    });
    regla
}

#[test]
fn una_variante_solo_se_aplica_si_no_hay_nada_mas() {
    let mut pregunta = regla(
        "PRU-11",
        Clasificacion::Revisar,
        Guia::ConfirmarSiLaReconoces,
        Gravedad::Media,
    );
    pregunta.condicion = senal("identidad.firma_distinta_no_espia");
    pregunta.sustituye = vec![IdRegla::nuevo("PRU-10").unwrap()];
    let sola = ConjuntoReglas::nuevo(1, Canal::Laboratorio, vec![con_variante()]).unwrap();
    // El formato la conserva.
    let bytes = escribir_paquete(&sola).unwrap();
    assert_eq!(leer_paquete(&bytes, Canal::Laboratorio).unwrap(), sola);
    let juntas =
        ConjuntoReglas::nuevo(1, Canal::Laboratorio, vec![con_variante(), pregunta]).unwrap();
    let (fuerte, debil) = (
        "identidad.solo_paquete",
        "identidad.firma_distinta_no_espia",
    );

    let r = sola.evaluar(Ambito::App, &presentes(&[debil]));
    let h = &r.hallazgos[0];
    assert_eq!(
        (h.titulo.as_str(), h.gravedad),
        ("Pregunta", Gravedad::Informativa)
    );
    let r = juntas.evaluar(Ambito::App, &presentes(&[debil]));
    assert_eq!(r.hallazgos.len(), 1);
    assert_eq!(r.hallazgos[0].regla.id.texto(), "PRU-11");

    // Con la señal fuerte, presente o sin comprobar, no se suaviza ni se oculta.
    let mut en_duda = presentes(&[debil]);
    en_duda.fijar(
        IdSenal::desde_nombre(fuerte).unwrap(),
        Lectura::NoComprobable(dominio::Motivo::ErrorLectura),
    );
    for senales in [presentes(&[fuerte]), presentes(&[fuerte, debil]), en_duda] {
        for conjunto in [&sola, &juntas] {
            let r = conjunto.evaluar(Ambito::App, &senales);
            let h = r
                .hallazgos
                .iter()
                .find(|h| h.regla.id.texto() == "PRU-10")
                .unwrap();
            assert_eq!((h.gravedad, h.guia), (Gravedad::Media, Guia::Prudente));
        }
    }
}

#[test]
fn una_variante_no_puede_suavizar_otras_reglas() {
    assert_eq!(validar(con_variante()), Ok(()));
    let casos: [fn(&mut Regla); 6] = [
        // En una combinación.
        |r| {
            r.condicion = Condicion::Todas(vec![
                senal("identidad.solo_paquete"),
                senal("identidad.firma_distinta_no_espia"),
            ]);
        },
        // Con una señal que no es de la regla.
        |r| r.condicion = senal("identidad.solo_paquete"),
        |r| r.gravedad = Gravedad::Informativa,
        |r| {
            if let Some(v) = &mut r.variante {
                v.gravedad = Gravedad::Critica;
            }
        },
        |r| {
            if let Some(v) = &mut r.variante {
                v.guia = Guia::CortarConexionYLlamarAlBanco;
            }
        },
        |r| {
            if let Some(v) = &mut r.variante {
                v.explicacion = String::new();
            }
        },
    ];
    for (i, cambio) in casos.into_iter().enumerate() {
        let mut regla = con_variante();
        cambio(&mut regla);
        // Bajar la gravedad de la regla hasta la de la variante es válido.
        let esperado = if i == 2 {
            Ok(())
        } else {
            Err(ErrorRegla::Variante)
        };
        assert_eq!(validar(regla), esperado, "{i}");
    }
}
