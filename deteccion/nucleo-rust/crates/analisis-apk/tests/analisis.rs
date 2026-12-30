//! Requisitos de `specs/S01-analisis-apk`. Todos los archivos se construyen aquí.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

mod generador;

use std::cell::Cell;
use std::collections::BTreeSet;

use analisis_apk::Analizador;
use aplicacion::{
    AnalizadorApk, AppInstalada, Continuar, Control, ErrorAnalisis, ErrorLectura, FuenteApk,
    LimitesAnalisis, SolicitudAnalisis, analizar_app,
};
use dominio::{
    AnalisisApk, Anomalia, Aparicion, CausaOpaca, DiferenciaManifiesto, Fuerza,
    InformadoPorAndroid, Lectura, Motivo, MotivoParcial, Paquete, Particularidad, Pieza,
    Referencia, TipoIncrustado,
};
use generador::*;
use proptest::prelude::*;

const PAQUETE: &str = "pe.ejemplo.app";
const SMS: (&str, &str, &str) = ("Landroid/telephony/SmsManager;", "sendTextMessage", "V");
const CARGA: (&str, &str, &str) = ("Ldalvik/system/DexClassLoader;", "<init>", "V");
const INVOCAR: (&str, &str, &str) = ("Ljava/lang/reflect/Method;", "invoke", "L");
const SESION: (&str, &str, &str) = (
    "Landroid/content/pm/PackageInstaller$Session;",
    "commit",
    "V",
);
const ICONO: (&str, &str, &str) = (
    "Landroid/content/pm/PackageManager;",
    "setComponentEnabledSetting",
    "VLII",
);
const PROYECCION: (&str, &str, &str) = (
    "Landroid/media/projection/MediaProjection;",
    "createVirtualDisplay",
    "L",
);

fn informado() -> InformadoPorAndroid {
    InformadoPorAndroid::solo_paquete(Paquete::nuevo(PAQUETE).unwrap())
}

fn con_manifiesto(mas: Vec<Entrada>) -> Vec<Entrada> {
    let mut todas = vec![entrada("AndroidManifest.xml", manifiesto(PAQUETE).bytes()).comprimida()];
    todas.extend(mas);
    todas
}

fn apk(mas: Vec<Entrada>) -> Vec<u8> {
    zip(con_manifiesto(mas))
}

fn analizar_con(
    base: &dyn FuenteApk,
    divisiones: Vec<&dyn FuenteApk>,
    limites: &LimitesAnalisis,
    control: &dyn Control,
) -> Result<AnalisisApk, ErrorAnalisis> {
    let informado = informado();
    let solicitud = SolicitudAnalisis {
        base,
        divisiones,
        informado: &informado,
    };
    Analizador.analizar(&solicitud, limites, control)
}

fn analizar(base: Vec<u8>) -> AnalisisApk {
    analizar_con(&memoria(base), vec![], &LIMITES, &Siempre).unwrap()
}

fn limitado(base: Vec<u8>, limites: LimitesAnalisis) -> AnalisisApk {
    analizar_con(&memoria(base), vec![], &limites, &Siempre).unwrap()
}

#[test]
fn s01_r01_no_escribe_en_disco() {
    // Clippy rechaza estas llamadas en todo el crate. Aquí se comprueba que la lista sigue puesta y que nadie la apaga.
    let reglas = include_str!("../clippy.toml");
    for prohibida in [
        "fs::write",
        "File::create",
        "OpenOptions::new",
        "Command::new",
    ] {
        assert!(reglas.contains(prohibida), "{prohibida}");
    }
    for archivo in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap() {
        let codigo = std::fs::read_to_string(archivo.unwrap().path()).unwrap();
        assert!(!codigo.contains("disallowed_methods"));
    }
}

#[test]
fn s01_r02_lee_todas_las_piezas() {
    let base = memoria(apk(vec![
        entrada("classes.dex", dex(&[SMS], &[])).comprimida(),
        entrada("classes2.dex", dex(&[SESION], &[])),
        entrada("res/raw/largo.txt", vec![b'a'; 100_000]).comprimida(),
    ]));
    let uno = memoria(apk(vec![entrada("classes.dex", dex(&[ICONO], &[]))]));
    let dos = memoria(apk(vec![entrada("classes2.dex", dex(&[PROYECCION], &[]))]));
    let analisis = analizar_con(&base, vec![&uno, &dos], &LIMITES, &Siempre).unwrap();
    for r in [
        Referencia::Sms,
        Referencia::Instalacion,
        Referencia::OcultarIcono,
        Referencia::CapturaDePantalla,
    ] {
        assert_eq!(analisis.referencia(r), Aparicion::Metodo, "{r:?}");
    }
    assert!(analisis.cobertura.completa());
    for f in [&base, &uno, &dos] {
        assert!(f.mayor.get() <= LIMITES.bloque);
    }
}

