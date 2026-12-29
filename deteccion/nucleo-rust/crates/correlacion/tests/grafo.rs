//! S03: grafo de una revisión, con dos revisiones cuando hace falta recordar.
#![allow(missing_docs, clippy::unwrap_used, clippy::indexing_slicing)]

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};

use aplicacion::*;
use correlacion::{Grafo, LimitesGrafo};
use dominio::*;
use proptest::prelude::*;

const SI: Valor = Lectura::Presente(());
const NO: Valor = Lectura::Ausente;
const LIMITES: LimitesGrafo = LimitesGrafo {
    nodos: 10_000,
    relaciones: 20_000,
    saltos: 2,
};
const PUBLICO: &str = "ff";

fn paquete(texto: &str) -> Paquete {
    Paquete::nuevo(texto).unwrap()
}

fn huella(par: &str) -> HuellaSha256 {
    HuellaSha256::desde_hex(&par.repeat(32)).unwrap()
}

fn certificados(par: &str) -> Lectura<BTreeSet<HuellaSha256>> {
    Lectura::Presente(BTreeSet::from([huella(par)]))
}

fn id(nombre: &str) -> IdSenal {
    IdSenal::desde_nombre(nombre).unwrap()
}

/// App con todo leído, sin accesos y sin instalador conocido.
fn app(nombre: &str, certificado: &str) -> ObservacionApp {
    let mut senales = Senales::default();
    for id in IdSenal::todas().filter(|s| s.ambito() == Ambito::App && !s.es_derivada()) {
        senales.fijar(id, NO);
    }
    ObservacionApp {
        paquete: paquete(nombre),
        version_codigo: Lectura::Presente(1),
        etiqueta: Lectura::Ausente,
        instalador: Lectura::Ausente,
        iniciador: Lectura::NoComprobable(Motivo::RestringidoPorSistema),
        certificados_anteriores: Lectura::Ausente,
        iniciador_certificados_sha256: Lectura::NoComprobable(Motivo::RestringidoPorSistema),
        certificados_sha256: certificados(certificado),
        certificados_sha1: Lectura::NoComprobable(Motivo::ErrorLectura),
        senales,
        detalle: DetalleAccesos::default(),
        instalacion: InstalacionApp::default(),
        visible: Default::default(),
    }
}

/// La misma, instalada por otra app.
fn por(mut app: ObservacionApp, quien: &str, certificado: &str) -> ObservacionApp {
    app.instalador = Lectura::Presente(paquete(quien));
    app.iniciador = Lectura::Presente(paquete(quien));
    app.iniciador_certificados_sha256 = certificados(certificado);
    app
}

fn del_sistema(mut app: ObservacionApp) -> ObservacionApp {
    app.senales.fijar(id("app.iniciador_del_sistema"), SI);
    app
}

fn hallazgo(regla: ReferenciaRegla, gravedad: Gravedad, causa: IdSenal) -> Hallazgo {
    Hallazgo {
        regla,
        clasificacion: Clasificacion::Revisar,
        gravedad,
        confianza: Confianza::Baja,
        guia: Guia::ConfirmarSiLaReconoces,
        tecnicas: vec![],
        titulo: "t".into(),
        explicacion: "e".into(),
        falsos_positivos: vec![],
        causas: vec![causa],
        sin_comprobar: vec![],
        sustituye: vec![],
        experimental: false,
        rebajado: false,
    }
}

/// Señala las apps que tienen administrador activo, avisa de las que usan la cámara y deja en duda las que no se pudo leer.
struct Reglas;
impl EvaluadorReglas for Reglas {
    fn evaluar(&self, _: Ambito, senales: &Senales) -> ResultadoReglas {
        let clave = id("administrador.activo");
        let regla = || ReferenciaRegla {
            id: IdRegla::nuevo("PRU-01").unwrap(),
            version: 1,
        };
        let mut r = ResultadoReglas {
            version_reglas: 1,
            reglas_evaluadas: 1,
            ..ResultadoReglas::default()
        };
        let leve = id("camara.activo");
        if senales.valor(leve) == SI {
            r.hallazgos
                .push(hallazgo(regla(), Gravedad::Informativa, leve));
        }
        match senales.valor(clave) {
            Lectura::Presente(()) => r.hallazgos.push(hallazgo(regla(), Gravedad::Media, clave)),
            Lectura::NoComprobable(motivo) => r.sin_comprobar.push(ReglaSinComprobar {
                regla: regla(),
                clasificacion: Clasificacion::Revisar,
                guia: Guia::ConfirmarSiLaReconoces,
                gravedad: Gravedad::Media,
                presentes: vec![],
                faltan: vec![SenalSinComprobar {
                    senal: clave,
                    motivo,
                }],
                experimental: false,
                rebajado: false,
            }),
            Lectura::Ausente => {}
        }
        r
    }
    fn sin_activar(&self) -> &[DeteccionSinActivar] {
        &[]
    }
}

