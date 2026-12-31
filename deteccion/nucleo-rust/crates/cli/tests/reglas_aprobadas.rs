//! Las reglas de `deteccion/reglas` con los indicadores reales, de la observación al resultado.
#![allow(missing_docs, clippy::unwrap_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use aplicacion::{
    AlmacenLineaBase, ErrorAlmacen, EstadoLineaBase, InformeApp, InformeRevision,
    SolicitudRevision, revisar,
};
use dominio::*;
use firmas::compilador::{Fuentes, importar};
use firmas::{Familia, Indicadores, Tienda, Tipo};
use reglas::{Canal, ConjuntoReglas, compilador::compilar};

const SI: Valor = Lectura::Presente(());
const NO: Valor = Lectura::Ausente;
const DUDA: Valor = Lectura::NoComprobable(Motivo::ErrorLectura);
const PLAY: &str = "com.android.vending";
const ADB: &str = "com.android.shell";
const TIENDA: &str = "pe.ejemplo.tienda";

/// Los accesos que comparten ESP-02 y TRO-01, más la ausencia de icono.
const PELIGROSOS: [&str; 5] = [
    "accesibilidad.activo",
    "superposicion.declarado",
    "notificaciones.activo",
    "sms.concedido",
    "app.sin_icono_visible",
];

struct SinAlmacen;

impl AlmacenLineaBase for SinAlmacen {
    fn leer(&self) -> Result<EstadoLineaBase, ErrorAlmacen> {
        Ok(EstadoLineaBase::NoCreada)
    }
    fn guardar(&mut self, _: &LineaBase) -> Result<(), ErrorAlmacen> {
        Ok(())
    }
    fn borrar(&mut self) -> Result<(), ErrorAlmacen> {
        Ok(())
    }
}