#[test]
fn s01_r03_pieza_ilegible_deja_parcial() {
    let base = memoria(apk(vec![entrada("classes.dex", dex(&[SMS], &[]))]));
    let buena = memoria(apk(vec![]));
    let analisis = analizar_con(&base, vec![&Rota, &buena], &LIMITES, &Siempre).unwrap();
    assert_eq!(
        analisis.cobertura.motivos,
        BTreeSet::from([MotivoParcial::Ilegible])
    );
    assert_eq!(
        analisis.cobertura.piezas,
        BTreeSet::from([Pieza::Division(1)])
    );
    assert_eq!(analisis.referencia(Referencia::Sms), Aparicion::Metodo);
}

#[test]
fn s01_r04_limite_agotado_es_parcial() {
    let base = || {
        apk(vec![
            entrada("classes.dex", dex(&[SMS, SESION], &["un texto"])),
            entrada("a.txt", vec![b'a'; 5000]),
            entrada("b.apk", apk(vec![entrada("c.txt", vec![b'c'; 9000])])),
        ])
    };
    let mayor = apk(vec![entrada("c.txt", vec![b'c'; 9000])]).len();
    for (limites, motivo) in [
        (
            LimitesAnalisis {
                entradas: 3,
                ..LIMITES
            },
            MotivoParcial::Entradas,
        ),
        (
            LimitesAnalisis {
                descomprimido: 9000,
                ..LIMITES
            },
            MotivoParcial::Descomprimido,
        ),
        (
            LimitesAnalisis {
                por_entrada: 4999,
                ..LIMITES
            },
            MotivoParcial::Descomprimido,
        ),
        (
            LimitesAnalisis {
                en_memoria: mayor - 1,
                ..LIMITES
            },
            MotivoParcial::Memoria,
        ),
        (
            LimitesAnalisis {
                filas_dex: 5,
                ..LIMITES
            },
            MotivoParcial::Tablas,
        ),
        (
            LimitesAnalisis {
                incrustados: 0,
                ..LIMITES
            },
            MotivoParcial::Memoria,
        ),
    ] {
        let analisis = limitado(base(), limites);
        assert!(analisis.cobertura.motivos.contains(&motivo), "{motivo:?}");
        assert_eq!(analisis.cobertura.piezas, BTreeSet::from([Pieza::Base]));
    }
    assert!(limitado(base(), LIMITES).cobertura.completa());
    let limites = LimitesAnalisis {
        piezas: 2,
        ..LIMITES
    };
    let (base, a, b) = (memoria(base()), memoria(apk(vec![])), memoria(apk(vec![])));
    let analisis = analizar_con(&base, vec![&a, &b], &limites, &Siempre).unwrap();
    assert!(analisis.cobertura.motivos.contains(&MotivoParcial::Piezas));
}

#[test]
fn s01_r04_bomba_de_descompresion() {
    let mut bomba = entrada("res/raw/x", vec![0; 6 << 20]).comprimida();
    bomba.tamano = Some(1024);
    let analisis = analizar(apk(vec![bomba]));
    assert_eq!(
        analisis.cobertura.motivos,
        BTreeSet::from([MotivoParcial::Descomprimido])
    );
}

#[test]
fn s01_r05_no_vista_no_es_ausente() {
    let analisis = analizar(apk(vec![entrada("classes.dex", dex(&[], &["hola"]))]));
    assert!(analisis.cobertura.completa());
    for r in Referencia::TODOS {
        assert_eq!(analisis.referencia(*r), Aparicion::NoVista);
    }
}

struct AppDePrueba {
    versiones: Vec<u32>,
    identidades: Cell<usize>,
    aperturas: Cell<usize>,
}
impl AppInstalada for AppDePrueba {
    type Identidad = u32;
    type Fuente = Memoria;
    fn identidad(&self) -> Result<u32, ErrorLectura> {
        let i = self.identidades.get();
        self.identidades.set(i + 1);
        self.versiones.get(i).copied().ok_or(ErrorLectura)
    }
    fn abrir(&self, identidad: &u32) -> Result<Vec<Memoria>, ErrorLectura> {
        self.aperturas.set(self.aperturas.get() + 1);
        let codigo = if *identidad == 1 { SMS } else { SESION };
        Ok(vec![memoria(apk(vec![entrada(
            "classes.dex",
            dex(&[codigo], &[]),
        )]))])
    }
    fn informado(&self) -> InformadoPorAndroid {
        informado()
    }
}
fn app_de_prueba(versiones: Vec<u32>) -> AppDePrueba {
    AppDePrueba {
        versiones,
        identidades: Cell::new(0),
        aperturas: Cell::new(0),
    }
}