fn senalada(mut app: ObservacionApp) -> ObservacionApp {
    app.senales.fijar(id("administrador.activo"), SI);
    app
}

struct Indicadores;
impl CatalogoIndicadores for Indicadores {
    fn version(&self) -> u64 {
        1
    }
    fn comparar(&self, app: &ObservacionApp) -> Coincidencias {
        let tienda = app.instalador == Lectura::Presente(paquete("pe.tienda.verificada"));
        Coincidencias {
            tienda_verificada: if tienda { SI } else { NO },
            ..Coincidencias::no_comprobables(Motivo::NoInformada)
        }
    }
    fn es_certificado_publico(&self, h: &HuellaSha256) -> bool {
        *h == huella(PUBLICO)
    }
}

/// Guarda el grafo entero, que el informe no lleva.
struct Entero(LimitesGrafo, Cell<Correlacion>);
impl Correlador for Entero {
    fn correlacionar(&self, e: &EntradaCorrelacion<'_>) -> Correlacion {
        let c = Grafo(self.0).correlacionar(e);
        self.1.set(c.clone());
        c
    }
}

#[derive(Default)]
struct Telefono(Option<LineaBase>);
impl AlmacenLineaBase for Telefono {
    fn leer(&self) -> Result<EstadoLineaBase, ErrorAlmacen> {
        // Pasa por el formato guardado: lo que no se escriba, se olvida.
        Ok(self.0.as_ref().map_or(EstadoLineaBase::NoCreada, |b| {
            let bytes = contrato::escribir_linea_base(b).unwrap();
            EstadoLineaBase::Disponible(contrato::leer_linea_base(&bytes).unwrap())
        }))
    }
    fn guardar(&mut self, b: &LineaBase) -> Result<(), ErrorAlmacen> {
        self.0 = Some(b.clone());
        Ok(())
    }
    fn borrar(&mut self) -> Result<(), ErrorAlmacen> {
        self.0 = None;
        Ok(())
    }
}

impl Telefono {
    fn con(
        &mut self,
        dia: u8,
        apps: Vec<ObservacionApp>,
        completo: bool,
        limites: LimitesGrafo,
    ) -> (InformeRevision, Correlacion) {
        let correlador = Entero(limites, Cell::default());
        let informe = revisar(
            &Reglas,
            &Indicadores,
            self,
            &correlador,
            SolicitudRevision {
                inventario: completo.then(|| apps.iter().map(|a| a.paquete.clone()).collect()),
                apps,
                dispositivo: None,
                hoy: Fecha::desde_texto(&format!("2026-12-{dia:02}")).unwrap(),
                instante: None,
                analisis: BTreeMap::new(),
                paquete: None,
            },
        )
        .unwrap();
        (informe, correlador.1.take())
    }

    fn dia(&mut self, dia: u8, apps: Vec<ObservacionApp>) -> Correlacion {
        self.con(dia, apps, true, LIMITES).1
    }
}

fn una_vez(apps: Vec<ObservacionApp>) -> Correlacion {
    Telefono::default().dia(20, apps)
}

/// `instalador estado clase fecha` de cada `instalo` hacia la app.
fn instalo(c: &Correlacion, a: &str) -> Vec<String> {
    let hacia = Nodo::App(paquete(a));
    c.relaciones
        .iter()
        .filter(|r| r.tipo == TipoRelacion::Instalo && r.a == hacia)
        .map(|r| match &r.de {
            Nodo::Instalador {
                paquete,
                estado,
                clase,
            } => format!(
                "{} {} {} {}",
                paquete.texto(),
                estado.nombre(),
                clase.nombre(),
                r.fecha
            ),
            otro => unreachable!("{otro:?}"),
        })
        .collect()
}