fn deteccion() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn reglas(canal: Canal) -> ConjuntoReglas {
    let archivos: Vec<_> = std::fs::read_dir(deteccion().join("reglas"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|r| r.extension().is_some_and(|e| e == "yaml"))
        .map(|r| {
            let nombre = r.file_name().unwrap().to_str().unwrap().to_owned();
            (nombre, std::fs::read(r).unwrap())
        })
        .collect();
    compilar(
        1,
        canal,
        archivos.iter().map(|(n, b)| (n.as_str(), b.as_slice())),
    )
    .unwrap()
}

fn huella<const N: usize>(par: &str) -> Huella<N> {
    Huella::desde_hex(&par.repeat(N)).unwrap()
}

/// Los indicadores reales más una tienda inventada, porque todavía no hay ninguna aprobada.
fn indicadores() -> Indicadores {
    let leer = |ruta: &str| std::fs::read(deteccion().join("firmas").join(ruta)).unwrap();
    let reales = importar(
        1,
        Fuentes {
            espionaje: &leer("stalkerware-indicators/ioc.yaml"),
            supervision: &leer("stalkerware-indicators/watchware.yaml"),
            fuente: &leer("stalkerware-indicators/fuente.yaml"),
            reclasificacion: &leer("reclasificacion.yaml"),
            tiendas: &leer("tiendas.yaml"),
        },
    )
    .unwrap();
    let tienda = Tienda {
        paquete: Paquete::nuevo(TIENDA).unwrap(),
        certificados: BTreeSet::from([huella("d1")]),
        admite_app_del_sistema: true,
    };
    Indicadores::nuevo(
        1,
        reales.atribucion().to_owned(),
        reales.familias().to_vec(),
        vec![tienda],
    )
    .unwrap()
}

/// App sin ningún acceso, instalada desde Play, con todas las señales leídas.
fn app(paquete: &str, presentes: &[&str]) -> ObservacionApp {
    let mut senales = Senales::default();
    for id in IdSenal::todas().filter(|s| s.ambito() == Ambito::App && !s.es_derivada()) {
        let presente = presentes.contains(&id.nombre().as_str())
            || id == IdSenal::Rasgo(Rasgo::IniciadorDelSistema);
        senales.fijar(id, if presente { SI } else { NO });
    }
    let play = Lectura::Presente(Paquete::nuevo(PLAY).unwrap());
    ObservacionApp {
        visible: Default::default(),
        paquete: Paquete::nuevo(paquete).unwrap(),
        version_codigo: Lectura::Presente(1),
        etiqueta: Lectura::Ausente,
        instalador: play.clone(),
        iniciador: play,
        certificados_anteriores: Lectura::Ausente,
        iniciador_certificados_sha256: Lectura::Presente(BTreeSet::from([huella("e1")])),
        certificados_sha256: Lectura::Presente(BTreeSet::from([huella("e2")])),
        certificados_sha1: Lectura::Presente(BTreeSet::from([huella("e3")])),
        senales,
        detalle: dominio::DetalleAccesos::default(),
        instalacion: dominio::InstalacionApp::default(),
    }
}

fn peligrosa() -> ObservacionApp {
    app("pe.ejemplo.app", &PELIGROSOS)
}

fn instalada_por(mut app: ObservacionApp, instalador: &str, iniciador: &str) -> ObservacionApp {
    app.instalador = Lectura::Presente(Paquete::nuevo(instalador).unwrap());
    app.iniciador = Lectura::Presente(Paquete::nuevo(iniciador).unwrap());
    app
}

fn fijar(app: &mut ObservacionApp, senal: &str, valor: Valor) {
    app.senales
        .fijar(IdSenal::desde_nombre(senal).unwrap(), valor);
}

fn informe(app: ObservacionApp) -> InformeRevision {
    let solicitud = SolicitudRevision {
        analisis: BTreeMap::new(),
        paquete: None,
        apps: vec![app],
        inventario: None,
        dispositivo: None,
        hoy: Fecha::desde_texto("2026-12-26").unwrap(),
        instante: None,
    };
    revisar(
        &reglas(Canal::Laboratorio),
        &indicadores(),
        &mut SinAlmacen,
        &motor::GRAFO,
        solicitud,
    )
    .unwrap()
}

fn evaluar(app: ObservacionApp) -> InformeApp {
    informe(app).apps.remove(0)
}

fn ids(informe: &InformeApp) -> Vec<&str> {
    let hallazgos = informe.resultado.hallazgos.iter();
    hallazgos.map(|h| h.regla.id.texto()).collect()
}

fn pendientes(informe: &InformeApp) -> Vec<&str> {
    let reglas = informe.resultado.sin_comprobar.iter();
    reglas.map(|r| r.regla.id.texto()).collect()
}

fn abre_p11(informe: &InformeApp) -> bool {
    let mut hallazgos = informe.resultado.hallazgos.iter();
    hallazgos.any(|h| h.clasificacion == Clasificacion::SoftwareEspia)
}

/// App con un paquete y un certificado de la familia.
fn de_familia(familia: &Familia, accesos: &[&str]) -> ObservacionApp {
    let paquete = familia.paquetes.first().unwrap();
    let mut app = app(paquete.texto(), accesos);
    app.certificados_sha1 =
        Lectura::Presente(familia.certificados.iter().take(1).copied().collect());
    app
}

fn familias(tipo: Tipo) -> Vec<Familia> {
    let mut familias = indicadores().familias().to_vec();
    familias.retain(|f| f.tipo == tipo && !f.paquetes.is_empty() && !f.certificados.is_empty());
    familias
}

#[test]
fn cada_familia_de_espionaje_confirmada_abre_p11_venga_de_donde_venga() {
    let (reglas, indicadores) = (reglas(Canal::Publicacion), indicadores());
    let familias = familias(Tipo::Espionaje);
    assert_eq!(familias.len(), 106);
    for familia in &familias {
        for paquete in &familia.paquetes {
            let mut app = de_familia(familia, &["app.app_del_sistema", "app.gestionada_por_mdm"]);
            app.paquete = paquete.clone();
            let certificado = familia.certificados.first().unwrap().to_string();
            if (paquete.texto(), certificado.as_str()) == ("org.traccar.client", DEL_AUTOR) {
                continue;
            }
            let solicitud = SolicitudRevision {
                analisis: BTreeMap::new(),
                paquete: None,
                apps: vec![app],
                inventario: None,
                dispositivo: None,
                hoy: Fecha::desde_texto("2026-12-26").unwrap(),
                instante: None,
            };
            let r = revisar(
                &reglas,
                &indicadores,
                &mut SinAlmacen,
                &motor::GRAFO,
                solicitud,
            )
            .unwrap();
            // Ser del sistema o del MDM no la descarta.
            assert_eq!(ids(r.apps.first().unwrap()), ["ESP-01"]);
        }
    }
}

#[test]
fn una_coincidencia_parcial_no_abre_p11() {
    let familia = familias(Tipo::Espionaje).remove(0);
    let mut solo_paquete = de_familia(&familia, &[]);
    solo_paquete.certificados_sha1 = Lectura::Presente(BTreeSet::from([huella("e3")]));
    let mut solo_certificado = de_familia(&familia, &[]);
    solo_certificado.paquete = Paquete::nuevo("pe.ejemplo.app").unwrap();
    for (app, esperado) in [(solo_paquete, "ESP-06"), (solo_certificado, "ESP-03")] {
        let r = evaluar(app);
        assert_eq!(ids(&r), [esperado]);
        assert!(!abre_p11(&r));
        assert_eq!(r.resultado.guia(), Some(Guia::Prudente));
    }
}

#[test]
fn un_certificado_ilegible_deja_la_revision_incompleta() {
    let familia = familias(Tipo::Espionaje).remove(0);
    let mut app = de_familia(&familia, &[]);
    app.certificados_sha1 = Lectura::NoComprobable(Motivo::ErrorLectura);
    let r = informe(app);
    assert!(r.incompleta());
    let r = r.apps.first().unwrap();
    assert_eq!(ids(r), ["ESP-06"]);
    assert_eq!(pendientes(r), ["ESP-01", "ESP-03", "ESP-07"]);
    let falta = r.resultado.sin_comprobar.first().unwrap().faltan.first();
    assert_eq!(
        falta.unwrap().senal,
        IdSenal::Identidad(Identidad::EspionajeConfirmado)
    );
}

/// `WiseMo` y `FindMyKids` figuran en las dos listas: cuentan como supervisión.
#[test]
fn la_supervision_solo_anula_el_espionaje_confirmado() {
    let supervision = familias(Tipo::Supervision);
    assert_eq!(supervision.len(), 13);
    for familia in &supervision {
        let r = evaluar(de_familia(familia, &[]));
        assert_eq!(ids(&r), ["ESP-04"]);
        assert!(!abre_p11(&r));

        // Con accesos peligrosos se mantienen los demás hallazgos.
        let peligrosa = instalada_por(de_familia(familia, &PELIGROSOS), ADB, ADB);
        let r = evaluar(peligrosa);
        assert_eq!(ids(&r), ["TRO-01", "ESP-04", "ESP-02"]);
        assert!(!abre_p11(&r));
        assert_eq!(r.resultado.guia(), Some(Guia::Prudente));
    }
    // Valen los datos de las dos listas, también los paquetes que solo publica la de espionaje.
    let compartido = "9b48840cbf93379410172b4b85989624d2b33d59";
    let find_my_kids = "2a57";
    for (paquete, certificado) in [
        ("com.wisemo.host.v10", compartido),
        ("com.wisemo.wsmguest.v18", compartido),
        ("org.findmykids.app", compartido),
        ("org.findmykids.child", compartido),
        ("org.findmykids.child", find_my_kids),
    ] {
        let mut app = app(paquete, &[]);
        let huella = supervision
            .iter()
            .flat_map(|f| f.certificados.iter().copied())
            .find(|c| c.to_string().starts_with(certificado))
            .unwrap();
        app.certificados_sha1 = Lectura::Presente(BTreeSet::from([huella]));
        assert_eq!(ids(&evaluar(app)), ["ESP-04"], "{paquete} {certificado}");
    }
    // Si el certificado no coincide, se pide confirmar sin llamarla app de espionaje.
    for paquete in ["com.wisemo.host.v10", "org.findmykids.child"] {
        let r = evaluar(app(paquete, &[]));
        assert_eq!(ids(&r), ["ESP-08"]);
        assert_eq!(r.resultado.guia(), Some(Guia::ConfirmarSiLaReconoces));
        let mut ilegible = app(paquete, &[]);
        ilegible.certificados_sha1 = Lectura::NoComprobable(Motivo::ErrorLectura);
        let r = evaluar(ilegible);
        assert_eq!(ids(&r), ["ESP-07"]);
        assert!(pendientes(&r).contains(&"ESP-04"));
    }
}

/// Lo mismo en espionaje: con el nombre no basta para P11, pero la revisión no parece completa.
#[test]
fn un_espionaje_sin_certificado_publicado_queda_pendiente() {
    let mut sin_certificado = 0;
    for familia in indicadores().familias() {
        if familia.tipo != Tipo::Espionaje || !familia.certificados.is_empty() {
            continue;
        }
        sin_certificado += 1;
        let r = evaluar(app(familia.paquetes.first().unwrap().texto(), &[]));
        assert_eq!(ids(&r), ["ESP-06"]);
        assert_eq!(pendientes(&r), ["ESP-01"]);
        assert!(!abre_p11(&r));
    }
    assert_eq!(sin_certificado, 22);
}

/// La fuente no publica su certificado: la persona recibe un hallazgo, no solo un pendiente que nunca se resuelve.
#[test]
fn una_supervision_sin_certificado_publicado_se_muestra_por_revisar() {
    let mut sin_certificado = 0;
    for familia in indicadores().familias() {
        if familia.tipo != Tipo::Supervision || !familia.certificados.is_empty() {
            continue;
        }
        sin_certificado += 1;
        let r = evaluar(app(familia.paquetes.first().unwrap().texto(), &[]));
        assert_eq!(ids(&r), ["ESP-07"]);
        assert_eq!(pendientes(&r), ["ESP-04"]);
        assert!(r.resultado.incompleto());
        assert_eq!(r.resultado.guia(), Some(Guia::PedirAyudaAntesDeDesinstalar));
    }
    assert_eq!(sin_certificado, 14);
    // Solo si está instalada: las demás apps no dejan la revisión incompleta.
    for normal in [app("pe.ejemplo.app", &[]), app("com.kaspersky.otra", &[])] {
        let r = informe(normal);
        assert!(!r.incompleta());
        let r = r.apps.first().unwrap();
        assert_eq!(r.resultado.veredicto(), Veredicto::SinCoincidencias);
    }
}

/// `adb install -i` puede declarar a Google Play. Hasta Android 10 el sistema no puede desmentirlo de ninguna app, así
/// que solo queda pendiente. Desde Android 11, que falte el iniciador se avisa.
#[test]
fn un_play_sin_confirmar_no_pasa_por_play() {
    for (iniciador, hallazgos, pendiente) in [
        (Lectura::Ausente, vec!["ACC-02"], None),
        (
            Lectura::NoComprobable(Motivo::RestringidoPorSistema),
            vec!["ACC-02"],
            None,
        ),
        (
            Lectura::NoComprobable(Motivo::VersionAndroid),
            vec![],
            Some("ACC-02"),
        ),
    ] {
        let mut app = peligrosa();
        app.iniciador = iniciador;
        let r = evaluar(app);
        assert_eq!(r.origen, Origen::NoComprobable);
        assert_eq!(ids(&r), hallazgos);
        let mut esperados = vec!["ACC-01"];
        esperados.extend(pendiente);
        esperados.extend(["ESP-02", "TRO-01"]);
        assert_eq!(pendientes(&r), esperados);
        assert!(r.resultado.incompleto());
    }
    let mut suplantada = peligrosa();
    fijar(&mut suplantada, "app.iniciador_del_sistema", NO);
    assert_eq!(ids(&evaluar(suplantada)), ["TRO-01", "ESP-02"]);
}

#[test]
fn espionaje_y_troyano_a_la_vez_dan_la_guia_prudente() {
    for (instalador, iniciador) in [
        (ADB, ADB),
        (PLAY, ADB),
        ("pe.otra.tienda", "pe.otra.tienda"),
    ] {
        let r = evaluar(instalada_por(peligrosa(), instalador, iniciador));
        assert_eq!(r.origen, Origen::Otro, "{instalador} {iniciador}");
        assert_eq!(ids(&r), ["TRO-01", "ESP-02"]);
        assert_eq!(r.resultado.guia(), Some(Guia::Prudente));
        assert!(!abre_p11(&r));
        assert!(r.resultado.hallazgos.iter().all(|h| h.experimental));
    }
}

#[test]
fn el_troyano_solo_pide_cortar_la_conexion() {
    let mut app = instalada_por(peligrosa(), ADB, ADB);
    fijar(&mut app, "app.sin_icono_visible", NO);
    let r = evaluar(app);
    assert_eq!(ids(&r), ["TRO-01"]);
    assert_eq!(r.resultado.guia(), Some(Guia::CortarConexionYLlamarAlBanco));
}

#[test]
fn el_troyano_exige_leer_los_codigos_no_solo_pedirlo() {
    let mut app = instalada_por(peligrosa(), ADB, ADB);
    for (senal, valor) in [
        ("sms.concedido", NO),
        ("notificaciones.activo", NO),
        ("sms.declarado", SI),
        ("notificaciones.declarado", SI),
        ("notificaciones.concedido", SI),
    ] {
        fijar(&mut app, senal, valor);
    }
    assert_eq!(ids(&evaluar(app)), Vec::<&str>::new());
}

#[test]
fn una_tienda_verificada_rebaja_y_una_sin_verificar_no() {
    let base = || {
        let mut app = instalada_por(peligrosa(), TIENDA, TIENDA);
        fijar(&mut app, "app.iniciador_del_sistema", NO);
        app
    };
    let mut por_certificado = base();
    por_certificado.iniciador_certificados_sha256 =
        Lectura::Presente(BTreeSet::from([huella("d1")]));
    let mut por_sistema = base();
    fijar(&mut por_sistema, "app.iniciador_del_sistema", SI);
    for app in [por_certificado.clone(), por_sistema] {
        let r = evaluar(app);
        assert_eq!(r.origen, Origen::TiendaFabricante);
        assert_eq!(ids(&r), ["ESP-02", "TRO-01"]);
        for h in &r.resultado.hallazgos {
            assert!(h.rebajado);
            assert_eq!(h.clasificacion, Clasificacion::Revisar);
            assert_eq!(h.guia, Guia::Prudente);
        }
    }

    // Solo el nombre, un certificado ajeno, un iniciador distinto o una lectura fallida no la verifican.
    let iniciador_ajeno = instalada_por(por_certificado.clone(), TIENDA, ADB);
    let mut iniciador_ilegible = por_certificado;
    iniciador_ilegible.iniciador = Lectura::NoComprobable(Motivo::VersionAndroid);
    let mut sistema_ilegible = base();
    fijar(&mut sistema_ilegible, "app.iniciador_del_sistema", DUDA);
    for app in [
        base(),
        iniciador_ajeno,
        iniciador_ilegible,
        sistema_ilegible,
    ] {
        let r = evaluar(app);
        assert_eq!(r.origen, Origen::Otro);
        assert_eq!(ids(&r), ["TRO-01", "ESP-02"]);
        assert!(r.resultado.hallazgos.iter().all(|h| !h.rebajado));
    }
}

#[test]
fn una_app_de_play_con_accesos_potentes_solo_se_informa() {
    let r = evaluar(peligrosa());
    assert_eq!(r.origen, Origen::Play);
    assert_eq!(ids(&r), ["ACC-01"]);
    assert_eq!(r.resultado.gravedad(), Some(Gravedad::Informativa));
    assert_eq!(r.resultado.guia(), Some(Guia::RevisarEnAjustes));
    assert!(!abre_p11(&r));
}

#[test]
fn sistema_y_mdm_se_excluyen_solo_si_se_comprueba() {
    for senal in ["app.app_del_sistema", "app.gestionada_por_mdm"] {
        let mut app = instalada_por(peligrosa(), ADB, ADB);
        fijar(&mut app, senal, SI);
        let r = evaluar(app.clone());
        assert_eq!(ids(&r), Vec::<&str>::new());
        assert_eq!(r.resultado.veredicto(), Veredicto::ConExclusiones);
        // Un nombre que parece del sistema no basta, y no poder comprobarlo tampoco.
        app.paquete = Paquete::nuevo("com.android.settings").unwrap();
        for valor in [NO, DUDA] {
            fijar(&mut app, senal, valor);
            assert_eq!(ids(&evaluar(app.clone())), ["TRO-01", "ESP-02"]);
        }
    }
}

/// Si falta una señal necesaria, la regla no se descarta y el informe dice cuál faltó.
#[test]
fn una_senal_que_falta_deja_la_regla_pendiente() {
    let mut sin_origen = peligrosa();
    sin_origen.instalador = Lectura::Ausente;
    sin_origen.iniciador = Lectura::NoComprobable(Motivo::VersionAndroid);
    let r = informe(sin_origen);
    assert!(r.incompleta());
    let r = r.apps.first().unwrap();
    assert_eq!(r.origen, Origen::Desconocido);
    assert_eq!(ids(r), ["ACC-02"]);
    assert_eq!(pendientes(r), ["ACC-01", "ESP-02", "TRO-01"]);
    assert_eq!(r.resultado.guia(), Some(Guia::Prudente));

    for senal in ["accesibilidad.activo", "superposicion.declarado"] {
        let mut app = instalada_por(peligrosa(), ADB, ADB);
        fijar(&mut app, senal, DUDA);
        let r = evaluar(app);
        let troyano = r
            .resultado
            .sin_comprobar
            .iter()
            .find(|p| p.regla.id.texto() == "TRO-01")
            .unwrap();
        let faltan: Vec<_> = troyano.faltan.iter().map(|f| f.senal.nombre()).collect();
        assert_eq!(faltan, [senal]);
        assert!(r.resultado.incompleto());
    }
}

#[test]
fn en_publicacion_no_hay_reglas_experimentales() {
    let de = |canal| -> Vec<String> {
        let conjunto = reglas(canal);
        let ids = conjunto.reglas().iter().map(|r| r.id.to_string());
        ids.collect()
    };
    assert_eq!(
        de(Canal::Laboratorio),
        [
            "ACC-01", "ACC-02", "ACC-03", "DIS-01", "DIS-02", "DIS-03", "DIS-04", "DOB-01",
            "ESP-01", "ESP-02", "ESP-03", "ESP-04", "ESP-06", "ESP-07", "ESP-08", "NFC-01",
            "NFC-02", "TRO-01", "TRO-02"
        ]
    );
    assert_eq!(
        de(Canal::Publicacion),
        ["DOB-01", "ESP-01", "ESP-03", "ESP-04", "ESP-06", "ESP-07"]
    );
}

/// Lo que no se busca se dice: su silencio no es un resultado limpio.
#[test]
fn publicacion_declara_las_detecciones_que_no_aplica() {
    let revisar_con = |canal| {
        let solicitud = SolicitudRevision {
            analisis: BTreeMap::new(),
            paquete: None,
            apps: vec![instalada_por(peligrosa(), ADB, ADB)],
            inventario: None,
            dispositivo: None,
            hoy: Fecha::desde_texto("2026-12-26").unwrap(),
            instante: None,
        };
        revisar(
            &reglas(canal),
            &indicadores(),
            &mut SinAlmacen,
            &motor::GRAFO,
            solicitud,
        )
        .unwrap()
    };
    let r = revisar_con(Canal::Publicacion);
    let declaradas: Vec<_> = r.sin_activar.iter().map(|d| d.regla.id.texto()).collect();
    assert_eq!(
        declaradas,
        [
            "ACC-01", "ACC-02", "ACC-03", "DIS-01", "DIS-02", "DIS-03", "DIS-04", "ESP-02",
            "ESP-08", "NFC-01", "NFC-02", "SUP-01", "TRO-01", "TRO-02"
        ]
    );
    // Esta app daría TRO-01 y ESP-02 en laboratorio.
    assert_eq!(ids(r.apps.first().unwrap()), Vec::<&str>::new());
    let texto = String::from_utf8(aplicacion::contrato::escribir_informe(&r).unwrap()).unwrap();
    assert!(texto.contains("detecciones_sin_activar"));
    assert!(texto.contains("Posible troyano bancario"));
    // En laboratorio solo falta la que espera una lista aprobada.
    let r = revisar_con(Canal::Laboratorio);
    let declaradas: Vec<_> = r.sin_activar.iter().map(|d| d.regla.id.texto()).collect();
    assert_eq!(declaradas, ["SUP-01"]);
}

#[test]
fn ningun_texto_afirma_un_robo_ni_garantiza_seguridad() {
    for regla in reglas(Canal::Laboratorio).reglas() {
        let rebaja = regla.tienda_verificada.iter();
        let textos = [regla.titulo.as_str(), &regla.explicacion]
            .into_iter()
            .chain(rebaja.flat_map(|r| [r.titulo.as_str(), &r.explicacion]));
        for texto in textos.map(str::to_lowercase) {
            for prohibido in [
                "robó",
                "te robaron",
                "es segura.",
                "está limpio",
                "es malware",
            ] {
                let negado = "no garantiza que sea segura";
                assert!(!texto.replace(negado, "").contains(prohibido), "{texto}");
            }
        }
        if regla.clasificacion == Clasificacion::TroyanoBancario {
            assert!(regla.titulo.starts_with("Posible"));
        }
    }
}

/// Certificado del autor de Traccar. Ver `firmas/reclasificacion.yaml`.
const DEL_AUTOR: &str = "aa752803419b66bc6d5cfcd61a7c88935ffe5511";

/// Una app con cada uno de los certificados de la familia de espionaje que tiene ese paquete.
fn con_cada_certificado(paquete: &str) -> Vec<ObservacionApp> {
    let indicadores = indicadores();
    let familia = indicadores
        .familias()
        .iter()
        .find(|f| f.tipo == Tipo::Espionaje && f.paquetes.iter().any(|p| p.texto() == paquete))
        .unwrap();
    assert!(!familia.certificados.is_empty(), "{paquete}");
    let certificados = familia.certificados.iter();
    certificados
        .map(|c| con_certificado(paquete, &c.to_string()))
        .collect()
}

fn con_certificado(paquete: &str, certificado: &str) -> ObservacionApp {
    let mut app = app(paquete, &[]);
    let certificado = Huella::desde_hex(certificado).unwrap();
    app.certificados_sha1 = Lectura::Presente(BTreeSet::from([certificado]));
    app
}

#[test]
fn traccar_del_autor_es_doble_uso_y_solo_anula_esp_01() {
    let traccar = con_certificado("org.traccar.client", DEL_AUTOR);
    let r = evaluar(traccar.clone());
    assert_eq!(ids(&r), ["DOB-01"]);
    assert!(!abre_p11(&r));
    assert!(!r.resultado.incompleto());
    assert_eq!(r.resultado.guia(), Some(Guia::ConfirmarSiLaReconoces));

    let mut peligrosa = instalada_por(traccar.clone(), ADB, ADB);
    for senal in PELIGROSOS {
        fijar(&mut peligrosa, senal, SI);
    }
    let r = evaluar(peligrosa);
    assert_eq!(ids(&r), ["TRO-01", "ESP-02", "DOB-01"]);
    assert_eq!(r.resultado.guia(), Some(Guia::Prudente));

    // Con una firma que nadie conoce no se confirma. Con una ilegible, tampoco, y queda pendiente.
    let mut ajena = traccar.clone();
    ajena.certificados_sha1 = Lectura::Presente(BTreeSet::from([huella("e3")]));
    let r = evaluar(ajena);
    assert_eq!(ids(&r), ["ESP-08"]);
    assert!(!abre_p11(&r));
    assert_eq!(r.resultado.guia(), Some(Guia::ConfirmarSiLaReconoces));
    let mut ilegible = traccar;
    ilegible.certificados_sha1 = Lectura::NoComprobable(Motivo::ErrorLectura);
    let r = evaluar(ilegible);
    assert_eq!(ids(&r), ["ESP-07"]);
    assert!(pendientes(&r).contains(&"ESP-01") && pendientes(&r).contains(&"DOB-01"));
}

/// La variante oculta, y el mismo paquete con los otros tres certificados de la fuente.
#[test]
fn el_resto_de_traccar_sigue_como_espionaje() {
    let oculta = con_cada_certificado("org.traccar.client.hidden");
    let mut recompiladas = con_cada_certificado("org.traccar.client");
    recompiladas.retain(|a| *a != con_certificado("org.traccar.client", DEL_AUTOR));
    assert_eq!((oculta.len(), recompiladas.len()), (4, 3));
    for app in oculta.into_iter().chain(recompiladas) {
        let r = evaluar(app);
        assert_eq!(ids(&r), ["ESP-01"]);
        assert!(abre_p11(&r));
    }
}

/// Otro paquete con el certificado de Traccar no queda en silencio, ni se habla de espionaje.
#[test]
fn otra_app_del_autor_de_una_de_doble_uso_se_muestra_por_revisar() {
    let r = evaluar(con_certificado("pe.ejemplo.app", DEL_AUTOR));
    assert_eq!(ids(&r), ["ESP-07"]);
    assert_eq!(r.resultado.guia(), Some(Guia::ConfirmarSiLaReconoces));
}

/// Una entrada nueva en `reclasificacion.yaml` rompe esta prueba hasta que tenga la suya.
#[test]
fn no_hay_mas_reclasificaciones_que_las_probadas() {
    let familias = familias(Tipo::DobleUso);
    let [traccar] = familias.as_slice() else {
        panic!("falta la prueba de una reclasificación");
    };
    let paquetes: Vec<_> = traccar.paquetes.iter().map(|p| p.texto()).collect();
    assert_eq!(paquetes, ["org.traccar.client"]);
    let certificados: Vec<_> = traccar.certificados.iter().map(|c| c.to_string()).collect();
    assert_eq!(certificados, [DEL_AUTOR]);
}

/// Certificado de MMGuardian. Ver `firmas/reclasificacion.yaml`.
const MMGUARDIAN: &str = "842933609e604063b55c04bbb47763ac7c0fc327";

/// En el teléfono del padre o la madre no hay nada que avisar. En el del hijo, sí.
#[test]
fn la_app_de_quien_supervisa_no_es_un_aviso_y_la_del_supervisado_si() {
    let de_quien = familias(Tipo::DeQuienSupervisa);
    let [mmguardian] = de_quien.as_slice() else {
        panic!("falta la prueba de una reclasificación");
    };
    let paquetes: Vec<_> = mmguardian.paquetes.iter().map(|p| p.texto()).collect();
    assert_eq!(paquetes, ["com.mmguardian.parentapp"]);

    let del_padre = con_certificado("com.mmguardian.parentapp", MMGUARDIAN);
    let r = evaluar(del_padre.clone());
    assert!(ids(&r).is_empty(), "{:?}", ids(&r));
    assert!(!r.resultado.incompleto());
    for paquete in ["com.mmguardian.childapp", "com.mmguardian.tabletsecurity"] {
        assert_eq!(
            ids(&evaluar(con_certificado(paquete, MMGUARDIAN))),
            ["ESP-04"]
        );
    }
    // Sirven para los dos papeles, o no consta que no: siguen avisando.
    for paquete in ["com.life360.android.safetymapd", "com.wondershare.famisafe"] {
        let certificado = familias(Tipo::Supervision)
            .iter()
            .find(|f| f.paquetes.iter().any(|p| p.texto() == paquete))
            .and_then(|f| f.certificados.first().map(ToString::to_string))
            .unwrap();
        assert_eq!(
            ids(&evaluar(con_certificado(paquete, &certificado))),
            ["ESP-04"]
        );
    }

    // No tapa lo que haga, ni vale con otra firma o sin poder leerla.
    let mut peligrosa = instalada_por(del_padre.clone(), ADB, ADB);
    for senal in PELIGROSOS {
        fijar(&mut peligrosa, senal, SI);
    }
    assert_eq!(ids(&evaluar(peligrosa)), ["TRO-01", "ESP-02"]);
    let mut ajena = del_padre.clone();
    ajena.certificados_sha1 = Lectura::Presente(BTreeSet::from([huella("e3")]));
    assert_eq!(ids(&evaluar(ajena)), ["ESP-08"]);
    let mut ilegible = del_padre;
    ilegible.certificados_sha1 = Lectura::NoComprobable(Motivo::ErrorLectura);
    let r = evaluar(ilegible);
    assert_eq!(ids(&r), ["ESP-07"]);
    assert!(pendientes(&r).contains(&"ESP-04"));
}

/// Ante la duda, siguen como espionaje.
#[test]
fn las_dudosas_siguen_abriendo_p11() {
    for paquete in [
        "mg.locations.track5",
        "com.pt.bark",
        "com.alienmanfc6.wheresmyandroid",
        "com.lsdroid.cerberus.persona2",
        "one.enix.smsforward",
    ] {
        for app in con_cada_certificado(paquete) {
            assert!(abre_p11(&evaluar(app)), "{paquete}");
        }
    }
}

#[test]
fn las_reglas_piden_la_ayuda_desde_otro_telefono() {
    for regla in reglas(Canal::Laboratorio).reglas() {
        for (i, _) in regla.explicacion.match_indices("ide ayuda") {
            let resto = regla.explicacion.get(i..).unwrap();
            assert!(
                resto.starts_with("ide ayuda a Seguridad desde otro teléfono"),
                "{resto}"
            );
        }
    }
}

/// Con tiendas aprobadas, no saber quién la instaló no quita el consejo de cortar la conexión.
#[test]
fn un_instalador_ilegible_conserva_el_consejo_de_cortar_la_conexion() {
    let mut app = instalada_por(peligrosa(), TIENDA, TIENDA);
    fijar(&mut app, "app.sin_icono_visible", NO);
    app.instalador = Lectura::NoComprobable(Motivo::ErrorLectura);
    let r = evaluar(app);
    assert_eq!(ids(&r), ["TRO-01"]);
    assert_eq!(r.resultado.guia(), Some(Guia::CortarConexionYLlamarAlBanco));
}

/// Antes de aprobar ninguna tienda: en Android 10 y anteriores no hay iniciador, así que cualquiera puede decir que
/// viene de ella. Ni siquiera con el certificado y la app del sistema a favor.
#[test]
fn en_android_10_o_anterior_una_tienda_no_rebaja_nada() {
    let mut de_tienda = instalada_por(peligrosa(), TIENDA, TIENDA);
    fijar(&mut de_tienda, "app.sin_icono_visible", NO);
    de_tienda.iniciador = Lectura::NoComprobable(Motivo::VersionAndroid);
    de_tienda.iniciador_certificados_sha256 = Lectura::Presente(BTreeSet::from([huella("d1")]));
    let mut sin_tienda = de_tienda.clone();
    sin_tienda.instalador = Lectura::Presente(Paquete::nuevo("pe.otra.tienda").unwrap());
    for app in [de_tienda, sin_tienda] {
        let r = evaluar(app);
        assert_eq!(r.origen, Origen::Otro);
        assert_eq!(ids(&r), ["TRO-01"]);
        assert_eq!(r.resultado.gravedad(), Some(Gravedad::Critica));
        assert_eq!(r.resultado.guia(), Some(Guia::CortarConexionYLlamarAlBanco));
        assert!(!r.resultado.hallazgos.iter().any(|h| h.rebajado));
    }
}

/// Lo que se ve en Android 11 a 13 de una app instalada por ADB: ni instalador ni iniciador.
#[test]
fn lo_instalado_por_adb_se_avisa_aunque_android_lo_calle() {
    let mut por_adb = peligrosa();
    por_adb.instalador = Lectura::Ausente;
    por_adb.iniciador = Lectura::NoComprobable(Motivo::RestringidoPorSistema);
    fijar(&mut por_adb, "app.iniciador_del_sistema", DUDA);
    for superposicion in [SI, NO] {
        fijar(&mut por_adb, "superposicion.declarado", superposicion);
        let r = evaluar(por_adb.clone());
        assert_eq!(ids(&r), ["ACC-02"]);
        assert!(r.resultado.incompleto() && !abre_p11(&r));
        assert_eq!(r.resultado.gravedad(), Some(Gravedad::Alta));
        assert_eq!(r.resultado.guia(), Some(Guia::Prudente));
    }
    // Una app corriente instalada igual no se avisa.
    for senal in ["notificaciones.activo", "sms.concedido"] {
        fijar(&mut por_adb, senal, NO);
    }
    assert_eq!(ids(&evaluar(por_adb.clone())), Vec::<&str>::new());
    // Y si se comprueba que viene con el sistema, tampoco.
    fijar(&mut por_adb, "notificaciones.activo", SI);
    fijar(&mut por_adb, "app.app_del_sistema", SI);
    assert_eq!(ids(&evaluar(por_adb)), Vec::<&str>::new());
}

/// Dejar de declarar la superposición ya no sirve para pasar sin aviso.
#[test]
fn tro_02_cubre_lo_que_tro_01_deja_sin_duplicarlo() {
    let mut app = instalada_por(peligrosa(), ADB, ADB);
    fijar(&mut app, "app.sin_icono_visible", NO);
    assert_eq!(ids(&evaluar(app.clone())), ["TRO-01"]);
    fijar(&mut app, "superposicion.declarado", DUDA);
    let r = evaluar(app.clone());
    assert_eq!((ids(&r), pendientes(&r)), (vec!["TRO-02"], vec!["TRO-01"]));
    fijar(&mut app, "superposicion.declarado", NO);
    for (sms, notificaciones, esperado) in [
        (SI, NO, vec!["TRO-02"]),
        (NO, SI, vec!["TRO-02"]),
        (NO, NO, vec![]),
    ] {
        fijar(&mut app, "sms.concedido", sms);
        fijar(&mut app, "notificaciones.activo", notificaciones);
        let r = evaluar(app.clone());
        assert_eq!(ids(&r), esperado);
        if let Some(h) = r.resultado.hallazgos.first() {
            assert_eq!((h.gravedad, h.guia), (Gravedad::Alta, Guia::Prudente));
            assert!(h.experimental && !abre_p11(&r));
        }
    }
    // Una tienda verificada la baja a «por revisar», como a TRO-01.
    let mut de_tienda = instalada_por(app, TIENDA, TIENDA);
    fijar(&mut de_tienda, "sms.concedido", SI);
    let r = evaluar(de_tienda);
    assert_eq!(ids(&r), ["TRO-02"]);
    assert!(r.resultado.hallazgos.iter().all(|h| h.rebajado));
    // Las dos se activan juntas: TRO-02 sola dejaría pasar a las que declaran la superposición.
    let publicadas = reglas(Canal::Publicacion);
    let activa = |id| publicadas.reglas().iter().any(|r| r.id.texto() == id);
    assert_eq!(activa("TRO-01"), activa("TRO-02"));
}

/// Accesibilidad y administración, sin leer códigos y con icono.
const CONTROL: [&str; 2] = ["accesibilidad.activo", "administrador.activo"];

fn de_control(paquete: &str) -> ObservacionApp {
    instalada_por(app(paquete, &CONTROL), ADB, ADB)
}

#[test]
fn acc_03_pregunta_por_el_control_amplio_sin_acusar() {
    let base = de_control("pe.ejemplo.app");
    let r = evaluar(base.clone());
    assert_eq!(ids(&r), ["ACC-03"]);
    let h = r.resultado.hallazgos.first().unwrap();
    assert_eq!(
        (h.clasificacion, h.gravedad, h.guia),
        (
            Clasificacion::Revisar,
            Gravedad::Media,
            Guia::ConfirmarSiLaReconoces
        )
    );
    assert!(h.experimental && !abre_p11(&r));
    let texto = format!("{} {}", h.titulo, h.explicacion).to_lowercase();
    for palabra in ["malware", "espía", "espionaje", "troyano", "malicios"] {
        assert!(!texto.contains(palabra), "{palabra}");
    }

    // Da igual que la gestione la empresa o que venga con el sistema: no hay lista que diga que alguien la reconoce.
    for senal in ["app.gestionada_por_mdm", "app.app_del_sistema"] {
        let mut app = base.clone();
        fijar(&mut app, senal, SI);
        assert_eq!(ids(&evaluar(app)), ["ACC-03"], "{senal}");
    }
    // Asistencia remota que no administra, gestión que no usa accesibilidad, y cualquiera de las dos desde Play.
    for (senal, valor) in [("administrador.activo", NO), ("accesibilidad.activo", NO)] {
        let mut app = base.clone();
        fijar(&mut app, senal, valor);
        assert_eq!(ids(&evaluar(app)), Vec::<&str>::new(), "{senal}");
    }
    let de_play = evaluar(app("pe.ejemplo.app", &CONTROL));
    assert_eq!(ids(&de_play), Vec::<&str>::new());
    assert!(!de_play.resultado.incompleto());
    // Sin poder leer una de las dos, queda pendiente.
    for senal in CONTROL {
        let mut app = base.clone();
        fijar(&mut app, senal, DUDA);
        let r = evaluar(app);
        assert_eq!(ids(&r), Vec::<&str>::new());
        assert!(pendientes(&r).contains(&"ACC-03"), "{senal}");
    }
}

#[test]
fn acc_03_queda_como_evidencia_de_las_mas_graves() {
    let administrador = IdSenal::Capacidad(Capacidad::Administrador, Nivel::Activo);
    let quitar = |senales: &[&str]| {
        let mut app = instalada_por(peligrosa(), ADB, ADB);
        fijar(&mut app, "administrador.activo", SI);
        for senal in senales {
            fijar(&mut app, senal, NO);
        }
        app
    };
    let con_tienda = |mut app: ObservacionApp| {
        app = instalada_por(app, TIENDA, TIENDA);
        app.iniciador_certificados_sha256 = Lectura::Presente(BTreeSet::from([huella("d1")]));
        app
    };
    for (app, esperado) in [
        (quitar(&["app.sin_icono_visible"]), "TRO-01"),
        (
            quitar(&["app.sin_icono_visible", "superposicion.declarado"]),
            "TRO-02",
        ),
        (quitar(&["superposicion.declarado"]), "ESP-02"),
    ] {
        let mut dudosa = app.clone();
        fijar(&mut dudosa, "app.app_del_sistema", DUDA);
        // Ni rebajada, ni con una exclusión sin comprobar, aparece dos veces.
        for app in [app.clone(), con_tienda(app), dudosa] {
            let r = evaluar(app);
            let vistos = ids(&r);
            assert!(
                vistos.contains(&esperado) && !vistos.contains(&"ACC-03"),
                "{vistos:?}"
            );
            let h = r
                .resultado
                .hallazgos
                .iter()
                .find(|h| h.regla.id.texto() == esperado);
            let h = h.unwrap();
            assert!(h.sustituye.iter().any(|id| id.texto() == "ACC-03"));
            assert!(h.causas.contains(&administrador));
        }
    }
    // Si la otra queda descartada, ACC-03 no se pierde con ella.
    let mut gestionada = quitar(&["app.sin_icono_visible"]);
    fijar(&mut gestionada, "app.gestionada_por_mdm", SI);
    assert_eq!(ids(&evaluar(gestionada)), ["ACC-03"]);
}

#[test]
fn esp_02_conserva_las_evidencias_y_la_proteccion_de_las_cuentas() {
    let mut app = instalada_por(peligrosa(), ADB, ADB);
    fijar(&mut app, "superposicion.declarado", NO);
    let paquete = app.paquete.clone();
    let informe = informe(app);
    let h = informe
        .apps
        .first()
        .unwrap()
        .resultado
        .hallazgos
        .first()
        .unwrap();
    assert_eq!(h.regla.id.texto(), "ESP-02");
    assert_eq!(h.sustituye.len(), 1);
    let causas: Vec<_> = h.causas.iter().map(|c| c.nombre()).collect();
    for senal in [
        "sms.concedido",
        "notificaciones.activo",
        "app.sin_icono_visible",
    ] {
        assert!(causas.iter().any(|c| c == senal), "{senal}");
    }
    let camino = aplicacion::clasificar(&informe, &aplicacion::Casos::new(), &paquete).unwrap();
    assert!(camino.troyano() && camino.ruta() == Ruta::PedirAyuda);
}

/// En publicación ESP-08 no está: la pregunta la hace ESP-06, sin llamarla app de espionaje.
#[test]
fn una_firma_desconocida_no_queda_en_silencio_en_publicacion() {
    let publicar = |app| {
        let solicitud = SolicitudRevision {
            analisis: BTreeMap::new(),
            paquete: None,
            apps: vec![app],
            inventario: None,
            dispositivo: None,
            hoy: Fecha::desde_texto("2026-12-26").unwrap(),
            instante: None,
        };
        let reglas = reglas(Canal::Publicacion);
        let mut r = revisar(
            &reglas,
            &indicadores(),
            &mut SinAlmacen,
            &motor::GRAFO,
            solicitud,
        )
        .unwrap();
        r.apps.remove(0)
    };
    for paquete in [
        "org.traccar.client",
        "com.wisemo.host.v10",
        "org.findmykids.child",
    ] {
        let r = publicar(app(paquete, &[]));
        assert_eq!(ids(&r), ["ESP-06"], "{paquete}");
        let h = r.resultado.hallazgos.first().unwrap();
        assert_eq!(h.gravedad, Gravedad::Informativa);
        assert_eq!(h.guia, Guia::ConfirmarSiLaReconoces);
        assert_eq!(
            h.explicacion,
            "No pudimos confirmar la identidad de esta app. ¿La reconoces?"
        );
        assert!(!h.titulo.contains("espionaje") && !abre_p11(&r));
        // En laboratorio manda ESP-08, y no se repite.
        let r = evaluar(app(paquete, &[]));
        assert_eq!(ids(&r), ["ESP-08"], "{paquete}");
    }
    // El nombre de una app de espionaje conserva su gravedad y su guía.
    let familia = familias(Tipo::Espionaje).remove(0);
    let espia = familia.paquetes.first().unwrap();
    let r = publicar(app(espia.texto(), &[]));
    assert_eq!(ids(&r), ["ESP-06"]);
    assert_eq!(r.resultado.gravedad(), Some(Gravedad::Media));
    assert_eq!(r.resultado.guia(), Some(Guia::Prudente));
}

/// Revisiones seguidas con la misma línea base, guardada como en el teléfono.
#[derive(Default)]
struct Telefono(Option<Vec<u8>>);

impl AlmacenLineaBase for Telefono {
    fn leer(&self) -> Result<EstadoLineaBase, ErrorAlmacen> {
        Ok(self.0.as_deref().map_or(EstadoLineaBase::NoCreada, |b| {
            EstadoLineaBase::Disponible(aplicacion::contrato::leer_linea_base(b).unwrap())
        }))
    }
    fn guardar(&mut self, base: &LineaBase) -> Result<(), ErrorAlmacen> {
        self.0 = Some(aplicacion::contrato::escribir_linea_base(base).unwrap());
        Ok(())
    }
    fn borrar(&mut self) -> Result<(), ErrorAlmacen> {
        self.0 = None;
        Ok(())
    }
}

impl Telefono {
    fn revisar(&mut self, dia: &str, app: ObservacionApp) -> InformeApp {
        let solicitud = SolicitudRevision {
            analisis: BTreeMap::new(),
            paquete: None,
            inventario: Some(BTreeSet::from([app.paquete.clone()])),
            apps: vec![app],
            dispositivo: None,
            hoy: Fecha::desde_texto(dia).unwrap(),
            instante: None,
        };
        let reglas = reglas(Canal::Laboratorio);
        let mut informe = revisar(&reglas, &indicadores(), self, &motor::GRAFO, solicitud).unwrap();
        informe.apps.remove(0)
    }
}

/// Lo que dice Android cuando ya no está la app que la instaló: nada, o que no puede decirlo.
fn sin_instalador(app: &ObservacionApp) -> [ObservacionApp; 3] {
    let restringido = Lectura::NoComprobable(Motivo::RestringidoPorSistema);
    [
        (Lectura::Ausente, Lectura::Ausente),
        (Lectura::Ausente, restringido.clone()),
        // El que la instaló dijo ser Google Play y ya no está para desmentirlo.
        (
            Lectura::Presente(Paquete::nuevo(PLAY).unwrap()),
            restringido,
        ),
    ]
    .map(|(instalador, iniciador)| ObservacionApp {
        instalador,
        iniciador,
        certificados_anteriores: Lectura::Ausente,
        iniciador_certificados_sha256: Lectura::NoComprobable(Motivo::InstaladorNoRegistrado),
        ..app.clone()
    })
}

#[test]
fn quitar_el_instalador_no_reduce_el_riesgo_si_se_habia_visto() {
    let con = instalada_por(peligrosa(), "pe.otra.app", "pe.otra.app");
    for sin in sin_instalador(&con) {
        let mut telefono = Telefono::default();
        let antes = telefono.revisar("2026-12-01", con.clone());
        assert_eq!(antes.origen_anterior, None);
        // Se mantiene revisión tras revisión, con la fecha en que se vio.
        for dia in ["2026-12-10", "2026-12-20"] {
            let ahora = telefono.revisar(dia, sin.clone());
            assert!(matches!(
                ahora.origen,
                Origen::Desconocido | Origen::NoComprobable
            ));
            let visto = ahora.origen_anterior.clone().unwrap();
            assert_eq!(
                (visto.origen, visto.fecha.to_string().as_str()),
                (Origen::Otro, "2026-12-01")
            );
            assert_eq!(ids(&ahora), ids(&antes));
            assert_eq!(ahora.resultado.gravedad(), Some(Gravedad::Critica));
            assert_eq!(ahora.resultado.guia(), antes.resultado.guia());
            assert!(!ahora.resultado.incompleto());
        }
        // No poder leer el certificado no demuestra que sea otra app.
        let mut ilegible = sin.clone();
        ilegible.certificados_sha256 = Lectura::NoComprobable(Motivo::ErrorLectura);
        let r = telefono.revisar("2026-12-21", ilegible);
        assert_eq!(r.resultado.gravedad(), Some(Gravedad::Critica));
        // Sin los accesos ya no hay nada que mantener.
        let mut sin_accesos = sin.clone();
        for senal in PELIGROSOS {
            fijar(&mut sin_accesos, senal, NO);
        }
        let r = telefono.revisar("2026-12-22", sin_accesos);
        assert_eq!(ids(&r), Vec::<&str>::new());
        // Si los recupera, tampoco se había olvidado. Con otro certificado es otra app, y su origen no se conoce.
        let r = telefono.revisar("2026-12-23", sin.clone());
        assert_eq!(r.resultado.gravedad(), Some(Gravedad::Critica));
        let mut otra = sin;
        otra.certificados_sha256 = Lectura::Presente(BTreeSet::from([huella("f7")]));
        let r = telefono.revisar("2026-12-24", otra);
        assert_eq!((ids(&r), &r.origen_anterior), (vec!["ACC-02"], &None));
    }
}

#[test]
fn un_origen_nunca_visto_es_alto_por_revisar_y_protege_las_cuentas() {
    for sin in sin_instalador(&peligrosa()) {
        let r = Telefono::default().revisar("2026-12-01", sin);
        assert_eq!(ids(&r), ["ACC-02"]);
        assert_eq!(r.origen_anterior, None);
        let h = r.resultado.hallazgos.first().unwrap();
        assert_eq!(
            (h.clasificacion, h.gravedad, h.guia),
            (Clasificacion::Revisar, Gravedad::Alta, Guia::Prudente)
        );
        assert_eq!(r.resultado.guia(), Some(Guia::Prudente));
        assert!(!abre_p11(&r));
        let pasos = Guia::Prudente.pasos().join(" ");
        assert!(pasos.contains("revisa tus cuentas"));
    }
}

#[test]
fn un_origen_favorable_no_se_recuerda() {
    let mut telefono = Telefono::default();
    assert_eq!(
        telefono.revisar("2026-12-01", peligrosa()).origen,
        Origen::Play
    );
    let [sin, ..] = sin_instalador(&peligrosa());
    let r = telefono.revisar("2026-12-02", sin);
    assert_eq!((ids(&r), &r.origen_anterior), (vec!["ACC-02"], &None));
}

#[test]
fn actualizar_desde_otra_tienda_cambia_lo_recordado() {
    let desde = |quien: &str| instalada_por(peligrosa(), quien, quien);
    let [sin, ..] = sin_instalador(&peligrosa());
    // De una tienda ajena a otra: sigue siendo de fuera, con la fecha nueva.
    let mut telefono = Telefono::default();
    telefono.revisar("2026-12-01", desde("pe.una.tienda"));
    let r = telefono.revisar("2026-12-05", desde("pe.otra.tienda"));
    assert_eq!((r.origen, r.origen_anterior.clone()), (Origen::Otro, None));
    assert_eq!(r.resultado.gravedad(), Some(Gravedad::Critica));
    let r = telefono.revisar("2026-12-09", sin.clone());
    assert_eq!(r.origen_anterior.unwrap().fecha.to_string(), "2026-12-05");
    assert_eq!(r.resultado.gravedad(), Some(Gravedad::Critica));

    // De Google Play a otra: cuenta la última.
    let mut telefono = Telefono::default();
    telefono.revisar("2026-12-01", desde(PLAY));
    telefono.revisar("2026-12-05", desde("pe.otra.tienda"));
    let r = telefono.revisar("2026-12-09", sin.clone());
    assert_eq!(r.resultado.gravedad(), Some(Gravedad::Critica));

    // De otra a Google Play, confirmado: ahora la entrega Google. Si después se pierde, no se da por buena.
    let mut telefono = Telefono::default();
    telefono.revisar("2026-12-01", desde("pe.otra.tienda"));
    let r = telefono.revisar("2026-12-05", desde(PLAY));
    assert_eq!((r.origen, ids(&r)), (Origen::Play, vec!["ACC-01"]));
    let r = telefono.revisar("2026-12-09", sin);
    assert_eq!((ids(&r), &r.origen_anterior), (vec!["ACC-02"], &None));
}

/// Hasta Android 10 el sistema nunca confirma a Google Play. Una app que pasó de otra tienda a Play no arrastra el origen
/// viejo, pero tampoco se da por buena: las reglas quedan sin comprobar.
#[test]
fn en_android_10_google_play_sin_confirmar_no_es_un_instalador_perdido() {
    let mut otra = instalada_por(peligrosa(), "pe.otra.tienda", "pe.otra.tienda");
    otra.iniciador = Lectura::NoComprobable(Motivo::VersionAndroid);
    let mut de_play = otra.clone();
    de_play.instalador = Lectura::Presente(Paquete::nuevo(PLAY).unwrap());
    let mut telefono = Telefono::default();
    let r = telefono.revisar("2026-12-01", otra.clone());
    assert_eq!(r.resultado.gravedad(), Some(Gravedad::Critica));
    let r = telefono.revisar("2026-12-02", de_play);
    assert_eq!((ids(&r), &r.origen_anterior), (vec![], &None));
    assert_eq!(
        r.resultado.gravedad_sin_comprobar(),
        Some(Gravedad::Critica)
    );
    // Si lo que pasa es que desaparece, sí se recuerda.
    otra.instalador = Lectura::Ausente;
    let r = telefono.revisar("2026-12-03", otra);
    assert_eq!(r.resultado.gravedad(), Some(Gravedad::Critica));
}

// --- S02 y S03 con las reglas aprobadas ---

/// Un servicio de accesibilidad autorizado y en marcha.
fn con_detalle(
    mut app: ObservacionApp,
    capacidades: &[CapacidadServicio],
    herramienta: Valor,
) -> ObservacionApp {
    let c = ConfiguracionServicio {
        capacidades: capacidades.iter().copied().collect(),
        eventos: BTreeSet::from([EventoServicio::Ventana]),
        objetivo: Lectura::Presente(Objetivo::Todas),
        herramienta,
    };
    app.detalle.accesibilidad = Lectura::Presente(DetalleAccesibilidad {
        servicios: vec![ServicioAccesibilidad {
            autorizado: SI,
            manifiesto: Lectura::Presente(c.clone()),
            enlazada: Lectura::Presente(c),
        }],
        omitidos: 0,
    });
    app
}

#[test]
fn s02_r11_herramienta_no_rebaja() {
    let de_fuera = || instalada_por(peligrosa(), ADB, ADB);
    let sin = evaluar(con_detalle(
        de_fuera(),
        &[CapacidadServicio::LeerVentana],
        NO,
    ));
    let con = evaluar(con_detalle(
        de_fuera(),
        &[CapacidadServicio::LeerVentana],
        SI,
    ));
    assert!(ids(&sin).contains(&"TRO-01"));
    assert_eq!(sin.resultado, con.resultado);
    assert_eq!(sin.respaldo, con.respaldo);
}

#[test]
fn s02_r12_control_amplio_con_cualquier_origen() {
    let control = || {
        app(
            "pe.ejemplo.app",
            &["accesibilidad.activo", "administrador.activo"],
        )
    };
    let mut en_duda = control();
    en_duda.instalador = Lectura::Ausente;
    en_duda.iniciador = Lectura::Ausente;
    for (app, acc_03) in [
        (control(), false),
        (instalada_por(control(), ADB, ADB), true),
        (en_duda, false),
    ] {
        let r = evaluar(app);
        assert_eq!(r.perfil.control_amplio, SI);
        assert_eq!(ids(&r).contains(&"ACC-03"), acc_03);
    }
}

/// Ni el detalle ni el análisis del archivo cambian una regla, sean cuales sean las señales.
#[test]
fn s02_r13_no_toca_las_reglas() {
    use proptest::prelude::*;
    let reglas = reglas(Canal::Laboratorio);
    let indicadores = indicadores();
    let observables: Vec<_> = IdSenal::todas()
        .filter(|s| s.ambito() == Ambito::App && !s.es_derivada())
        .collect();
    let valor = prop_oneof![
        Just(SI),
        Just(NO),
        Just(Lectura::NoComprobable(Motivo::ErrorLectura))
    ];
    let caso = (
        prop::collection::vec(valor, observables.len()),
        prop::sample::subsequence(CapacidadServicio::TODOS, 0..=7),
        any::<bool>(),
    );
    proptest!(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() }, |((valores, capacidades, fuera) in caso)| {
        let mut sin = app("pe.ejemplo.app", &[]);
        for (&id, valor) in observables.iter().zip(valores) {
            sin.senales.fijar(id, valor);
        }
        if fuera {
            sin = instalada_por(sin, ADB, ADB);
        }
        let con = con_detalle(sin.clone(), &capacidades, SI);
        let oculta = AnalisisApk {
            anomalias: Anomalia::TODOS.iter().copied().collect(),
            ..AnalisisApk::default()
        };
        let evaluar = |app: ObservacionApp, analisis: Option<LecturaAnalisis>| {
            let paquete = app.paquete.clone();
            let solicitud = SolicitudRevision {
                analisis: analisis.map(|a| (paquete, a)).into_iter().collect(),
                paquete: None,
                apps: vec![app],
                inventario: None,
                dispositivo: None,
                hoy: Fecha::desde_texto("2026-12-26").unwrap(),
                instante: None,
            };
            let grafo = &motor::GRAFO;
            revisar(&reglas, &indicadores, &mut SinAlmacen, grafo, solicitud).unwrap().apps.remove(0).resultado
        };
        let antes = evaluar(sin.clone(), None);
        prop_assert_eq!(&antes, &evaluar(con, Some(Lectura::Presente(oculta))));
        prop_assert_eq!(&antes, &evaluar(sin, Some(Lectura::NoComprobable(Motivo::ErrorLectura))));
    });
}