#[test]
fn s01_r06_actualizada_una_vez_repite() {
    let app = app_de_prueba(vec![1, 2, 2, 2]);
    let Lectura::Presente(analisis) = analizar_app(&app, None, &Analizador, &LIMITES, &Siempre)
    else {
        panic!("se esperaba un análisis");
    };
    assert_eq!(
        analisis.referencia(Referencia::Instalacion),
        Aparicion::Metodo
    );
    assert_eq!(analisis.referencia(Referencia::Sms), Aparicion::NoVista);
}

#[test]
fn s07_r10_cambio_durante_la_lectura() {
    const CAMBIO: dominio::LecturaAnalisis = Lectura::NoComprobable(Motivo::CambioDuranteLaLectura);
    // Se actualizó entre leer sus señales y abrir su archivo.
    let otra = app_de_prueba(vec![2, 2]);
    let lectura = analizar_app(&otra, Some(&1), &Analizador, &LIMITES, &Siempre);
    assert_eq!((lectura, otra.aperturas.get()), (CAMBIO, 0));
    // Se actualiza mientras se abre: lo leído ya no es de las señales.
    let app = app_de_prueba(vec![1, 2, 2, 2]);
    let lectura = analizar_app(&app, Some(&1), &Analizador, &LIMITES, &Siempre);
    assert_eq!(lectura, CAMBIO);
    let igual = app_de_prueba(vec![1, 1]);
    let lectura = analizar_app(&igual, Some(&1), &Analizador, &LIMITES, &Siempre);
    assert!(lectura.dato().is_some());
    let dos_veces = app_de_prueba(vec![1, 2, 3, 4]);
    assert_eq!(
        analizar_app(&dos_veces, None, &Analizador, &LIMITES, &Siempre),
        CAMBIO
    );
}

#[test]
fn s01_r06_actualizada_dos_veces_no_comprobable() {
    let app = app_de_prueba(vec![1, 2, 3, 4]);
    assert_eq!(
        analizar_app(&app, None, &Analizador, &LIMITES, &Siempre),
        Lectura::NoComprobable(Motivo::CambioDuranteLaLectura)
    );
    assert_eq!(app.aperturas.get(), 2);
    let retirada = app_de_prueba(vec![1]);
    assert_eq!(
        analizar_app(&retirada, None, &Analizador, &LIMITES, &Siempre),
        Lectura::NoComprobable(Motivo::ErrorLectura)
    );
}

struct Hasta(Cell<usize>, Continuar);
impl Control for Hasta {
    fn continuar(&self) -> Continuar {
        match self.0.get() {
            0 => self.1,
            n => {
                self.0.set(n - 1);
                Continuar::Si
            }
        }
    }
}

#[test]
fn s01_r07_cancelar_detiene() {
    let bytes = apk(vec![
        entrada("classes.dex", dex(&[SMS], &[])),
        entrada("a.txt", vec![b'a'; 50_000]),
    ]);
    let completa = memoria(bytes.clone());
    analizar_con(&completa, vec![], &LIMITES, &Siempre).unwrap();
    assert!(completa.lecturas.get() > 10);
    for n in 0..completa.lecturas.get() {
        for (orden, motivo) in [
            (Continuar::Cancelado, MotivoParcial::Cancelado),
            (Continuar::SinTiempo, MotivoParcial::Tiempo),
        ] {
            let fuente = memoria(bytes.clone());
            let control = Hasta(Cell::new(n), orden);
            let analisis = analizar_con(&fuente, vec![], &LIMITES, &control).unwrap();
            assert_eq!(fuente.lecturas.get(), n, "se pregunta antes de cada bloque");
            assert_eq!(analisis.cobertura.motivos, BTreeSet::from([motivo]));
        }
    }
}