fn propuestas(c: &Correlacion) -> Vec<(&str, MotivoPropuesta)> {
    let todas = c.propuestas.iter();
    todas.map(|p| (p.paquete.texto(), p.motivo)).collect()
}

#[test]
fn s03_r01_nodos_y_sentido_de_cada_relacion() {
    let mut t = Telefono::default();
    t.dia(1, vec![por(app("a.mala", "aa"), "a.trae", "bb")]);
    let mut mala = senalada(por(app("a.mala", "aa"), "a.trae", "bb"));
    mala.senales.fijar(id("sms.concedido"), SI);
    let c = t.dia(2, vec![mala, app("a.trae", "bb")]);
    for r in &c.relaciones {
        let bien = matches!(
            (r.tipo, &r.de, &r.a),
            (TipoRelacion::Instalo, Nodo::Instalador { .. }, Nodo::App(_))
                | (
                    TipoRelacion::Firmo,
                    Nodo::Certificado(_),
                    Nodo::App(_) | Nodo::Instalador { .. }
                )
                | (TipoRelacion::Obtuvo, Nodo::App(_), Nodo::Acceso(..))
                | (TipoRelacion::Cambio, Nodo::App(_), Nodo::Cambio(..))
                | (TipoRelacion::Contiene, Nodo::App(_), Nodo::Artefacto(..))
        );
        assert!(bien, "{r:?}");
        assert!(c.nodos.contains(&r.de) && c.nodos.contains(&r.a));
    }
    let tipos: BTreeSet<_> = c.relaciones.iter().map(|r| r.tipo).collect();
    assert_eq!(tipos.len(), 4, "{tipos:?}");
}

#[test]
fn s03_r02_contiene_lo_incrustado() {
    let correlador = Entero(LIMITES, Cell::default());
    let analisis = AnalisisApk {
        incrustados: BTreeSet::from([Incrustado {
            pieza: Pieza::Base,
            ruta: "assets/x".into(),
            tipo: TipoIncrustado::Dex,
            tamano: 9,
            sha256: huella("dd"),
        }]),
        ..AnalisisApk::default()
    };
    revisar(
        &Reglas,
        &Indicadores,
        &mut Telefono::default(),
        &correlador,
        SolicitudRevision {
            apps: vec![senalada(app("a.mala", "aa"))],
            inventario: None,
            dispositivo: None,
            hoy: Fecha::desde_texto("2026-12-20").unwrap(),
            instante: None,
            analisis: BTreeMap::from([(paquete("a.mala"), Lectura::Presente(analisis))]),
            paquete: None,
        },
    )
    .unwrap();
    let dentro = Nodo::Artefacto(paquete("a.mala"), huella("dd"), TipoIncrustado::Dex);
    assert!(correlador.1.take().nodos.contains(&dentro));
}

#[test]
fn s03_r03_observada_o_deducida() {
    let mut t = Telefono::default();
    t.dia(
        20,
        vec![
            por(app("a.mala", "aa"), "a.trae", "bb"),
            app("a.otra", "aa"),
        ],
    );
    let c = t.dia(25, vec![senalada(app("a.mala", "aa")), app("a.otra", "aa")]);
    let r = c
        .relaciones
        .iter()
        .find(|r| r.tipo == TipoRelacion::Instalo)
        .unwrap();
    assert_eq!(r.fuente, FuenteRelacion::LineaBase);
    assert_eq!(r.fecha.to_string(), "2026-12-20");
    let propuesta = c.propuestas.first().unwrap();
    assert_eq!(propuesta.de.len(), 2);
    for r in &propuesta.de {
        assert_eq!(r.tipo, TipoRelacion::Firmo);
        assert_eq!(r.fecha.to_string(), "2026-12-25");
        assert!(c.relaciones.contains(r));
    }
}

#[test]
fn s03_r04_ilegible_no_une() {
    let c = una_vez(vec![senalada(app("a.mala", "aa"))]);
    assert!(instalo(&c, "a.mala").is_empty());
    assert!(c.sin_comprobar.contains(&Hueco {
        paquete: paquete("a.mala"),
        relacion: TipoRelacion::Instalo,
        detalle: None,
        motivo: Motivo::RestringidoPorSistema,
    }));
}

