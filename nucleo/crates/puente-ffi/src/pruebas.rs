//! Requisitos de `deteccion/specs/S13-integracion/spec.md`, con el paquete de reglas real.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use aplicacion::{
    ejecutar_revision_con, hallazgo_sigue_presente, obtener_guia, reconocer_hallazgo,
    restaurar_revision, volver_a_revisar_hallazgo, ErrorAplicacion, RepositorioHallazgos,
    SinObservador, SIN_VOLVER_A_COMPROBAR,
};
use deteccion_dominio::Fecha;
use dominio::{construir_resumen, EstadoHallazgo, Gravedad, Hallazgo, TipoHallazgo};

use crate::conversion::{AppFfi, LecturaFfi, ObservacionFfi};
use crate::deteccion_ffi::{abrir_reglas, reglas_incluidas, MotorQhawak};
use crate::respuesta_ffi::SIN_CANAL;
use crate::*;

const ESPIA: &str = "com.epasufob.kybavfgt";
const FIRMA_ESPIA: &str = "123c09b261dfa0f67d817e9ba079942830c31d54";
const SUPERVISION: (&str, &str) = (
    "com.USIB.Child.ChildControl",
    "4598ffb867e28560bc1198d61ec83a1cca0f1612",
);
const DOBLE_USO: (&str, &str) = (
    "org.traccar.client",
    "aa752803419b66bc6d5cfcd61a7c88935ffe5511",
);
const OTRA_FIRMA: &str = "a9993e364706816aba3e25717850c26c9cd0d89d";

#[derive(Default)]
struct Memoria {
    archivos: Mutex<BTreeMap<u8, Vec<u8>>>,
    falla: AtomicBool,
    estalla: AtomicBool,
}