#[test]
fn s01_r08_cada_anomalia() {
    let normal = || entrada("a.txt", b"hola".to_vec());
    let con = |cambiar: &dyn Fn(&mut Entrada)| {
        let mut e = normal();
        cambiar(&mut e);
        vec![e]
    };
    let mut dex_roto = dex(&[SMS], &[]);
    dex_roto[0x3c..0x40].copy_from_slice(&u32::MAX.to_le_bytes());
    for (entradas, esperada) in [
        (vec![normal()], None),
        (vec![normal(), normal()], Some(Anomalia::EntradaDuplicada)),
        (
            con(&|e| e.nombre_local = Some("b.txt".into())),
            Some(Anomalia::CabecerasDistintas),
        ),
        (
            con(&|e| e.metodo_local = Some(8)),
            Some(Anomalia::CabecerasDistintas),
        ),
        (con(&|e| e.metodo = 99), Some(Anomalia::MetodoDesconocido)),
        (con(&|e| e.indicadores = 1), Some(Anomalia::CifradoFalso)),
        (con(&|e| e.tamano = Some(3)), Some(Anomalia::TamanoFalso)),
        (
            con(&|e| e.antes = b"escondido".to_vec()),
            Some(Anomalia::BytesSinDueno),
        ),
        (
            vec![entrada("classes.dex", dex_roto)],
            Some(Anomalia::DexMalformado),
        ),
        (
            vec![
                normal(),
                Entrada {
                    misma_que_la_anterior: true,
                    nombre: "a.txt".into(),
                    datos: b"hola".to_vec(),
                    ..Entrada::default()
                },
            ],
            Some(Anomalia::EntradasSolapadas),
        ),
    ] {
        let analisis = analizar(apk(entradas));
        match esperada {
            // Dos entradas en el mismo sitio con distinto nombre también difieren de su cabecera; aquí comparten nombre.
            Some(Anomalia::EntradasSolapadas) => assert_eq!(
                analisis.anomalias,
                BTreeSet::from([Anomalia::EntradasSolapadas, Anomalia::EntradaDuplicada])
            ),
            otra => assert_eq!(analisis.anomalias, otra.into_iter().collect()),
        }
    }
    let mut roto = manifiesto(PAQUETE).bytes();
    let fin = roto.len() - 20;
    roto[fin..fin + 4].copy_from_slice(&u32::MAX.to_le_bytes());
    let analisis = analizar(zip(vec![entrada("AndroidManifest.xml", roto)]));
    assert_eq!(
        analisis.anomalias,
        BTreeSet::from([Anomalia::ManifiestoMalformado])
    );
}

#[test]
fn s01_r08_descriptor_de_datos_es_legitimo() {
    for metodo in [0, 8] {
        let e = Entrada {
            descriptor: true,
            metodo,
            ..entrada("a.txt", vec![b'a'; 900])
        };
        let analisis = analizar(apk(vec![e, entrada("b.txt", b"b".to_vec())]));
        assert_eq!(analisis.anomalias, BTreeSet::new());
    }
}

#[test]
fn s01_r09_metodo_falso_se_lee_como_android() {
    let mut m = entrada("AndroidManifest.xml", manifiesto("pe.otro.nombre").bytes());
    m.metodo = 0x1234;
    let mut codigo = entrada("classes2.dex", dex(&[SMS], &[]));
    codigo.metodo = 0x1234;
    let analisis = analizar(zip(vec![m, codigo]));
    assert_eq!(
        analisis.anomalias,
        BTreeSet::from([Anomalia::MetodoDesconocido])
    );
    // El manifiesto se leyó: por eso se sabe que el nombre es otro.
    assert_eq!(
        analisis.diferencias,
        BTreeSet::from([DiferenciaManifiesto::Paquete])
    );
    assert_eq!(
        analisis.cobertura.motivos,
        BTreeSet::from([MotivoParcial::Ilegible])
    );
    assert_eq!(
        analisis.referencia(Referencia::Sms),
        Aparicion::AnalisisParcial
    );
}

const ACCESIBILIDAD: &str = "android.permission.BIND_ACCESSIBILITY_SERVICE";