#[test]
fn s03_r05_recuerda_dos_iniciadores() {
    let mut t = Telefono::default();
    let b = || app("a.b", "bb");
    t.dia(1, vec![por(b(), "a.a", "aa"), app("a.a", "aa")]);
    t.dia(
        3,
        vec![por(b(), "a.c", "cc"), app("a.a", "aa"), app("a.c", "cc")],
    );
    let c = t.dia(5, vec![b(), app("a.a", "aa"), app("a.c", "cc")]);
    assert_eq!(
        instalo(&c, "a.b"),
        [
            "a.a presente otra_app 2026-12-01",
            "a.c presente otra_app 2026-12-03"
        ]
    );
}

#[test]
fn s03_r05_linea_base_anterior() {
    let mut t = Telefono::default();
    t.dia(1, vec![por(app("a.b", "bb"), "a.a", "aa")]);
    for registro in t.0.as_mut().unwrap().apps.values_mut() {
        registro.iniciadores = None;
    }
    let (informe, c) = t.con(2, vec![app("a.b", "bb")], true, LIMITES);
    assert!(instalo(&c, "a.b").is_empty());
    assert!(informe.apps[0].origen_anterior.is_some());
}

#[test]
fn s03_r06_instalador_retirado() {
    let mut t = Telefono::default();
    t.dia(
        20,
        vec![
            por(app("a.mala", "aa"), "a.trae", "bb"),
            app("a.trae", "bb"),
        ],
    );
    let c = t.dia(25, vec![senalada(app("a.mala", "aa"))]);
    assert_eq!(
        instalo(&c, "a.mala"),
        ["a.trae retirado otra_app 2026-12-20"]
    );
    // No se puede revisar lo que ya no está.
    assert!(c.propuestas.is_empty());
}

#[test]
fn s03_r06_los_dos_retirados() {
    let mut t = Telefono::default();
    t.dia(1, vec![por(app("a.b", "bb"), "a.a", "aa")]);
    t.dia(2, vec![por(app("a.b", "bb"), "a.c", "cc")]);
    let c = t.dia(3, vec![app("a.b", "bb")]);
    assert_eq!(
        instalo(&c, "a.b"),
        [
            "a.a retirado otra_app 2026-12-01",
            "a.c retirado otra_app 2026-12-02"
        ]
    );
}

#[test]
fn s03_r07_inventario_incompleto() {
    let mut t = Telefono::default();
    t.dia(20, vec![por(app("a.mala", "aa"), "a.trae", "bb")]);
    let (_, c) = t.con(25, vec![app("a.mala", "aa")], false, LIMITES);
    assert_eq!(
        instalo(&c, "a.mala"),
        ["a.trae sin_confirmar otra_app 2026-12-20"]
    );
}

#[test]
fn s03_r08_otro_con_el_mismo_nombre() {
    let mut t = Telefono::default();
    t.dia(20, vec![por(app("a.mala", "aa"), "a.trae", "bb")]);
    let c = t.dia(25, vec![senalada(app("a.mala", "aa")), app("a.trae", "ee")]);
    assert_eq!(
        instalo(&c, "a.mala"),
        ["a.trae sin_confirmar otra_app 2026-12-20"]
    );
    assert!(c.propuestas.is_empty());
    assert!(!c.cercania.contains_key(&paquete("a.trae")));
}

#[test]
fn s03_r09_certificado_nuevo_descarta() {
    let mut t = Telefono::default();
    t.dia(1, vec![por(app("a.b", "bb"), "a.a", "aa")]);
    let mut ilegible = app("a.b", "bb");
    ilegible.certificados_sha256 = Lectura::NoComprobable(Motivo::ErrorLectura);
    assert_eq!(instalo(&t.dia(2, vec![ilegible]), "a.b").len(), 1);
    assert!(instalo(&t.dia(3, vec![app("a.b", "ee")]), "a.b").is_empty());
    // Con el certificado nuevo se recuerda desde cero, aunque la persona aún no lo haya aceptado.
    t.dia(4, vec![por(app("a.b", "ee"), "a.c", "cc")]);
    assert_eq!(
        instalo(&t.dia(5, vec![app("a.b", "ee")]), "a.b"),
        ["a.c retirado otra_app 2026-12-04"]
    );
}