/// Una firma compartida, un origen o una duda no convierten a nadie en culpable, ni en inocente.
#[test]
fn s02_r17_ninguna_explicacion_acusa_ni_tranquiliza() {
    for h in Hipotesis::TODOS {
        let texto = h.descripcion();
        let prudente = ["Podría", "Tiene "].iter().any(|p| texto.starts_with(p));
        assert!(prudente && !texto.contains("legítima"), "{texto}");
    }
    let mut del_telefono = sin_origen();
    del_telefono
        .senales
        .fijar(IdSenal::Rasgo(Rasgo::AppDelSistema), Lectura::Presente(()));
    let r = Telefono::default().revisar("2026-12-25", del_telefono);
    assert_eq!(frase(&r), "Venía con el teléfono.");
}

const NO_SE_SABE: &str = "No se sabe quién la instaló o actualizó.";

fn sin_origen() -> ObservacionApp {
    let mut a = app("pe.ejemplo.app", &[]);
    a.instalador = Lectura::Ausente;
    a.iniciador = Lectura::NoComprobable(Motivo::RestringidoPorSistema);
    a
}

fn frase(informe: &InformeApp) -> String {
    let anterior = informe.origen_anterior.as_ref().map(|o| o.fecha);
    informe.origen.frase(informe.del_sistema, anterior)
}