#[test]
fn s01_r11_compara_manifiesto() {
    let mut m = manifiesto(PAQUETE);
    m.permisos = vec!["android.permission.CAMERA".into()];
    m.componentes = vec![
        ("service".into(), ".Servicio".into(), ACCESIBILIDAD.into()),
        (
            "service".into(),
            "pe.ejemplo.Otro".into(),
            "pe.ejemplo.PROPIO".into(),
        ),
    ];
    let base = zip(vec![entrada("AndroidManifest.xml", m.bytes())]);
    let analizar = |version, permisos: &[&str], componentes: &[(&str, &str)]| {
        let informado = InformadoPorAndroid {
            paquete: Paquete::nuevo(PAQUETE).unwrap(),
            version: Lectura::Presente(version),
            permisos: Lectura::Presente(permisos.iter().map(|&p| p.into()).collect()),
            componentes: Lectura::Presente(
                componentes
                    .iter()
                    .map(|&(c, p)| (c.into(), p.into()))
                    .collect(),
            ),
        };
        let solicitud = SolicitudAnalisis {
            base: &memoria(base.clone()),
            divisiones: vec![],
            informado: &informado,
        };
        Analizador
            .analizar(&solicitud, &LIMITES, &Siempre)
            .unwrap()
            .diferencias
    };
    let (camara, servicio) = ("android.permission.CAMERA", "pe.ejemplo.app.Servicio");
    assert_eq!(
        analizar(7, &[camara], &[(servicio, ACCESIBILIDAD)]),
        BTreeSet::new()
    );
    assert_eq!(
        analizar(8, &[camara], &[]),
        BTreeSet::from([
            DiferenciaManifiesto::Version,
            DiferenciaManifiesto::Componentes
        ])
    );
    assert_eq!(
        analizar(
            7,
            &[camara, "android.permission.implicito"],
            &[(servicio, ACCESIBILIDAD)]
        ),
        BTreeSet::from([DiferenciaManifiesto::Permisos])
    );
}

#[test]
fn s01_r13_busca_por_contenido() {
    let mut texto = entrada("res/raw/a.txt", dex(&[], &["x"])).comprimida();
    texto.antes = b"dex\n035\0suelto".to_vec();
    let analisis = analizar(apk(vec![
        entrada(
            "assets/foto.png",
            zip(vec![entrada(
                "AndroidManifest.xml",
                manifiesto("pe.otra.app").bytes(),
            )]),
        ),
        texto,
        entrada(
            "assets/plugin.bin",
            zip(vec![entrada("classes.dex", dex(&[], &["x"]))]),
        ),
        entrada(
            "assets/normal.zip",
            zip(vec![entrada("leeme.txt", b"hola".to_vec())]),
        ),
    ]));
    let vistos: Vec<_> = analisis
        .incrustados
        .iter()
        .map(|i| (i.ruta.as_str(), i.tipo.clone()))
        .collect();
    assert_eq!(
        vistos,
        [
            (
                "assets/foto.png",
                TipoIncrustado::Apk(Some(Paquete::nuevo("pe.otra.app").unwrap()))
            ),
            ("assets/plugin.bin", TipoIncrustado::Dex),
            ("res/raw/a.txt", TipoIncrustado::Dex),
        ]
    );
    assert_eq!(
        analisis.anomalias,
        BTreeSet::from([Anomalia::BytesSinDueno])
    );
}

#[test]
fn s01_r13_relleno_de_herramientas_es_legitimo() {
    // zipflinger, de Android, rellena los huecos con cabeceras locales sin nombre y ceros.
    let mut hueco = b"PK\x03\x04".to_vec();
    hueco.extend([0; 24]);
    hueco.extend(10_u16.to_le_bytes());
    hueco.extend([0; 10]);
    let mut e = entrada("a.txt", b"hola".to_vec());
    e.antes = hueco.clone();
    let mut f = entrada("b.txt", b"hola".to_vec());
    f.antes = vec![0; 300];
    assert_eq!(analizar(apk(vec![e.clone(), f])).anomalias, BTreeSet::new());
    // El mismo hueco con algo dentro ya no es relleno.
    e.antes[35] = b'x';
    assert_eq!(
        analizar(apk(vec![e])).anomalias,
        BTreeSet::from([Anomalia::BytesSinDueno])
    );
}

#[test]
fn s01_r04_relleno_hostil_no_multiplica_la_lectura() {
    let mut uno = vec![0];
    uno.extend(b"PK\x03\x04");
    uno.extend([0; 26]);
    let mut e = entrada("a.txt", b"hola".to_vec());
    e.antes = uno.repeat(2000);
    let fuente = memoria(apk(vec![e]));
    let analisis = analizar_con(&fuente, vec![], &LIMITES, &Siempre).unwrap();
    assert_eq!(analisis.anomalias, BTreeSet::new());
    assert!(fuente.leidos.get() < 6 * fuente.bytes.len());
}