fn de_play(app: ObservacionApp) -> ObservacionApp {
    del_sistema(por(app, INSTALADOR_PLAY, "99"))
}

#[test]
fn s03_r10_favorable_no_une() {
    let mut t = Telefono::default();
    let c = t.dia(1, vec![de_play(app("a.b", "bb"))]);
    assert_eq!(
        instalo(&c, "a.b"),
        ["com.android.vending presente google_play 2026-12-01"]
    );
    assert!(instalo(&t.dia(2, vec![app("a.b", "bb")]), "a.b").is_empty());
    t.dia(3, vec![por(app("a.b", "bb"), "pe.tienda.verificada", "77")]);
    assert!(instalo(&t.dia(4, vec![app("a.b", "bb")]), "a.b").is_empty());
}

#[test]
fn s03_r11_instalador_del_sistema() {
    for (quien, sistema, clase, propone) in [
        ("com.android.shell", true, "instalador_de_android", false),
        (
            "com.google.android.packageinstaller",
            true,
            "instalador_de_android",
            false,
        ),
        // Cada fabricante le da su nombre.
        (
            "pe.fabricante.packageinstaller",
            true,
            "instalador_de_android",
            false,
        ),
        ("a.tienda.sin.verificar", true, "del_sistema", true),
        // Una app cualquiera no puede hacerse pasar por el instalador de Android.
        ("com.android.packageinstaller", false, "otra_app", true),
    ] {
        let mut mala = senalada(por(app("a.mala", "aa"), quien, "bb"));
        if sistema {
            mala = del_sistema(mala);
        }
        let c = una_vez(vec![mala, app(quien, "bb")]);
        assert_eq!(
            instalo(&c, "a.mala"),
            [format!("{quien} presente {clase} 2026-12-20")]
        );
        let motivo = if sistema {
            MotivoPropuesta::LaInstaloDelSistema
        } else {
            MotivoPropuesta::LaInstalo
        };
        let esperadas = [(quien, motivo)];
        assert_eq!(propuestas(&c), esperadas[..usize::from(propone)]);
    }
    let descripcion = ClaseInstalador::InstaladorDeAndroid.descripcion();
    assert!(descripcion.contains("a mano o con el instalador de Android"));
}

#[test]
fn s03_r11_no_se_propone_google_play() {
    // No se pudo leer si venía con el teléfono, o el instalador que consta es otro.
    let mut sin_leer = por(app("a.mala", "aa"), INSTALADOR_PLAY, "99");
    sin_leer.senales.fijar(
        id("app.iniciador_del_sistema"),
        Lectura::NoComprobable(Motivo::ErrorLectura),
    );
    let mut otro = de_play(app("a.mala", "aa"));
    otro.instalador = Lectura::Presente(paquete("a.otro"));
    for mala in [sin_leer, otro] {
        let c = una_vez(vec![senalada(mala), app(INSTALADOR_PLAY, "99")]);
        assert_eq!(propuestas(&c), []);
    }
    // Comprobado que no venía con el teléfono, no es Google Play.
    let falso = por(app("a.mala", "aa"), INSTALADOR_PLAY, "99");
    let c = una_vez(vec![senalada(falso), app(INSTALADOR_PLAY, "99")]);
    assert_eq!(
        propuestas(&c),
        [(INSTALADOR_PLAY, MotivoPropuesta::LaInstalo)]
    );
}

#[test]
fn s03_r12_lo_informativo_no_propone() {
    let mut leve = app("a.leve", "aa");
    leve.senales.fijar(id("camara.activo"), SI);
    let c = una_vez(vec![
        por(leve, "a.tienda", "bb"),
        app("a.otra", "aa"),
        app("a.tienda", "bb"),
    ]);
    assert_eq!(c.cercania[&paquete("a.leve")], 0, "tiene un hallazgo");
    assert_eq!(propuestas(&c), []);
}

#[test]
fn s03_r25_la_tienda_del_telefono_no_lleva_las_demas_apps() {
    let tienda = |nombre: &str, c: &str| del_sistema(por(app(nombre, c), "a.tienda", "bb"));
    let mut apps = vec![senalada(tienda("a.mala", "aa")), app("a.tienda", "bb")];
    apps.extend((0..30).map(|n| tienda(&format!("a.n{n}"), &format!("{:02x}", n + 1))));
    let minima = una_vez(apps).minima();
    let ajena = |n: &Nodo| matches!(n, Nodo::App(p) if p.texto().starts_with("a.n"));
    assert!(!minima.nodos.iter().any(ajena));
}