#[test]
fn s02_r14_instalador_retirado() {
    let mut telefono = Telefono::default();
    telefono.revisar("2026-12-20", instalada_por(sin_origen(), ADB, ADB));
    assert_eq!(
        frase(&telefono.revisar("2026-12-25", sin_origen())),
        "Hoy no se sabe quién la instaló o actualizó. El 2026-12-20 constaba fuera de Google Play."
    );
    // s02_r14_cambio_de_certificado_olvida
    let mut otra = sin_origen();
    otra.certificados_sha256 = Lectura::Presente(BTreeSet::from([huella("77")]));
    assert_eq!(frase(&telefono.revisar("2026-12-26", otra)), NO_SE_SABE);
    // Uno favorable que se perdió no se menciona.
    let mut telefono = Telefono::default();
    telefono.revisar("2026-12-20", app("pe.ejemplo.app", &[]));
    assert_eq!(
        frase(&telefono.revisar("2026-12-25", sin_origen())),
        NO_SE_SABE
    );
}

#[test]
fn s02_r15_sin_registro_anterior() {
    let r = Telefono::default().revisar("2026-12-26", sin_origen());
    assert_eq!(frase(&r), NO_SE_SABE);
}

/// Las reglas miran si emula una tarjeta; el perfil dice además para qué.
#[test]
fn s02_r16_nfc_de_pagos() {
    let ilegible = Lectura::NoComprobable(Motivo::ErrorLectura);
    for (categorias, elegida) in [
        (Lectura::Presente(BTreeSet::from([CategoriaNfc::Pago])), SI),
        (Lectura::Presente(BTreeSet::from([CategoriaNfc::Otros])), NO),
        (ilegible, Lectura::NoComprobable(Motivo::ErrorLectura)),
    ] {
        let mut a = app("pe.ejemplo.app", &["app.emula_tarjeta_nfc"]);
        a.detalle.nfc.categorias = categorias.clone();
        a.detalle.nfc.elegida_para_pagar = elegida;
        let r = evaluar(a);
        assert_eq!(r.perfil.nfc.detalle.categorias, categorias);
        assert_eq!(r.perfil.nfc.detalle.elegida_para_pagar, elegida);
        assert!(r.perfil.nfc.emular.la_tiene());
    }
}