#[test]
fn s01_r13_bloque_de_firma_y_comentario() {
    let con = |firma: Vec<(u32, Vec<u8>)>, comentario: &[u8]| {
        analizar(
            Zip {
                entradas: con_manifiesto(vec![]),
                firma,
                comentario: comentario.to_vec(),
            }
            .bytes(),
        )
    };
    let normal = con(
        vec![(0x7109_871a, vec![1; 50]), (0x4272_6577, vec![0; 40])],
        b"",
    );
    assert_eq!(normal.particularidades, BTreeSet::new());
    assert_eq!(normal.anomalias, BTreeSet::new());
    let raro = con(vec![(0x1111_1111, dex(&[], &["x"]))], b"canal");
    assert_eq!(
        raro.particularidades,
        Particularidad::TODOS.iter().copied().collect()
    );
    assert_eq!(raro.anomalias, BTreeSet::new());
    assert_eq!(raro.contenido_oculto(), Some(Fuerza::Contexto));
    // Datos en el relleno de verificación.
    let relleno = con(vec![(0x4272_6577, vec![7; 40])], b"");
    assert_eq!(
        relleno.particularidades,
        BTreeSet::from([Particularidad::BloqueDeFirmaDesconocido])
    );
}

#[test]
fn s01_r14_bibliotecas_normales() {
    let analisis = analizar(apk(vec![
        entrada("lib/arm64-v8a/x.so", b"\x7fELF\x02\x01\x01".to_vec()),
        entrada("classes.dex", dex(&[], &["a"])),
        entrada("classes2.dex", dex(&[], &["b"])),
        entrada("classes10.dex", dex(&[], &["c"])),
    ]));
    assert_eq!(analisis.incrustados, BTreeSet::new());
    assert_eq!(analisis.anomalias, BTreeSet::new());
    assert_eq!(analisis.contenido_oculto(), None);
}

#[test]
fn s01_r15_no_entra_en_el_segundo_nivel() {
    let interno = apk(vec![entrada("classes.dex", dex(&[SMS], &[]))]);
    let medio = zip(vec![
        entrada("AndroidManifest.xml", manifiesto("pe.medio").bytes()),
        entrada("assets/interno.apk", interno),
    ]);
    let analisis = analizar(apk(vec![entrada("assets/medio.apk", medio.clone())]));
    let unico = analisis.incrustados.first().unwrap();
    assert_eq!(analisis.incrustados.len(), 1);
    assert_eq!(unico.tamano, medio.len() as u64);
    assert_eq!(unico.sha256.bytes(), &sha256(&medio));
    assert_eq!(
        unico.tipo,
        TipoIncrustado::Apk(Some(Paquete::nuevo("pe.medio").unwrap()))
    );
    assert_ne!(analisis.referencia(Referencia::Sms), Aparicion::Metodo);
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    use sha2::Digest;
    sha2::Sha256::digest(bytes).into()
}

#[test]
fn s01_r15_incrustado_que_no_cabe() {
    let dentro = apk(vec![entrada("a", vec![b'a'; 30_000])]);
    let limites = LimitesAnalisis {
        en_memoria: 20_000,
        ..LIMITES
    };
    let analisis = limitado(apk(vec![entrada("x.apk", dentro.clone())]), limites);
    let unico = analisis.incrustados.first().unwrap();
    assert_eq!(unico.tipo, TipoIncrustado::ZipSinAbrir);
    assert_eq!(unico.sha256.bytes(), &sha256(&dentro));
    assert_eq!(
        analisis.cobertura.motivos,
        BTreeSet::from([MotivoParcial::Memoria])
    );
}

#[test]
fn s01_r16_apk_de_reloj_es_solo_apoyo() {
    let reloj = zip(vec![entrada(
        "AndroidManifest.xml",
        manifiesto(PAQUETE).bytes(),
    )]);
    let analisis = analizar(apk(vec![entrada("res/raw/reloj.apk", reloj)]));
    assert_eq!(analisis.contenido_oculto(), Some(Fuerza::Apoyo));
}

#[test]
fn s01_r17_entropia_ignora_comprimidos() {
    let mut foto = b"\xff\xd8\xff\xe0".to_vec();
    foto.extend(al_azar(20_000));
    let limpios = apk(vec![
        entrada("a.jpg", foto),
        entrada("b.zip", zip(vec![entrada("c", al_azar(20_000))])),
        entrada("corto", al_azar(1000)),
        entrada("texto", vec![b'a'; 20_000]),
    ]);
    assert!(!analizar(limpios).datos_cifrados);
    let cifrado = analizar(apk(vec![entrada("assets/d", al_azar(20_000))]));
    assert!(cifrado.datos_cifrados);
    assert_eq!(cifrado.contenido_oculto(), Some(Fuerza::Contexto));
}