#[test]
fn s03_r09_rotar_la_clave_no_borra_al_instalador() {
    let mut t = Telefono::default();
    t.dia(
        20,
        vec![
            por(app("a.b", "aa"), "b.dropper", "bb"),
            app("b.dropper", "bb"),
        ],
    );
    let mut rotada = por(app("a.b", "cc"), "a.b", "cc");
    rotada.certificados_anteriores = certificados("aa");
    for dia in [21, 22] {
        let c = t.dia(dia, vec![rotada.clone()]);
        assert_eq!(
            instalo(&c, "a.b"),
            ["b.dropper retirado otra_app 2026-12-20"]
        );
    }
    // Sin el permiso de la clave anterior es otra app.
    rotada.certificados_sha256 = certificados("dd");
    let c = t.dia(23, vec![rotada]);
    assert!(instalo(&c, "a.b").is_empty());
}

#[test]
fn s03_r03_lo_que_android_ya_no_dice_no_es_de_hoy() {
    let mut t = Telefono::default();
    t.dia(
        20,
        vec![
            por(app("a.b", "aa"), "b.dropper", "bb"),
            app("b.dropper", "bb"),
        ],
    );
    let c = t.dia(20, vec![app("a.b", "aa")]);
    let de_quien = |r: &&Relacion| r.tipo == TipoRelacion::Instalo;
    let r = c.relaciones.iter().find(de_quien).unwrap();
    assert_eq!(r.fuente, FuenteRelacion::LineaBase);
}

#[test]
fn s03_r12_certificado_no_culpa() {
    let (informe, c) = Telefono::default().con(
        20,
        vec![senalada(app("a.mala", "aa")), app("a.otra", "aa")],
        true,
        LIMITES,
    );
    assert_eq!(
        propuestas(&c),
        [("a.otra", MotivoPropuesta::MismoCertificado)]
    );
    let otra = &informe.apps[1];
    assert!(otra.resultado.hallazgos.is_empty());
    assert!(otra.respaldo.is_empty());
}

#[test]
fn s03_r13_certificado_publico() {
    let publicas = vec![senalada(app("a.mala", PUBLICO)), app("a.otra", PUBLICO)];
    assert!(una_vez(publicas).propuestas.is_empty());
    let mut sistema = app("a.sistema", "aa");
    sistema.senales.fijar(id("app.app_del_sistema"), SI);
    let mut ilegible = app("a.ilegible", "aa");
    ilegible.certificados_sha256 = Lectura::NoComprobable(Motivo::ErrorLectura);
    let c = una_vez(vec![senalada(app("a.mala", "aa")), sistema, ilegible]);
    assert!(c.propuestas.is_empty());
}

#[test]
fn s03_r22_recorta_por_prioridad() {
    let relleno = |n: u8| app(&format!("a.n{n}"), &format!("{n:02x}"));
    let mut apps: Vec<_> = (0..200).map(relleno).collect();
    apps.push(senalada(por(app("z.mala", "aa"), "z.trae", "bb")));
    apps.push(app("z.trae", "bb"));
    let mut en_duda = app("z.duda", "cc");
    en_duda.senales.fijar(
        id("administrador.activo"),
        Lectura::NoComprobable(Motivo::ErrorLectura),
    );
    apps.push(en_duda);
    let pocos = LimitesGrafo {
        nodos: 12,
        ..LIMITES
    };
    let (_, c) = Telefono::default().con(20, apps, true, pocos);
    assert!(c.recortado);
    assert!(c.nodos.len() <= 12);
    assert_eq!(
        instalo(&c, "z.mala"),
        ["z.trae presente otra_app 2026-12-20"]
    );
    for nombre in ["z.mala", "z.trae", "z.duda", "a.n0"] {
        assert!(c.nodos.contains(&Nodo::App(paquete(nombre))), "{nombre}");
    }
    assert!(!c.nodos.contains(&Nodo::App(paquete("a.n150"))));
}