/// Un análisis parcial, ilegible o que falta deja el resultado y el respaldo como estaban o más altos.
#[test]
fn s01_r23_parcial_no_baja_nada() {
    let mut parcial = AnalisisApk::default();
    parcial
        .cobertura
        .motivos
        .insert(MotivoParcial::Descomprimido);
    let evaluar = |analisis: Option<LecturaAnalisis>| {
        let app = instalada_por(peligrosa(), ADB, ADB);
        let solicitud = SolicitudRevision {
            analisis: analisis
                .map(|a| (app.paquete.clone(), a))
                .into_iter()
                .collect(),
            paquete: None,
            apps: vec![app],
            inventario: None,
            dispositivo: None,
            hoy: Fecha::desde_texto("2026-12-26").unwrap(),
            instante: None,
        };
        let reglas = reglas(Canal::Laboratorio);
        let mut informe = revisar(
            &reglas,
            &indicadores(),
            &mut SinAlmacen,
            &motor::GRAFO,
            solicitud,
        )
        .unwrap();
        informe.apps.remove(0)
    };
    let sin = evaluar(None);
    assert!(!sin.resultado.hallazgos.is_empty());
    for lectura in [
        Lectura::Presente(parcial),
        Lectura::NoComprobable(Motivo::Cancelado),
        Lectura::NoComprobable(Motivo::CambioDuranteLaLectura),
    ] {
        let con = evaluar(Some(lectura));
        assert_eq!(con.resultado, sin.resultado);
        assert_eq!(con.respaldo, sin.respaldo);
    }
}