#[test]
fn s01_r18_cada_referencia() {
    let servicio = "Landroid/accessibilityservice/AccessibilityService;";
    let mio = "Lpe/ejemplo/Servicio;";
    type Metodo<'a> = (&'a str, &'a str, &'a str);
    let casos: Vec<(Vec<Metodo<'_>>, Referencia)> = vec![
        (vec![CARGA], Referencia::CargaDinamica),
        (
            vec![("Ldalvik/system/InMemoryDexClassLoader;", "<init>", "V")],
            Referencia::CargaDinamica,
        ),
        (
            vec![("Ldalvik/system/DelegateLastClassLoader;", "<init>", "V")],
            Referencia::CargaDinamica,
        ),
        (
            vec![("Ldalvik/system/BaseDexClassLoader;", "<init>", "V")],
            Referencia::CargaDinamica,
        ),
        (
            vec![("Ldalvik/system/PathClassLoader;", "<init>", "V")],
            Referencia::CargaDinamica,
        ),
        (
            vec![("Ldalvik/system/DexFile;", "loadDex", "L")],
            Referencia::CargaDinamica,
        ),
        (
            vec![
                ("Landroid/app/AppComponentFactory;", "<init>", "V"),
                (mio, "instantiateClassLoader", "LLL"),
            ],
            Referencia::CargaDinamica,
        ),
        (vec![INVOCAR], Referencia::Reflexion),
        (
            vec![("Ljava/lang/Class;", "forName", "LL")],
            Referencia::Reflexion,
        ),
        (vec![PROYECCION], Referencia::CapturaDePantalla),
        // Una llamada desde el propio servicio figura con su clase, no con la de Android.
        (
            vec![(servicio, "<init>", "V"), (mio, "takeScreenshot", "VILL")],
            Referencia::CapturaDePantalla,
        ),
        (
            vec![(servicio, "<init>", "V"), (mio, "dispatchGesture", "ZLLL")],
            Referencia::Gestos,
        ),
        (
            vec![(servicio, "performGlobalAction", "ZI")],
            Referencia::Gestos,
        ),
        (vec![SMS], Referencia::Sms),
        (
            vec![(
                "Landroid/provider/Telephony$Sms$Intents;",
                "getMessagesFromIntent",
                "LL",
            )],
            Referencia::Sms,
        ),
        (vec![SESION], Referencia::Instalacion),
        (vec![ICONO], Referencia::OcultarIcono),
    ];
    for (metodos, referencia) in casos {
        let analisis = analizar(apk(vec![entrada("classes.dex", dex(&metodos, &[]))]));
        assert_eq!(
            analisis.referencia(referencia),
            Aparicion::Metodo,
            "{metodos:?}"
        );
        assert_eq!(analisis.vistas.len(), 1, "{metodos:?}");
        assert_eq!(analisis.anomalias, BTreeSet::new());
    }
    for texto in [
        "android.telephony.SmsManager",
        "android/telephony/SmsManager",
        SMS.0,
    ] {
        let analisis = analizar(apk(vec![entrada("classes.dex", dex(&[], &[texto]))]));
        assert_eq!(
            analisis.referencia(Referencia::Sms),
            Aparicion::Texto,
            "{texto}"
        );
    }
    // Métodos propios con el mismo nombre, sin relación con Android.
    let analisis = analizar(apk(vec![entrada(
        "classes.dex",
        dex(
            &[
                (mio, "takeScreenshot", "VILL"),
                (mio, "invoke", "L"),
                (mio, "commit", "V"),
            ],
            &[],
        ),
    )]));
    assert!(analisis.vistas.is_empty());
}

#[test]
fn s01_r18_dex_041() {
    let analisis = analizar(apk(vec![entrada(
        "classes.dex",
        dex_041(&[SMS], &[SESION]),
    )]));
    assert_eq!(analisis.referencia(Referencia::Sms), Aparicion::Metodo);
    assert_eq!(
        analisis.referencia(Referencia::Instalacion),
        Aparicion::Metodo
    );
    assert_eq!(analisis.anomalias, BTreeSet::new());
}

#[test]
fn s01_r20_codigo_opaco() {
    let codigo = |m| entrada("classes.dex", dex(&[m], &[]));
    for (entradas, causa) in [
        (vec![codigo(CARGA)], CausaOpaca::CargaDinamica),
        (vec![codigo(INVOCAR)], CausaOpaca::Reflexion),
        (
            vec![entrada("assets/x", dex(&[], &["a"]))],
            CausaOpaca::DexIncrustado,
        ),
        (
            vec![entrada("lib/x86/a.so", b"\x7fELF".to_vec())],
            CausaOpaca::CodigoNativo,
        ),
    ] {
        let analisis = analizar(apk(entradas));
        assert_eq!(analisis.opaco, BTreeSet::from([causa]));
        assert_eq!(analisis.referencia(Referencia::Sms), Aparicion::CodigoOpaco);
    }
}