#[test]
fn s03_r24_ciclos_terminan() {
    let c = una_vez(vec![
        senalada(por(app("a.a", "aa"), "a.b", "bb")),
        por(app("a.b", "bb"), "a.a", "aa"),
    ]);
    let cuantas = |r: &&Relacion| r.tipo == TipoRelacion::Instalo;
    assert_eq!(c.relaciones.iter().filter(cuantas).count(), 2);
    assert_eq!(c.cercania[&paquete("a.b")], 1);
}

#[test]
fn s03_r25_informe_minimo() {
    let mut apps: Vec<_> = (0..100u8)
        .map(|n| app(&format!("a.n{n}"), &format!("{n:02x}")))
        .collect();
    let mut hermana = por(app("a.hermana", "ee"), "a.trae", "bb");
    hermana.senales.fijar(id("camara.concedido"), SI);
    apps.push(senalada(por(app("a.mala", "aa"), "a.trae", "bb")));
    apps.push(app("a.trae", "bb"));
    apps.push(hermana);
    let (informe, entero) = Telefono::default().con(20, apps, true, LIMITES);
    assert!(entero.nodos.len() > 200);
    let c = informe.correlacion;
    let apps: BTreeSet<_> = c
        .nodos
        .iter()
        .filter_map(|n| match n {
            Nodo::App(p) => Some(p.texto()),
            _ => None,
        })
        .collect();
    assert_eq!(apps, BTreeSet::from(["a.hermana", "a.mala"]));
    // De las que no tienen hallazgos solo sale la unión, no sus accesos.
    let camara = Nodo::Acceso(paquete("a.hermana"), Capacidad::Camara);
    assert!(!c.nodos.contains(&camara));
    let limpio = Telefono::default().con(20, vec![app("a.b", "bb")], true, LIMITES);
    assert!(limpio.0.correlacion.nodos.is_empty());
}

#[test]
fn s03_r26_actualizacion_no_borra_al_primero() {
    let b = || app("a.b", "bb");
    let sola = por(b(), "a.b", "bb");
    let a_mano = del_sistema(por(b(), "com.google.android.packageinstaller", "99"));
    for (actualizada, conserva) in [(sola, true), (a_mano, true), (de_play(b()), false)] {
        let mut t = Telefono::default();
        t.dia(1, vec![por(b(), "a.a", "aa")]);
        t.dia(2, vec![actualizada]);
        let c = t.dia(3, vec![b()]);
        let sigue = instalo(&c, "a.b").contains(&"a.a retirado otra_app 2026-12-01".to_owned());
        assert_eq!(sigue, conserva);
    }
    // Android no distingue instalar de actualizar.
    for clase in ClaseInstalador::TODOS {
        assert!(clase.descripcion().contains("actualizó"), "{clase:?}");
    }
}

#[test]
fn s03_r27_no_se_instala_sola() {
    let c = una_vez(vec![senalada(por(app("a.b", "bb"), "a.b", "bb"))]);
    assert!(instalo(&c, "a.b").is_empty());
    assert!(c.actualizadas_solas.contains(&paquete("a.b")));
}

#[test]
fn s03_r28_android_10_sin_instalador() {
    let mut vieja = senalada(app("a.b", "bb"));
    vieja.instalador = Lectura::Presente(paquete("a.falso"));
    vieja.iniciador = Lectura::NoComprobable(Motivo::VersionAndroid);
    let c = una_vez(vec![vieja]);
    assert!(instalo(&c, "a.b").is_empty());
    let dice =
        |h: &Hueco| h.relacion == TipoRelacion::Instalo && h.motivo == Motivo::VersionAndroid;
    assert!(c.sin_comprobar.iter().any(dice));
}

#[test]
fn legitimos_parecidos_sin_propuestas() {
    // Una tienda alternativa con veinte apps, dos de un mismo fabricante y una bajada con el navegador.
    let mut apps: Vec<_> = (0..20u8)
        .map(|n| {
            por(
                app(&format!("a.n{n}"), &format!("{n:02x}")),
                "a.tienda",
                "bb",
            )
        })
        .collect();
    apps.extend([
        app("a.tienda", "bb"),
        app("b.una", "cc"),
        app("b.otra", "cc"),
    ]);
    let a_mano = del_sistema(por(
        app("b.web", "dd"),
        "com.android.packageinstaller",
        "99",
    ));
    apps.push(a_mano);
    let (informe, c) = Telefono::default().con(20, apps, true, LIMITES);
    assert!(c.propuestas.is_empty());
    assert!(informe.correlacion.nodos.is_empty());
}

