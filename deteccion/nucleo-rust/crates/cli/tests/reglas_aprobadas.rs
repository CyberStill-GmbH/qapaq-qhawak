//! Las reglas de `deteccion/reglas` con los indicadores reales, de la observación al resultado.
#![allow(missing_docs, clippy::unwrap_used, clippy::panic)]

use std::collections::BTreeSet;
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
        paquete: Paquete::nuevo(paquete).unwrap(),
        version_codigo: Lectura::Presente(1),
        etiqueta: Lectura::Ausente,
        instalador: play.clone(),
        iniciador: play,
        iniciador_certificados_sha256: Lectura::Presente(BTreeSet::from([huella("e1")])),
        certificados_sha256: Lectura::Presente(BTreeSet::from([huella("e2")])),
        certificados_sha1: Lectura::Presente(BTreeSet::from([huella("e3")])),
        senales,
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
        paquete: None,
        apps: vec![app],
        inventario: None,
        dispositivo: None,
        hoy: Fecha::desde_texto("2026-12-26").unwrap(),
    };
    revisar(
        &reglas(Canal::Laboratorio),
        &indicadores(),
        &mut SinAlmacen,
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
                paquete: None,
                apps: vec![app],
                inventario: None,
                dispositivo: None,
                hoy: Fecha::desde_texto("2026-12-26").unwrap(),
            };
            let r = revisar(&reglas, &indicadores, &mut SinAlmacen, solicitud).unwrap();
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
            "ACC-01", "ACC-02", "DOB-01", "ESP-01", "ESP-02", "ESP-03", "ESP-04", "ESP-06",
            "ESP-07", "ESP-08", "TRO-01", "TRO-02"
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
            paquete: None,
            apps: vec![instalada_por(peligrosa(), ADB, ADB)],
            inventario: None,
            dispositivo: None,
            hoy: Fecha::desde_texto("2026-12-26").unwrap(),
        };
        revisar(&reglas(canal), &indicadores(), &mut SinAlmacen, solicitud).unwrap()
    };
    let r = revisar_con(Canal::Publicacion);
    let declaradas: Vec<_> = r.sin_activar.iter().map(|d| d.regla.id.texto()).collect();
    assert_eq!(
        declaradas,
        ["ACC-01", "ACC-02", "ESP-02", "ESP-08", "TRO-01", "TRO-02"]
    );
    // Esta app daría TRO-01 y ESP-02 en laboratorio.
    assert_eq!(ids(r.apps.first().unwrap()), Vec::<&str>::new());
    let texto = String::from_utf8(aplicacion::contrato::escribir_informe(&r).unwrap()).unwrap();
    assert!(texto.contains("detecciones_sin_activar"));
    assert!(texto.contains("Posible troyano bancario"));
    assert!(revisar_con(Canal::Laboratorio).sin_activar.is_empty());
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
        assert_eq!(r.resultado.gravedad(), Some(Gravedad::Media));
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