#[test]
fn s01_r22_errores_sin_contenido() {
    let marca = "pe.marcado.secreto";
    let no_zip = analizar_con(&memoria(marca.into()), vec![], &LIMITES, &Siempre).unwrap_err();
    let rota = analizar_con(&Rota, vec![], &LIMITES, &Siempre).unwrap_err();
    assert_eq!(
        (no_zip, rota),
        (ErrorAnalisis::NoEsZip, ErrorAnalisis::SinAcceso)
    );
    for texto in [
        no_zip.to_string(),
        rota.to_string(),
        ErrorLectura.to_string(),
    ] {
        assert!(!texto.contains("marcado"));
    }
}

#[test]
fn evasion_reflexion_cifrada() {
    // El nombre va cifrado: no se sabe qué se llama, pero tampoco se dice que no esté.
    let analisis = analizar(apk(vec![entrada(
        "classes.dex",
        dex(&[INVOCAR], &["qbs.uzr"]),
    )]));
    assert_eq!(analisis.referencia(Referencia::Sms), Aparicion::CodigoOpaco);
}

#[test]
fn evasion_incrustado_disfrazado() {
    // Límite conocido: dentro de una entrada solo se mira el comienzo.
    let codigo = dex(&[SMS], &[]);
    let mut corrido = vec![0];
    corrido.extend(&codigo);
    let xor: Vec<u8> = codigo.iter().map(|b| b ^ 0x5a).collect();
    let analisis = analizar(apk(vec![entrada("a", corrido), entrada("b", xor)]));
    assert_eq!(analisis.incrustados, BTreeSet::new());
}

fn cualquier_apk() -> impl Strategy<Value = Vec<u8>> {
    let pieza = prop_oneof![
        Just(entrada("classes.dex", dex(&[SMS], &["a"]))),
        Just(entrada("classes2.dex", dex(&[SESION, ICONO], &[])).comprimida()),
        Just(entrada("assets/x", dex(&[], &["b"]))),
        Just(entrada("assets/y.apk", apk(vec![]))),
        Just(entrada("lib/x86/a.so", b"\x7fELF".to_vec())),
        proptest::collection::vec(any::<u8>(), 0..300).prop_map(|b| entrada("c.bin", b)),
    ];
    proptest::collection::vec(pieza, 0..5).prop_map(apk)
}

proptest! {
    #[test]
    fn s01_r21_orden_indiferente(piezas in proptest::collection::vec(cualquier_apk(), 1..5), giro in 0..5_usize) {
        let base = memoria(apk(vec![]));
        let fuentes: Vec<_> = piezas.into_iter().map(memoria).collect();
        let mut orden: Vec<&dyn FuenteApk> = fuentes.iter().map(|f| f as &dyn FuenteApk).collect();
        let limites = LimitesAnalisis { descomprimido: 6000, ..LIMITES };
        let uno = analizar_con(&base, orden.clone(), &limites, &Siempre).unwrap();
        let n = orden.len();
        orden.rotate_left(giro % n);
        prop_assert_eq!(uno, analizar_con(&base, orden, &limites, &Siempre).unwrap());
    }

    #[test]
    fn s01_r05_limite_al_azar_nunca_dice_no_vista(bytes in cualquier_apk(), tope in 0..4000_u64) {
        let entero = analizar(bytes.clone());
        let analisis = limitado(bytes, LimitesAnalisis { descomprimido: tope, ..LIMITES });
        if !analisis.cobertura.completa() {
            for r in Referencia::TODOS {
                prop_assert_ne!(analisis.referencia(*r), Aparicion::NoVista);
            }
        } else {
            prop_assert_eq!(analisis, entero);
        }
    }

    #[test]
    fn s01_r08_bytes_al_azar_no_rompen(mut bytes in cualquier_apk(), cambios in proptest::collection::vec((any::<usize>(), any::<u8>()), 0..12)) {
        for (donde, valor) in cambios {
            let i = donde % bytes.len();
            bytes[i] = valor;
        }
        let _ = analizar_con(&memoria(bytes), vec![], &LIMITES, &Siempre);
    }
}