#[test]
fn evasion_instalador_nunca_visto() {
    let c = una_vez(vec![senalada(app("a.mala", "aa"))]);
    assert!(instalo(&c, "a.mala").is_empty());
}

#[test]
fn evasion_un_certificado_por_app() {
    let c = una_vez(vec![senalada(app("a.mala", "aa")), app("a.otra", "ab")]);
    assert!(c.propuestas.is_empty());
}

fn cualquier_telefono() -> impl Strategy<Value = Vec<ObservacionApp>> {
    let una = (0..6u8, 0..7u8, any::<bool>(), any::<bool>());
    prop::collection::vec(una, 1..8).prop_map(|datos| {
        let datos = datos.into_iter().enumerate();
        datos
            .map(|(i, (certificado, quien, mala, sistema))| {
                let mut a = app(&format!("a.n{i}"), &format!("{certificado:02x}"));
                if quien < 6 {
                    a = por(a, &format!("a.n{quien}"), "01");
                }
                if mala {
                    a = senalada(a);
                }
                if sistema { del_sistema(a) } else { a }
            })
            .collect()
    })
}

/// Peor caso: 2000 apps instaladas por otra, con todos los accesos y todas señaladas.
/// `cargo test --release -p correlacion --test grafo -- --ignored --nocapture`
#[test]
#[ignore = "mide tiempo y tamaño"]
#[allow(clippy::print_stdout)]
fn medir_dos_mil_apps() {
    let apps: Vec<_> = (0..2000)
        .map(|n| {
            let par = format!("{:02x}", n % 250);
            let mut a = senalada(por(
                app(&format!("a.n{n}"), &par),
                &format!("a.n{}", n / 2),
                "01",
            ));
            for &c in Capacidad::TODOS {
                a.senales.fijar(IdSenal::Capacidad(c, Nivel::Concedido), SI);
            }
            a
        })
        .collect();
    for motor in [
        LIMITES,
        LimitesGrafo {
            nodos: 20_000,
            relaciones: 40_000,
            saltos: 2,
        },
    ] {
        let inicio = std::time::Instant::now();
        let (informe, c) = Telefono::default().con(20, apps.clone(), true, motor);
        let tiempo = inicio.elapsed();
        let bytes = contrato::escribir_informe(&informe).unwrap().len();
        println!(
            "{motor:?}: {} nodos, {} uniones, recortado {}, {tiempo:?}, informe {bytes} bytes",
            c.nodos.len(),
            c.relaciones.len(),
            c.recortado
        );
    }
}

proptest! {
    #[test]
    fn s03_r23_orden_indiferente(apps in cualquier_telefono(), nodos in 1..60usize) {
        let limites = LimitesGrafo { nodos, ..LIMITES };
        let bytes = |apps| {
            let (informe, c) = Telefono::default().con(20, apps, true, limites);
            (contrato::escribir_informe(&informe).unwrap(), format!("{c:?}"))
        };
        let mut otras = apps.clone();
        otras.reverse();
        prop_assert_eq!(bytes(apps), bytes(otras));
    }

    #[test]
    fn s03_r22_nunca_pasa_los_topes(apps in cualquier_telefono(), nodos in 0..40usize, relaciones in 0..40usize) {
        let limites = LimitesGrafo { nodos, relaciones, saltos: 2 };
        let (_, c) = Telefono::default().con(20, apps, true, limites);
        prop_assert!(c.nodos.len() <= nodos && c.relaciones.len() <= relaciones);
    }

    #[test]
    fn s03_r20_no_toca_gravedad_ni_guia(apps in cualquier_telefono()) {
        let (con, _) = Telefono::default().con(20, apps.clone(), true, LIMITES);
        let nada = LimitesGrafo { nodos: 0, relaciones: 0, saltos: 0 };
        let (sin, _) = Telefono::default().con(20, apps, true, nada);
        for (a, b) in con.apps.iter().zip(&sin.apps) {
            prop_assert_eq!(&a.resultado, &b.resultado);
            for r in &a.respaldo {
                prop_assert!(r.confianza >= a.resultado.hallazgos.iter().map(|h| h.confianza).min());
            }
        }
    }
}