/// Toda regla aprobada tiene una explicación, y las de un tipo de identidad, la suya.
#[test]
fn s03_r14_cada_regla_tiene_su_hipotesis() {
    use Hipotesis::*;
    let causa = |senal: &str| {
        let mut h = evaluar(instalada_por(peligrosa(), ADB, ADB))
            .resultado
            .hallazgos
            .remove(0);
        h.clasificacion = Clasificacion::Revisar;
        h.causas = vec![IdSenal::desde_nombre(senal).unwrap()];
        Hipotesis::de_hallazgo(&h)
    };
    for (senal, esperadas) in [
        ("identidad.solo_certificado", vec![Espionaje]),
        ("identidad.solo_paquete", vec![Espionaje]),
        (
            "identidad.solo_paquete_no_espia",
            vec![Supervision, DobleUso],
        ),
        (
            "identidad.firma_distinta_no_espia",
            vec![Supervision, DobleUso],
        ),
        ("identidad.solo_certificado_doble_uso", vec![DobleUso]),
        ("accesibilidad.activo", vec![ControlAmplio]),
        ("app.emula_tarjeta_nfc", vec![ReleNfc]),
    ] {
        assert_eq!(causa(senal), esperadas.into_iter().collect(), "{senal}");
    }
}

#[test]
fn s02_r17_legitimas_sin_acusar() {
    use CapacidadServicio::{Captura, Gestos, LeerVentana};
    let acc = "accesibilidad.activo";
    let legitimas = [
        (
            "Lector de pantalla",
            con_detalle(app("a.lector", &[acc]), &[LeerVentana, Gestos], SI),
        ),
        (
            "Gestor de contraseñas",
            con_detalle(
                app("a.claves", &[acc, "superposicion.concedido"]),
                &[LeerVentana],
                NO,
            ),
        ),
        (
            "Asistencia remota",
            con_detalle(app("a.remota", &[acc]), &[Captura, Gestos], NO),
        ),
        (
            "Gestión de la empresa",
            app("a.mdm", &["administrador.activo", "app.sin_icono_visible"]),
        ),
        (
            "Bloqueador de llamadas",
            app(
                "a.bloqueador",
                &["llamadas.concedido", "superposicion.concedido"],
            ),
        ),
    ];
    let mut texto = String::new();
    for (nombre, observacion) in legitimas {
        let r = evaluar(observacion);
        assert!(r.resultado.hallazgos.is_empty(), "{nombre}: {:?}", ids(&r));
        texto += &format!("{nombre}\n");
        for (c, e) in &r.perfil.capacidades {
            if e.la_tiene() {
                texto += &format!("  {}\n", c.frase(e));
            }
        }
    }
    // Lo revisa una persona: cambiar una frase exige cambiar también este archivo.
    assert_eq!(texto, include_str!("datos/perfiles.txt").replace('\r', ""));
}