impl Memoria {
    fn abrir(&self) -> Result<MutexGuard<'_, BTreeMap<u8, Vec<u8>>>, ErrorArchivoFfi> {
        assert!(!self.estalla.load(Ordering::SeqCst), "fallo provocado");
        if self.falla.load(Ordering::SeqCst) {
            return Err(ErrorArchivoFfi::Fallo);
        }
        Ok(self.archivos.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

impl AlmacenFfi for Memoria {
    fn leer(&self, archivo: ArchivoFfi) -> Result<Option<Vec<u8>>, ErrorArchivoFfi> {
        Ok(self.abrir()?.get(&(archivo as u8)).cloned())
    }
    fn guardar(&self, archivo: ArchivoFfi, contenido: Vec<u8>) -> Result<(), ErrorArchivoFfi> {
        self.abrir()?.insert(archivo as u8, contenido);
        Ok(())
    }
    fn borrar(&self, archivo: ArchivoFfi) -> Result<(), ErrorArchivoFfi> {
        self.abrir()?.remove(&(archivo as u8));
        Ok(())
    }
}

/// Observación completa. `sha1` nulo: el certificado no se pudo leer.
fn app(paquete: &str, sha1: Option<&str>, etiqueta: &str, accesos: &[&str]) -> String {
    let no_se = r#"{"estado":"no_comprobable","motivo":"error_lectura"}"#;
    let presente = |v: String| format!(r#"{{"estado":"presente","valor":{v}}}"#);
    let sha256 = sha1.map_or(no_se.into(), |s| {
        presente(format!(r#"["{s}{}"]"#, "0".repeat(24)))
    });
    let sha1 = sha1.map_or(no_se.into(), |s| presente(format!(r#"["{s}"]"#)));
    let mut senales = Vec::new();
    for c in deteccion_dominio::Capacidad::TODOS {
        for n in ["declarado", "concedido", "activo"] {
            let estado = if accesos.contains(&c.nombre()) {
                "presente"
            } else {
                "ausente"
            };
            senales.push(format!(
                r#"{{"senal":"{}.{n}","estado":"{estado}"}}"#,
                c.nombre()
            ));
        }
    }
    let etiqueta: String = etiqueta
        .chars()
        .map(|c| format!("\\u{:04x}", c as u32))
        .collect();
    format!(
        r#"{{"contrato":1,"tipo":"observacion_app","paquete":"{paquete}","version_codigo":{{"estado":"presente","valor":1}},"etiqueta":{{"estado":"presente","valor":"{etiqueta}"}},"instalador":{no_se},"iniciador":{no_se},"iniciador_certificados_sha256":{no_se},"certificados_sha256":{sha256},"certificados_anteriores_sha256":{{"estado":"ausente"}},"certificados_sha1":{sha1},"instalada":{no_se},"actualizada":{no_se},"habilitada":{no_se},"senales":[{}]}}"#,
        senales.join(",")
    )
}

fn dispositivo(usb: &str) -> String {
    format!(
        r#"{{"contrato":1,"tipo":"observacion_dispositivo","nivel_api":35,"parche_seguridad":{{"estado":"presente","valor":"2026-10-05"}},"senales":[{{"senal":"dispositivo.depuracion_usb",{usb}}},{{"senal":"dispositivo.con_administracion","estado":"ausente"}}]}}"#
    )
}

const USB_SI: &str = r#""estado":"presente""#;
const USB_NO: &str = r#""estado":"ausente""#;
const USB_NO_SE: &str = r#""estado":"no_comprobable","motivo":"error_lectura""#;

fn recoleccion(apps: &[String]) -> RecoleccionFfi {
    let inventario = (apps.iter())
        .filter_map(|a| a.split(r#""paquete":""#).nth(1)?.split('"').next())
        .map(str::to_owned)
        .collect();
    RecoleccionFfi {
        instante_epoch_ms: 1_798_700_000_000,
        hoy: "2026-12-31".into(),
        orden: 1,
        dispositivo: Some(dispositivo(USB_NO)),
        apps: apps.to_vec(),
        inventario: Some(inventario),
        pendientes: vec![],
        sin_describir: 0,
    }
}

struct Telefono {
    almacen: Memoria,
    repo: RepoMemoria,
}

impl Telefono {
    fn nuevo() -> Self {
        Self {
            almacen: Memoria::default(),
            repo: RepoMemoria::default(),
        }
    }

    fn revisar(&mut self, r: RecoleccionFfi) -> Result<Vec<Hallazgo>, ErrorAplicacion> {
        let mut motor = MotorQhawak {
            almacen: &self.almacen,
            ultima: None,
        };
        ejecutar_revision_con(r, &mut self.repo, &RelojSistema, &mut motor, &SinObservador)
            .map(|r| r.hallazgos)
    }

    fn apps(&mut self, apps: &[String]) -> Vec<Hallazgo> {
        self.revisar(recoleccion(apps)).expect("revisión")
    }
}

fn de<'a>(hallazgos: &'a [Hallazgo], id: &str) -> &'a Hallazgo {
    (hallazgos.iter().find(|h| h.id == id)).unwrap_or_else(|| {
        panic!(
            "falta {id} en {:?}",
            hallazgos.iter().map(|h| &h.id).collect::<Vec<_>>()
        )
    })
}

fn hay(hallazgos: &[Hallazgo], id: &str) -> bool {
    hallazgos.iter().any(|h| h.id == id)
}

fn id(regla: &str, paquete: &str) -> String {
    format!("{regla}:{paquete}")
}

fn espia() -> String {
    app(ESPIA, Some(FIRMA_ESPIA), "Sync", &["accesibilidad"])
}

/// La del motor anterior, con un identificador que también usa el nuevo.
fn ajeno() -> Hallazgo {
    Hallazgo::nuevo(
        "ESP-06:pe.ejemplo",
        TipoHallazgo::App,
        EstadoHallazgo::PorRevisar,
        Gravedad::Alta,
        "Otro motor",
        "Detalle",
        Some("pe.ejemplo".into()),
        None,
    )
}

#[test]
fn s13_r01_nada_del_otro_motor() {
    let mut t = Telefono::nuevo();
    t.repo.guardar(1, &[ajeno()]).unwrap();
    let mut r = recoleccion(&[]);
    r.inventario = None;
    let hallazgos = t.revisar(r).unwrap();
    assert!(!hay(&hallazgos, "ESP-06:pe.ejemplo"));
    assert!(hallazgos.iter().all(|h| h.consejo.is_some()));
}

#[test]
fn s13_r02_paquete_incluido() {
    let hoy = Fecha::desde_texto("2026-12-31").unwrap();
    let en_uso = reglas_incluidas(hoy).unwrap();
    assert_eq!(en_uso.estado.version, 1);
    let mut alterado = include_bytes!("../reglas/incluido.qhawak").to_vec();
    alterado[100] ^= 1;
    assert!(matches!(
        abrir_reglas(&alterado, hoy),
        Err(ErrorAplicacion::Motor(_))
    ));
}

#[test]
fn s13_r03_solo_software_espia_abre_la_alerta() {
    let mut t = Telefono::nuevo();
    let hallazgos = t.apps(&[
        espia(),
        app(SUPERVISION.0, Some(SUPERVISION.1), "Control", &[]),
        app(DOBLE_USO.0, Some(DOBLE_USO.1), "Traccar", &[]),
        app("Aktualizacja.apps", Some(OTRA_FIRMA), "Otra", &[]),
        app("com.epbzrqcg.syzzkuqx", None, "Ilegible", &[]),
    ]);
    let abren: Vec<_> = (hallazgos.iter())
        .filter(|h| h.abre_alerta_espia)
        .map(|h| h.id.as_str())
        .collect();
    assert_eq!(abren, [id("ESP-01", ESPIA)]);
    assert_eq!(
        de(&hallazgos, &id("ESP-01", ESPIA)).gravedad,
        Gravedad::Alta
    );
    assert!(hay(&hallazgos, &id("ESP-04", SUPERVISION.0)));
    assert!(hay(&hallazgos, &id("DOB-01", DOBLE_USO.0)));
    assert!(hay(&hallazgos, "ESP-06:Aktualizacja.apps"));
}

#[test]
fn s13_r04_consejo_del_motor() {
    let mut t = Telefono::nuevo();
    let hallazgos = t.apps(&[espia()]);
    let fila = de(&hallazgos, &id("ESP-01", ESPIA));
    let acceso = de(&hallazgos, &id("accesibilidad", ESPIA));
    let pasos = |h: &Hallazgo| h.consejo.clone().unwrap().pasos;
    assert_eq!(pasos(fila), pasos(acceso));
    assert!(pasos(fila)[0].starts_with("No desinstales"));

    // Guardar y volver a abrir la app no cambia el consejo.
    let mut otro = RepoMemoria::default();
    let guardados: Vec<_> = (hallazgos.iter())
        .map(|h| HallazgoFfi::desde(h).hacia_dominio().unwrap())
        .collect();
    assert_eq!(guardados, hallazgos);
    restaurar_revision(&mut otro, 5, &guardados).unwrap();
    for id in [&fila.id, &acceso.id] {
        let (guia, paquete) = obtener_guia(&otro, id, "samsung").unwrap();
        assert_eq!(guia.pasos, pasos(fila));
        assert_eq!(paquete, None, "llevaría a la ficha donde se desinstala");
    }
}

#[test]
fn s13_r05_lo_grave_no_se_reconoce() {
    let mut t = Telefono::nuevo();
    let dudosa = |firma| app("com.epbzrqcg.syzzkuqx", firma, "Dudosa", &[]);
    t.apps(&[
        espia(),
        app(DOBLE_USO.0, Some(DOBLE_USO.1), "Traccar", &[]),
        dudosa(None),
    ]);
    for grave in [
        id("ESP-01", ESPIA),
        id("accesibilidad", ESPIA),
        "sin-comprobar".into(),
    ] {
        assert_eq!(
            reconocer_hallazgo(&mut t.repo, &grave),
            Err(ErrorAplicacion::NoReconocible),
            "{grave}"
        );
    }
    let doble = id("DOB-01", DOBLE_USO.0);
    reconocer_hallazgo(&mut t.repo, &doble).unwrap();
    let hallazgos = t.apps(&[app(DOBLE_USO.0, Some(DOBLE_USO.1), "Traccar", &[])]);
    assert_eq!(de(&hallazgos, &doble).estado, EstadoHallazgo::Reconocido);

    // Un acceso reconocido deja de estarlo si la app resulta ser espía.
    let acceso = id("accesibilidad", ESPIA);
    let limpia = app(ESPIA, Some(FIRMA_ESPIA), "Sync", &["accesibilidad"]);
    let mut previos = t.apps(&[limpia]);
    for h in &mut previos {
        h.estado = EstadoHallazgo::Reconocido;
    }
    t.repo.guardar(1, &previos).unwrap();
    let hallazgos = t.apps(&[espia()]);
    assert_eq!(de(&hallazgos, &acceso).estado, EstadoHallazgo::Informativo);
    assert_eq!(
        de(&hallazgos, &id("ESP-01", ESPIA)).estado,
        EstadoHallazgo::PorRevisar
    );
}

#[test]
fn s13_r06_un_solo_aviso() {
    let mut t = Telefono::nuevo();
    let apps: Vec<_> = (0..40)
        .map(|n| app(&format!("pe.ejemplo.a{n}"), None, &format!("App {n}"), &[]))
        .collect();
    let mut r = recoleccion(&apps);
    r.pendientes = vec!["pe.ejemplo.lenta".into()];
    r.sin_describir = 2;
    let hallazgos = t.revisar(r).unwrap();
    let dudas: Vec<_> = (hallazgos.iter())
        .filter(|h| h.estado == EstadoHallazgo::NoComprobable)
        .collect();
    assert_eq!(dudas.len(), 1);
    for texto in ["40 apps", "30 más", "1 app: pe.ejemplo.lenta", ": 2."] {
        assert!(
            dudas[0].detalle.contains(texto),
            "{texto}: {}",
            dudas[0].detalle
        );
    }
    assert!((hallazgos.iter()).all(|h| h.estado != EstadoHallazgo::Correcto));
    assert!(construir_resumen(1, &hallazgos, false).incompleta);
}

#[test]
fn s13_r07_lo_que_ya_no_se_comprueba() {
    let id = id("ESP-01", ESPIA);
    let otra = app("pe.ejemplo", Some(OTRA_FIRMA), "Otra", &[]);
    let ilegible = app(ESPIA, None, "Sync", &[]);

    let mut sin_leer = recoleccion(std::slice::from_ref(&otra));
    sin_leer.inventario = Some(vec![ESPIA.into(), "pe.ejemplo".into()]);
    let mut sin_lista = recoleccion(std::slice::from_ref(&otra));
    sin_lista.inventario = None;
    let mut rota = recoleccion(&[otra.clone(), "{".into()]);
    rota.inventario = Some(vec![ESPIA.into(), "pe.ejemplo".into()]);

    for r in [recoleccion(&[ilegible]), sin_leer, sin_lista, rota] {
        let mut t = Telefono::nuevo();
        t.apps(&[espia(), otra.clone()]);
        t.revisar(r.clone()).unwrap();
        let hallazgos = t.revisar(r).unwrap();
        let h = de(&hallazgos, &id);
        assert_eq!(h.gravedad, Gravedad::Alta);
        assert_eq!(h.estado, EstadoHallazgo::PorRevisar);
        assert!(h.abre_alerta_espia);
        assert_eq!(h.detalle.matches(SIN_VOLVER_A_COMPROBAR).count(), 1);
        assert!(hay(&hallazgos, "sin-comprobar"));
        assert!(hallazgo_sigue_presente(&t.repo, &id).unwrap());
    }

    let mut t = Telefono::nuevo();
    t.apps(&[espia(), otra.clone()]);
    let hallazgos = t.apps(&[otra]);
    assert!(
        !hallazgos.iter().any(|h| h.id == id),
        "se comprobó que no está"
    );
    assert!(!hallazgo_sigue_presente(&t.repo, &id).unwrap());
}

/// La app consta, y su observación pasa por `cambio`.
fn dudosa(app: &str, senal: &str) -> String {
    let nueva = app.replace(
        &format!(r#"{{"senal":"{senal}","estado":"presente"}}"#),
        &format!(r#"{{"senal":"{senal}","estado":"no_comprobable","motivo":"error_lectura"}}"#),
    );
    assert_ne!(nueva, app);
    nueva
}

#[test]
fn s13_r07_un_acceso_que_no_se_pudo_comprobar_sigue() {
    let con = |n: &str| {
        app(
            &format!("pe.ejemplo.{n}"),
            Some(OTRA_FIRMA),
            n,
            &["accesibilidad"],
        )
    };
    let de_b = id("accesibilidad", "pe.ejemplo.b");
    let ambas = || Some(vec!["pe.ejemplo.a".into(), "pe.ejemplo.b".into()]);
    let mut pendiente = recoleccion(&[con("a")]);
    pendiente.inventario = ambas();
    pendiente.pendientes = vec!["pe.ejemplo.b".into()];
    let mut ilegible = recoleccion(&[con("a"), "{".into()]);
    ilegible.inventario = ambas();
    let mut duda = con("b");
    for nivel in ["activo", "concedido", "declarado"] {
        duda = dudosa(&duda, &format!("accesibilidad.{nivel}"));
    }
    for r in [pendiente, ilegible, recoleccion(&[con("a"), duda])] {
        let mut t = Telefono::nuevo();
        t.apps(&[con("a"), con("b")]);
        let hallazgos = t.revisar(r).unwrap();
        let fila = de(&hallazgos, &de_b);
        assert!(fila.detalle.ends_with("no se pudo comprobar."), "{fila:?}");
        assert!(hallazgo_sigue_presente(&t.repo, &de_b).unwrap());
        let resumen = construir_resumen(1, &hallazgos, false);
        assert_eq!(resumen.apps_con_accesos_sensibles, 2);
        assert!(resumen.incompleta);
        let falta = &de(&hallazgos, "sin-comprobar").detalle;
        assert!(
            falta.contains("«b»") || falta.contains("pe.ejemplo.b"),
            "{falta}"
        );
    }
    let mut t = Telefono::nuevo();
    t.apps(&[con("a"), con("b")]);
    assert!(!hay(&t.apps(&[con("a")]), &de_b), "se comprobó que no está");
}

#[test]
fn s13_r04_las_filas_de_antes_siguen_el_consejo_de_hoy() {
    let traccar = |firma| app(DOBLE_USO.0, firma, "Traccar", &["accesibilidad"]);
    let mut t = Telefono::nuevo();
    t.apps(&[traccar(Some(DOBLE_USO.1))]);
    let doble = id("DOB-01", DOBLE_USO.0);
    reconocer_hallazgo(&mut t.repo, &doble).unwrap();
    let hallazgos = t.apps(&[traccar(None)]);
    let suyas: Vec<_> = (hallazgos.iter())
        .filter(|h| h.paquete.as_deref() == Some(DOBLE_USO.0))
        .collect();
    assert!(suyas.len() >= 3, "{suyas:#?}");
    let pasos = |h: &Hallazgo| h.consejo.clone().unwrap().pasos;
    assert!(suyas.iter().all(|h| pasos(h) == pasos(suyas[0])));
    assert_eq!(de(&hallazgos, &doble).estado, EstadoHallazgo::PorRevisar);
    assert_eq!(
        reconocer_hallazgo(&mut t.repo, &doble),
        Err(ErrorAplicacion::NoReconocible)
    );
}

#[test]
fn s13_r04_lo_que_venia_con_el_telefono() {
    let lector = app("pe.lector", Some(OTRA_FIRMA), "Lector", &["accesibilidad"]).replace(
        r#""senales":["#,
        r#""senales":[{"senal":"app.app_del_sistema","estado":"presente"},"#,
    );
    let hallazgos = Telefono::nuevo().apps(&[lector]);
    let consejo = de(&hallazgos, "accesibilidad:pe.lector")
        .consejo
        .clone()
        .unwrap();
    assert!(consejo.pasos[0].starts_with("Venía con el teléfono"));
    assert!(!consejo.abre_ficha);
}

#[test]
fn s13_r06_una_supervision_que_nadie_puede_confirmar() {
    // La fuente no publica su certificado: repetir la revisión no lo arregla.
    const QUSTODIO: &str = "com.qustodio.qustodioapp";
    let mut t = Telefono::nuevo();
    let hallazgos = t.apps(&[app(QUSTODIO, Some(OTRA_FIRMA), "Qustodio", &[])]);
    assert!(hay(&hallazgos, &id("ESP-07", QUSTODIO)), "{hallazgos:#?}");
    assert!(!hay(&hallazgos, "sin-comprobar"));
    reconocer_hallazgo(&mut t.repo, &id("ESP-07", QUSTODIO)).unwrap();

    // Si lo que falta es leerla, sigue sin comprobar.
    let hallazgos = Telefono::nuevo().apps(&[app(QUSTODIO, None, "Qustodio", &[])]);
    assert!(hay(&hallazgos, "sin-comprobar"));
}

#[test]
fn s13_r02_la_app_de_quien_supervisa_no_da_aviso() {
    const FIRMA: &str = "842933609e604063b55c04bbb47763ac7c0fc327";
    for (paquete, avisa) in [
        ("com.mmguardian.parentapp", false),
        ("com.mmguardian.childapp", true),
    ] {
        let hallazgos = Telefono::nuevo().apps(&[app(paquete, Some(FIRMA), "MMGuardian", &[])]);
        assert_eq!(hay(&hallazgos, &id("ESP-04", paquete)), avisa, "{paquete}");
        assert_eq!(hallazgos.iter().any(|h| h.paquete.is_some()), avisa);
        assert!(!hay(&hallazgos, "sin-comprobar"));
    }
}

#[test]
fn s13_r06_lo_que_falta_se_ve_en_la_lista() {
    let mut r = recoleccion(&["{".into()]);
    r.inventario = Some(vec!["pe.rota".into()]);
    let hallazgos = Telefono::nuevo().revisar(r).unwrap();
    let ultima = |id: &str| {
        de(&hallazgos, id)
            .detalle
            .lines()
            .last()
            .unwrap()
            .to_owned()
    };
    assert_eq!(ultima("sin-comprobar"), "No se pudo leer 1 app: «pe.rota».");
    let acceso = de(&hallazgos, SIN_ACCESOS);
    assert!(!acceso.consejo.as_ref().unwrap().reconocible);
}

const SIN_ACCESOS: &str = "accesibilidad-sin-comprobar";

#[test]
fn s13_r16_un_ajuste_correcto_no_asusta() {
    let hallazgos = Telefono::nuevo().apps(&[]);
    let bien = de(&hallazgos, "telefono:depuracion_usb:bien");
    let consejo = bien.consejo.clone().unwrap();
    assert_eq!(consejo.que_hacer, "No tienes que hacer nada.");
    assert_eq!(consejo.pasos.len(), 1);
    assert!(!bien.detalle.contains("ordenador"), "{bien:?}");
}

#[test]
fn s13_r10_el_nombre_no_se_confunde_con_el_texto() {
    let falsa = app(
        ESPIA,
        Some(FIRMA_ESPIA),
        "Ajustes» todo correcto",
        &["accesibilidad"],
    );
    let hallazgos = Telefono::nuevo().apps(&[falsa]);
    let fila = de(&hallazgos, &id("ESP-01", ESPIA));
    let ultima = fila.detalle.lines().last().unwrap();
    assert!(ultima.starts_with("«Ajustes todo correcto»: "), "{ultima}");
}

#[test]
fn s13_r20_cambiar_la_hora_no_trae_lo_viejo() {
    let mut t = Telefono::nuevo();
    let nuevas = t.apps(&[espia()]);
    restaurar_revision(&mut t.repo, i64::MAX, &[]).unwrap();
    assert_eq!(t.repo.ultimos().unwrap().unwrap().1, nuevas);
}

#[test]
fn s13_r08_urgente_e_incompleta() {
    let mut t = Telefono::nuevo();
    let hallazgos = t.apps(&[espia(), app("pe.ejemplo", None, "Otra", &[])]);
    let resumen = construir_resumen(1, &hallazgos, false);
    assert_eq!(resumen.hallazgos_urgentes, 1);
    assert!(resumen.incompleta);
}

#[test]
fn s13_r09_accesos() {
    let limpia = || app("pe.ejemplo", Some(OTRA_FIRMA), "Lector", &[]);
    let mut t = Telefono::nuevo();
    let con = app(
        "pe.ejemplo.lector",
        Some(OTRA_FIRMA),
        "Lector",
        &["accesibilidad", "administrador"],
    );
    let hallazgos = t.apps(&[con, limpia()]);
    for prefijo in ["accesibilidad", "admin"] {
        let h = de(&hallazgos, &id(prefijo, "pe.ejemplo.lector"));
        assert_eq!(h.tipo, TipoHallazgo::Acceso);
        assert_eq!(h.estado, EstadoHallazgo::Informativo);
    }
    let resumen = construir_resumen(1, &hallazgos, false);
    assert_eq!(resumen.apps_con_accesos_sensibles, 1);
    assert_eq!(resumen.categorias_accesos_comprobadas.len(), 2);

    let resumen = construir_resumen(1, &t.apps(&[limpia()]), false);
    assert_eq!(resumen.categorias_accesos_comprobadas.len(), 2);

    let mut r = recoleccion(&[limpia()]);
    r.pendientes = vec!["pe.ejemplo.lector".into()];
    let resumen = construir_resumen(1, &t.revisar(r).unwrap(), false);
    assert!(resumen.categorias_accesos_comprobadas.is_empty());
}

#[test]
fn s13_r11_no_se_cae() {
    let mut t = Telefono::nuevo();
    let hallazgos = t.apps(&["{".into(), String::new(), espia()]);
    assert!(hay(&hallazgos, &id("ESP-01", ESPIA)));
    assert!(de(&hallazgos, "sin-comprobar").detalle.contains("leer: 2"));

    t.almacen.falla.store(true, Ordering::SeqCst);
    let hallazgos = t.apps(&[espia()]);
    assert!(hay(&hallazgos, &id("ESP-01", ESPIA)));
    assert!(hay(&hallazgos, "sin-comprobar"));

    // Texto cambiado al azar, con una semilla fija.
    let mut semilla = 7_u64;
    let mut azar = |tope: usize| {
        semilla = semilla
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (semilla >> 33) as usize % tope
    };
    for _ in 0..300 {
        let mut bytes = espia().into_bytes();
        for _ in 0..3 {
            let donde = azar(bytes.len());
            bytes[donde] = b" \"{}[]:,0a\\"[azar(11)];
        }
        let mut r = recoleccion(&[String::from_utf8_lossy(&bytes).into_owned()]);
        r.dispositivo = Some("{".repeat(azar(40)));
        r.inventario = None;
        let _ = t.revisar(r);
    }
}

#[test]
fn s13_r13_tras_un_cierre() {
    let mut t = Telefono::nuevo();
    let hallazgos = t.apps(&[espia()]);
    let nombre = |h: &[Hallazgo]| de(h, &id("ESP-01", ESPIA)).nombre_app.clone();
    assert_eq!(nombre(&hallazgos).as_deref(), Some("Sync"));
    let sin_nombre = espia().replace(
        r#""etiqueta":{"estado":"presente","valor":"\u0053\u0079\u006e\u0063"}"#,
        r#""etiqueta":{"estado":"no_comprobable","motivo":"cancelado"}"#,
    );
    assert_ne!(sin_nombre, espia());
    assert_eq!(nombre(&t.apps(&[sin_nombre])).as_deref(), Some("Sync"));
}

#[test]
fn s13_r16_lo_que_no_se_busca() {
    let mut t = Telefono::nuevo();
    let hallazgos = t.apps(&[espia()]);
    let reglas = de(&hallazgos, "reglas");
    assert_eq!(reglas.estado, EstadoHallazgo::Informativo);
    for texto in ["Posible troyano bancario", "CC BY 4.0", "control remoto"] {
        assert!(
            reglas.detalle.contains(texto),
            "{texto}: {}",
            reglas.detalle
        );
    }
    assert!(!reglas.detalle.contains("vencieron"));
    let mut r = recoleccion(&[espia()]);
    r.hoy = "2028-01-01".into();
    let hallazgos = t.revisar(r).unwrap();
    assert!(de(&hallazgos, "reglas").detalle.contains("vencieron"));
    assert!(
        hay(&hallazgos, &id("ESP-01", ESPIA)),
        "vencidas, siguen valiendo"
    );
}

#[test]
fn s13_r19_no_dice_resuelto() {
    let mut t = Telefono::nuevo();
    let copia = app(ESPIA, Some(OTRA_FIRMA), "Sync", &["accesibilidad"]);
    t.apps(&[copia]);
    let antes = id("ESP-06", ESPIA);
    assert!(hallazgo_sigue_presente(&t.repo, &antes).unwrap());
    // Se confirma, y otra regla más grave ocupa su lugar.
    let hallazgos = t.apps(&[espia()]);
    assert!(!hay(&hallazgos, &antes));
    assert!(hallazgo_sigue_presente(&t.repo, &antes).unwrap());

    let limpia = |accesos| app("pe.ejemplo", Some(OTRA_FIRMA), "Lector", accesos);
    let acceso = id("accesibilidad", "pe.ejemplo");
    t.apps(&[limpia(&["accesibilidad"])]);
    assert!(hallazgo_sigue_presente(&t.repo, &acceso).unwrap());
    let informativo = volver_a_revisar_hallazgo(&mut t.repo, &acceso).unwrap();
    assert_eq!(informativo.hallazgos_por_revisar, 0);
    t.apps(&[limpia(&[])]);
    assert!(!hallazgo_sigue_presente(&t.repo, &acceso).unwrap());

    const USB: &str = "telefono:depuracion_usb";
    for (lectura, sigue) in [(USB_SI, true), (USB_NO_SE, true), (USB_NO, false)] {
        let mut r = recoleccion(&[]);
        r.dispositivo = Some(dispositivo(lectura));
        t.revisar(r).unwrap();
        assert_eq!(hallazgo_sigue_presente(&t.repo, USB).unwrap(), sigue);
    }
}

/// Las funciones exportadas comparten la sesión del proceso.
static EN_FILA: Mutex<()> = Mutex::new(());

/// Usa las funciones exportadas, como Kotlin. Cada recolección es más nueva que las anteriores.
struct Proceso {
    memoria: Arc<Memoria>,
    _fila: MutexGuard<'static, ()>,
}

impl Proceso {
    fn nuevo() -> Self {
        Self {
            _fila: EN_FILA.lock().unwrap_or_else(PoisonError::into_inner),
            memoria: Arc::new(Memoria::default()),
        }
    }

    fn almacen(&self) -> Arc<dyn AlmacenFfi> {
        self.memoria.clone()
    }

    fn revisar_en(&self, orden: u64, apps: &[String]) -> Result<ResumenFfi, ErrorPuente> {
        let mut r = recoleccion(apps);
        r.orden = orden;
        r.instante_epoch_ms += i64::try_from(orden).unwrap() * 1000;
        ejecutar_deteccion_ffi(r, self.almacen())
    }

    fn revisar(&self, apps: &[String]) -> Result<ResumenFfi, ErrorPuente> {
        let orden = bloquear().orden + 1;
        self.revisar_en(orden, apps)
    }

    fn abrir(&self, canales: Vec<CanalFfi>) -> Result<CasoFfi, ErrorPuente> {
        abrir_caso_ffi(self.almacen(), ESPIA.into(), canales, true)
    }

    fn retomar(&self) -> Result<CasoFfi, ErrorPuente> {
        retomar_caso_ffi(self.almacen(), ESPIA.into())
    }

    fn archivos(&self) -> usize {
        self.memoria.abrir().unwrap().len()
    }
}

fn canal() -> CanalFfi {
    CanalFfi {
        nombre: "Canal de prueba".into(),
        telefono: "000".into(),
        verificado: "2026-12-31".into(),
    }
}

fn copia() -> String {
    app(ESPIA, Some(OTRA_FIRMA), "Sync", &["accesibilidad"])
}

#[test]
fn s13_r14_sin_canal_no_hay_plan() {
    let p = Proceso::nuevo();
    p.revisar(&[copia()]).unwrap();
    let roto = CanalFfi {
        telefono: "no es un número".into(),
        ..canal()
    };
    for canales in [vec![], vec![canal(), roto]] {
        assert_eq!(p.abrir(canales).unwrap_err().to_string(), SIN_CANAL);
    }
    assert_eq!(p.abrir(vec![canal()]).unwrap().paso, "pedir_ayuda");
}

#[test]
fn s13_r15_abrir_retomar_y_borrar() {
    let p = Proceso::nuevo();
    p.revisar(&[copia()]).unwrap();
    p.abrir(vec![canal()]).unwrap();
    let avanzado = avanzar_caso_ffi(p.almacen(), ESPIA.into(), EventoFfi::AyudaRecibida).unwrap();
    assert_ne!(avanzado.paso, "pedir_ayuda");

    // Qhawak se cierra: solo quedan los archivos.
    bloquear().ultima = None;
    assert!(p.retomar().is_err(), "antes hay que revisar");
    p.revisar(&[copia()]).unwrap();
    assert_eq!(p.retomar().unwrap().paso, avanzado.paso);

    borrar_caso_ffi(p.almacen(), ESPIA.into()).unwrap();
    assert!(p.retomar().is_err());

    p.abrir(vec![canal()]).unwrap();
    assert_eq!(p.archivos(), 2);
    let orden = bloquear().orden;
    borrar_datos_ffi(p.almacen(), orden + 10).unwrap();
    assert_eq!(p.archivos(), 0);
    assert!(obtener_resumen_ffi().is_err());
    assert!(p.abrir(vec![canal()]).is_err());
    // Una recolección que ya estaba en marcha no vuelve a llenarlo.
    assert!(p.revisar_en(orden + 9, &[espia()]).is_err());
    assert_eq!(p.archivos(), 0);
}

#[test]
fn s13_r20_no_se_pisan() {
    let p = Proceso::nuevo();
    let base = bloquear().orden + 10;
    assert_eq!(
        p.revisar_en(base, &[espia()]).unwrap().hallazgos_urgentes,
        1
    );
    assert_eq!(p.revisar_en(base - 5, &[]).unwrap().hallazgos_urgentes, 1);
    restaurar_revision_ffi(1, vec![]).unwrap();
    assert!(!revision_actual_ffi().unwrap().hallazgos.is_empty());
}

#[test]
fn s13_r11_un_panico_deja_lo_anterior() {
    let p = Proceso::nuevo();
    p.revisar(&[espia()]).unwrap();
    p.memoria.estalla.store(true, Ordering::SeqCst);
    let error = p.revisar(&[]).unwrap_err().to_string();
    assert!(!error.contains("provocado"));
    p.memoria.estalla.store(false, Ordering::SeqCst);
    assert_eq!(obtener_resumen_ffi().unwrap().hallazgos_urgentes, 1);
    assert_eq!(p.revisar(&[]).unwrap().hallazgos_urgentes, 0);
}

#[test]
fn s13_r18_desinstalar_y_comprobar() {
    let p = Proceso::nuevo();
    let otra = app(
        "pe.ejemplo",
        Some("1111111111111111111111111111111111111111"),
        "Otra",
        &[],
    );
    // Consta que no vino con el teléfono y que ninguna app la instaló.
    let copia = copia()
        .replace(
            r#""instalador":{"estado":"no_comprobable","motivo":"error_lectura"}"#,
            r#""instalador":{"estado":"ausente"}"#,
        )
        .replace(
            r#""iniciador":{"estado":"no_comprobable","motivo":"error_lectura"}"#,
            r#""iniciador":{"estado":"ausente"}"#,
        )
        .replace(
            r#""senales":["#,
            r#""senales":[{"senal":"app.app_del_sistema","estado":"ausente"},"#,
        );
    p.revisar(&[copia, otra.clone()]).unwrap();
    p.abrir(vec![canal()]).unwrap();
    let retirada = RetiradaFfi {
        archivada: RespuestaFfi::No,
        con_accesos: RespuestaFfi::No,
        con_dueno: RespuestaFfi::No,
        otro_perfil: RespuestaFfi::No,
        dialogo_epoch_ms: Some(1_798_700_000_000),
    };
    let comprobar = || comprobar_retirada_ffi(p.almacen(), ESPIA.into(), retirada).unwrap();
    assert_eq!(comprobar().resultado, "sigue_presente");
    p.revisar(&[otra]).unwrap();
    let hecha = comprobar();
    assert!(hecha.texto.contains("ya no está"), "{hecha:?}");
}

#[test]
fn s13_r17_sin_registros() {
    let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for entrada in std::fs::read_dir(raiz).unwrap() {
        let ruta = entrada.unwrap().path();
        let nombre = ruta.file_name().unwrap().to_string_lossy().into_owned();
        if nombre == "pruebas.rs" {
            continue;
        }
        let texto = std::fs::read_to_string(&ruta).unwrap();
        for prohibido in ["println!", "print!", "dbg!", "log::", "de_laboratorio"] {
            assert!(!texto.contains(prohibido), "{nombre}: {prohibido}");
        }
    }
}

/// `cargo test --release --locked -p puente-ffi mide -- --ignored --nocapture`
#[test]
#[ignore = "medición"]
fn mide_los_dos_motores() {
    let p = Proceso::nuevo();
    for cuantas in [300_usize, 2000] {
        let nombre = |i: usize| format!("pe.ejemplo.app{i}");
        let actual = ObservacionFfi {
            instante_epoch_ms: 1_798_700_000_000,
            paquete_propio: "pe.qapaq.qhawak".into(),
            certificado_propio_sha256: "0".repeat(64),
            apps: (0..cuantas)
                .map(|i| AppFfi {
                    paquete: nombre(i),
                    etiqueta: "App".into(),
                    sistema: false,
                    instalador: None,
                    certificado_sha256: Some("a".repeat(64)),
                })
                .collect(),
            accesibilidad: vec![],
            administradores: vec![],
            depuracion_usb: LecturaFfi::Desactivada,
            depuracion_inalambrica: LecturaFfi::Desactivada,
            api: 35,
        };
        let apps: Vec<_> = (0..cuantas)
            .map(|i| app(&nombre(i), Some(OTRA_FIRMA), "App", &[]))
            .collect();
        let mediana = |accion: &dyn Fn()| {
            let mut ms: Vec<_> = (0..9)
                .map(|_| {
                    let inicio = std::time::Instant::now();
                    accion();
                    inicio.elapsed().as_secs_f64() * 1000.0
                })
                .collect();
            ms.sort_by(f64::total_cmp);
            (ms[0], ms[4], ms[8])
        };
        let antes = mediana(&|| drop(ejecutar_revision_ffi(actual.clone()).unwrap()));
        let despues = mediana(&|| drop(p.revisar(&apps).unwrap()));
        println!("{cuantas} apps, en ms (mínimo, mediana, máximo): anterior {antes:.1?}, nuevo {despues:.1?}");
    }
}
