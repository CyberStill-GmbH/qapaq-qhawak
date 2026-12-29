//! S09: revisión rápida y profunda, caché y último resultado válido.
#![allow(
    missing_docs,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic
)]

mod comun;

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use aplicacion::contrato::{escribir_cache, escribir_informe, leer_cache};
use aplicacion::*;
use comun::*;
use dominio::*;
use proptest::prelude::*;

const LIMITES: LimitesAnalisis = LimitesAnalisis {
    piezas: 1,
    entradas: 1,
    bloque: 1,
    descomprimido: 1,
    por_entrada: 1,
    en_memoria: 1,
    filas_dex: 1,
    incrustados: 1,
    entropia_desde: 1,
    entropia_minima: 1,
};

/// Archivos de las apps, analizador con guion y control que se corta en la consulta que se le diga.
#[derive(Default)]
struct Mundo {
    archivos: BTreeMap<Paquete, ArchivosDeApp>,
    resultados: BTreeMap<Paquete, AnalisisApk>,
    abiertas: RefCell<Vec<String>>,
    motor: u32,
    consultas: Rc<Cell<usize>>,
    /// Consultas que se responden «sigue».
    aguanta: Option<usize>,
    corte: Option<Continuar>,
    /// Consultas que aguanta cada app.
    por_app: Option<usize>,
}

struct Archivo(String);
impl FuenteApk for Archivo {
    fn tamano(&self) -> Result<u64, ErrorLectura> {
        Ok(self.0.len() as u64)
    }
    fn leer(&self, desde: u64, destino: &mut [u8]) -> Result<usize, ErrorLectura> {
        let resto = &self.0.as_bytes()[desde as usize..];
        let n = resto.len().min(destino.len());
        destino[..n].copy_from_slice(&resto[..n]);
        Ok(n)
    }
}

struct Instalada(Paquete, Option<ArchivosDeApp>);
impl AppInstalada for Instalada {
    type Identidad = ArchivosDeApp;
    type Fuente = Archivo;
    fn identidad(&self) -> Result<ArchivosDeApp, ErrorLectura> {
        self.1.clone().ok_or(ErrorLectura)
    }
    fn abrir(&self, _: &ArchivosDeApp) -> Result<Vec<Archivo>, ErrorLectura> {
        Ok(vec![Archivo(self.0.texto().to_owned())])
    }
    fn informado(&self) -> InformadoPorAndroid {
        InformadoPorAndroid::solo_paquete(self.0.clone())
    }
}

impl AppsInstaladas for Mundo {
    type App = Instalada;
    fn app(&self, paquete: &Paquete) -> Instalada {
        Instalada(paquete.clone(), self.archivos.get(paquete).cloned())
    }
}

impl AnalizadorApk for Mundo {
    fn version(&self) -> u32 {
        self.motor
    }
    fn analizar(
        &self,
        solicitud: &SolicitudAnalisis<'_>,
        _: &LimitesAnalisis,
        control: &dyn Control,
    ) -> Result<AnalisisApk, ErrorAnalisis> {
        let app = &solicitud.informado.paquete;
        self.abiertas.borrow_mut().push(app.texto().to_owned());
        let mut analisis = self.resultados.get(app).cloned().unwrap_or_default();
        // Tres bloques.
        for _ in 0..3 {
            let motivo = match control.continuar() {
                Continuar::Si => continue,
                Continuar::Cancelado => MotivoParcial::Cancelado,
                Continuar::SinTiempo => MotivoParcial::Tiempo,
            };
            analisis.cobertura.motivos.insert(motivo);
            break;
        }
        Ok(analisis)
    }
}

impl Control for Mundo {
    fn continuar(&self) -> Continuar {
        self.consultas.set(self.consultas.get() + 1);
        match (self.aguanta, self.corte) {
            (Some(n), Some(corte)) if self.consultas.get() > n => corte,
            _ => Continuar::Si,
        }
    }
}

struct Reloj(Cell<usize>);
impl Control for Reloj {
    fn continuar(&self) -> Continuar {
        if self.0.get() == 0 {
            return Continuar::SinTiempo;
        }
        self.0.set(self.0.get() - 1);
        Continuar::Si
    }
}

/// Guarda bytes, como en el teléfono.
#[derive(Default)]
struct Guardada {
    bytes: Option<Vec<u8>>,
    falla: bool,
}
impl AlmacenCache for Guardada {
    fn leer(&self) -> Result<EstadoCache, ErrorAlmacen> {
        if self.falla {
            return Err(ErrorAlmacen::Lectura);
        }
        Ok(self.bytes.as_ref().map_or(EstadoCache::NoCreada, |b| {
            leer_cache(b).map_or(EstadoCache::Danada, EstadoCache::Disponible)
        }))
    }
    fn guardar(&mut self, cache: &CacheAnalisis) -> Result<(), ErrorAlmacen> {
        self.bytes = Some(escribir_cache(cache).map_err(|_| ErrorAlmacen::Escritura)?);
        Ok(())
    }
    fn borrar(&mut self) -> Result<(), ErrorAlmacen> {
        self.bytes = None;
        Ok(())
    }
}

impl Guardada {
    fn nombres(&self) -> Vec<String> {
        let cache = leer_cache(self.bytes.as_ref().unwrap()).unwrap();
        cache.apps.keys().map(|p| p.texto().to_owned()).collect()
    }
}

/// Los archivos que corresponden a lo observado.
fn archivos(app: &ObservacionApp) -> ArchivosDeApp {
    ArchivosDeApp {
        version: *app.version_codigo.dato().unwrap_or(&1),
        actualizada: *app.instalacion.actualizada.dato().unwrap_or(&mediodia(1)),
        archivos: vec![(
            format!("/data/app/{}/base.apk", app.paquete.texto()),
            Some(10),
        )],
    }
}

fn mundo(apps: &[ObservacionApp]) -> Mundo {
    Mundo {
        archivos: apps
            .iter()
            .map(|a| (a.paquete.clone(), archivos(a)))
            .collect(),
        motor: 1,
        ..Mundo::default()
    }
}

struct Escena {
    telefono: Telefono,
    cache: Guardada,
    avances: Vec<Avance>,
    inventario_completo: bool,
    sin_leer: BTreeSet<Paquete>,
    /// Están instaladas y no llegan entre las observadas.
    sin_leidas_en_inventario: BTreeSet<Paquete>,
}

impl Escena {
    fn nueva() -> Self {
        Self {
            telefono: Telefono::nuevo(),
            cache: Guardada::default(),
            avances: Vec::new(),
            inventario_completo: true,
            sin_leer: BTreeSet::new(),
            sin_leidas_en_inventario: BTreeSet::new(),
        }
    }

    fn revisar(&mut self, dia: i64, mundo: &Mundo, apps: Vec<ObservacionApp>) -> Revision {
        self.avances.clear();
        let mut solicitud = solicitud(&format!("2026-12-{dia:02}"), Some(mediodia(dia)), apps);
        if !self.inventario_completo {
            solicitud.inventario = None;
        }
        if let Some(inventario) = &mut solicitud.inventario {
            inventario.extend(self.sin_leidas_en_inventario.iter().cloned());
        }
        let reglas = self.telefono.reglas.clone();
        let rapida = revisar_senales(
            &reglas,
            &Indicadores,
            &mut self.telefono,
            &motor::GRAFO,
            solicitud,
        );
        let por_app = mundo.por_app;
        let recursos = Recursos {
            evaluador: &reglas,
            indicadores: &Indicadores,
            correlador: &motor::GRAFO,
            analizador: mundo,
            apps: mundo,
            limites: &LIMITES,
            control: mundo,
            por_app: &move || Box::new(Reloj(Cell::new(por_app.unwrap_or(usize::MAX)))),
        };
        let avances = &mut self.avances;
        profundizar(
            rapida.unwrap(),
            self.sin_leer.clone(),
            &recursos,
            &mut self.cache,
            &mut |a| avances.push(a),
        )
    }
}

fn abiertas(mundo: &Mundo) -> Vec<String> {
    mundo.abiertas.take()
}

fn de<'a>(revision: &'a Revision, nombre: &str) -> &'a InformeApp {
    let apps = &revision.informe.apps;
    apps.iter().find(|a| a.paquete.texto() == nombre).unwrap()
}

fn salida(revision: &Revision) -> serde_json::Value {
    serde_json::from_slice(&escribir_informe(&revision.informe).unwrap()).unwrap()
}

// ---- Plan -----------------------------------------------------------------------------------------------------------

#[test]
fn s09_r01_las_senales_no_salen_de_la_cache() {
    let mut e = Escena::nueva();
    let antes = vec![app("a.b", &[])];
    let m = mundo(&antes);
    e.revisar(1, &m, antes);
    let revision = e.revisar(2, &m, vec![app("a.b", &["accesibilidad.activo"])]);
    // El archivo es el mismo y no se abre otra vez, pero el acceso nuevo se ve.
    assert_eq!(abiertas(&m), ["a.b"]);
    let visto = &de(&revision, "a.b").visto;
    assert_eq!(
        visto.permisos[&Capacidad::Accesibilidad].concedido,
        Some(true)
    );
}

/// Con una regla sin comprobar de gravedad media o mayor.
fn pendiente(nombre: &str) -> ObservacionApp {
    let mut app = sin_origen(app(nombre, &DE_TROYANO), Motivo::ErrorLectura);
    app.senales
        .fijar(senal("accesibilidad.activo"), Lectura::NoComprobable(DUDA));
    app
}

#[test]
fn s09_r02_que_apps_se_analizan() {
    let mut e = Escena::nueva();
    let fijas = || {
        vec![
            app("a.igual", &[]),
            app("a.cambia", &[]),
            troyano("a.mala", "a.x"),
            pendiente("a.duda"),
        ]
    };
    let m = mundo(&fijas());
    e.revisar(1, &m, fijas());
    assert_eq!(abiertas(&m).len(), 4);

    let mut hoy = fijas();
    hoy[1] = version(app("a.cambia", &[]), 2, 5);
    hoy.push(app("a.nueva", &[]));
    let m = mundo(&hoy);
    let informe = Telefono::nuevo().dia(6, hoy.clone());
    let cache = leer_cache(e.cache.bytes.as_ref().unwrap()).unwrap();
    let identidades: BTreeMap<_, _> = (hoy.iter())
        .map(|a| {
            (
                a.paquete.clone(),
                IdentidadApp::nueva(a, &archivos(a)).unwrap(),
            )
        })
        .collect();
    let versiones = cache.apps[&paquete("a.igual")].versiones;
    let plan = planificar(&informe, &identidades, &cache, &LIMITES, versiones);
    let orden: Vec<_> = plan.orden.iter().map(|(p, m)| (p.texto(), *m)).collect();
    let duda = informe
        .apps
        .iter()
        .find(|a| a.paquete.texto() == "a.duda")
        .unwrap();
    let gravedad = duda.resultado.gravedad_sin_comprobar().unwrap();
    assert!(duda.resultado.hallazgos.is_empty() && gravedad >= Gravedad::Media);
    assert_eq!(
        orden,
        [
            ("a.mala", MotivoProfunda::Hallazgo(Gravedad::Critica)),
            ("a.duda", MotivoProfunda::SinComprobar(gravedad)),
            ("a.nueva", MotivoProfunda::Nueva),
            ("a.cambia", MotivoProfunda::Modificada),
        ]
    );
    // Las señaladas que no cambiaron no se vuelven a abrir.
    e.revisar(6, &m, hoy.clone());
    assert_eq!(abiertas(&m), ["a.nueva", "a.cambia"]);
    // Con otras versiones, todas pierden su análisis.
    let otras = Versiones {
        motor: 9,
        ..versiones
    };
    let plan = planificar(&informe, &identidades, &cache, &LIMITES, otras);
    let ultima = plan.orden.last().unwrap();
    assert_eq!(
        (ultima.0.texto(), ultima.1),
        ("a.igual", MotivoProfunda::SinAnalisis)
    );
}

#[test]
fn s09_r02_cancelar_no_la_saca_de_la_lista() {
    let apps = || vec![app("a.a", &[]), app("a.b", &[])];
    let mut e = Escena::nueva();
    let cortado = Mundo {
        aguanta: Some(2),
        corte: Some(Continuar::Cancelado),
        ..mundo(&apps())
    };
    e.revisar(1, &cortado, apps());
    assert!(abiertas(&cortado).is_empty());
    let m = mundo(&apps());
    e.revisar(2, &m, apps());
    assert_eq!(abiertas(&m), ["a.a", "a.b"]);
    // Otras reglas.
    let lab = e.telefono.reglas.clone();
    e.telefono.reglas =
        reglas::ConjuntoReglas::nuevo(2, reglas::Canal::Laboratorio, lab.reglas().to_vec())
            .unwrap();
    e.revisar(3, &m, apps());
    assert_eq!(abiertas(&m).len(), 2);
    e.cache.bytes = Some(b"{".to_vec());
    e.revisar(4, &m, apps());
    assert_eq!(abiertas(&m).len(), 2);
}

#[test]
fn s09_r03_sin_analizar_no_es_limpia() {
    let apps = || vec![app("a.b", &[])];
    let mut e = Escena::nueva();
    let m = mundo(&apps());
    // Solo la rápida.
    let rapida = Telefono::nuevo().dia(1, apps());
    let texto = String::from_utf8(escribir_informe(&rapida).unwrap()).unwrap();
    assert!(
        texto.contains(r#""archivo":{"estado":"sin_analizar","texto":"Archivo sin analizar"}"#)
    );
    e.revisar(1, &m, apps());
    let revision = e.revisar(2, &m, apps());
    assert_eq!(salida(&revision)["apps"][0]["archivo"]["dia"], "2026-12-01");
    // No se pudo leer: tampoco parece analizada.
    let revision = Escena::nueva().revisar(1, &Mundo::default(), apps());
    let archivo = &salida(&revision)["apps"][0]["archivo"];
    assert_eq!(archivo["estado"], "no_comprobable");
    assert!(archivo.get("dia").is_none());
}

// ---- Caché ----------------------------------------------------------------------------------------------------------

#[test]
fn s09_r06_cualquier_cambio_invalida() {
    let base = app("a.b", &[]);
    let suyos = archivos(&base);
    let identidad = IdentidadApp::nueva(&base, &suyos).unwrap();
    let versiones = Versiones {
        reglas: 1,
        indicadores: 1,
        motor: 1,
    };
    let guardado = AnalisisGuardado {
        identidad: identidad.clone(),
        limites: LIMITES,
        versiones,
        dia: Fecha::desde_texto("2026-12-01").unwrap(),
        analisis: AnalisisApk::default(),
    };
    assert!(guardado.vigente(&identidad, &LIMITES, versiones));
    let otra = |app: ObservacionApp, archivos: ArchivosDeApp| {
        let identidad = IdentidadApp::nueva(&app, &archivos).unwrap();
        assert!(
            !guardado.vigente(&identidad, &LIMITES, versiones),
            "{identidad:?}"
        );
    };
    let nueva = version(base.clone(), 2, 1);
    otra(nueva.clone(), archivos(&nueva));
    let nueva = version(base.clone(), 1, 2);
    otra(nueva.clone(), archivos(&nueva));
    let mut firmada = base.clone();
    firmada.certificados_sha256 = Lectura::Presente(certificado("otra"));
    otra(firmada, suyos.clone());
    for cambio in [
        vec![("/data/app/x/base.apk".to_owned(), Some(10))],
        vec![(suyos.archivos[0].0.clone(), Some(11))],
        vec![suyos.archivos[0].clone(), ("/s.apk".to_owned(), Some(1))],
    ] {
        let archivos = ArchivosDeApp {
            archivos: cambio,
            ..suyos.clone()
        };
        otra(base.clone(), archivos);
    }
    let limites = LimitesAnalisis {
        incrustados: 2,
        ..LIMITES
    };
    assert!(!guardado.vigente(&identidad, &limites, versiones));
    for otras in [
        Versiones {
            reglas: 2,
            ..versiones
        },
        Versiones {
            indicadores: 2,
            ..versiones
        },
        Versiones {
            motor: 2,
            ..versiones
        },
    ] {
        assert!(!guardado.vigente(&identidad, &LIMITES, otras));
    }
}

#[test]
fn s09_r07_identidad_incompleta() {
    let base = || app("a.b", &[]);
    const FALLO: Motivo = Motivo::ErrorLectura;
    let mut casos = vec![(base(), archivos(&base())); 5];
    casos[0].0.version_codigo = Lectura::NoComprobable(FALLO);
    casos[1].0.instalacion.actualizada = Lectura::NoComprobable(FALLO);
    casos[2].0.certificados_sha256 = Lectura::NoComprobable(FALLO);
    casos[3].1.archivos[0].1 = None;
    casos[4].1.archivos.clear();
    for (i, (app, archivos)) in casos.into_iter().enumerate() {
        assert_eq!(IdentidadApp::nueva(&app, &archivos), None, "{i}");
        let mut e = Escena::nueva();
        let mut m = mundo(&[base()]);
        // Hay uno guardado de cuando se sabía todo.
        e.revisar(1, &m, vec![base()]);
        let guardado = e.cache.bytes.clone();
        m.archivos.insert(app.paquete.clone(), archivos);
        let revision = e.revisar(2, &m, vec![app]);
        assert_eq!(e.cache.bytes, guardado, "{i}");
        let dia = de(&revision, "a.b").analizado.map(|d| d.to_string());
        assert_ne!(dia.as_deref(), Some("2026-12-01"), "{i}");
    }
}

#[test]
fn s07_r10_senales_y_archivo_de_dos_momentos() {
    let vista = app("a.b", &[]);
    let mut m = mundo(std::slice::from_ref(&vista));
    m.archivos.get_mut(&vista.paquete).unwrap().version = 2;
    let revision = Escena::nueva().revisar(1, &m, vec![vista]);
    let esperado = Lectura::NoComprobable(Motivo::CambioDuranteLaLectura);
    assert_eq!(de(&revision, "a.b").analisis, Some(esperado));
    assert!(abiertas(&m).is_empty());
}

#[test]
fn s09_r08_que_se_guarda() {
    let apps: Vec<_> = MotivoParcial::TODOS
        .iter()
        .map(|m| app(&format!("a.{}", m.nombre()), &[]))
        .chain([app("a.entera", &[])])
        .collect();
    let mut m = mundo(&apps);
    for motivo in MotivoParcial::TODOS {
        let analisis = AnalisisApk {
            cobertura: Cobertura {
                motivos: BTreeSet::from([*motivo]),
                piezas: BTreeSet::from([Pieza::Base]),
            },
            ..AnalisisApk::default()
        };
        let nombre = paquete(&format!("a.{}", motivo.nombre()));
        m.resultados.insert(nombre, analisis);
    }
    let mut e = Escena::nueva();
    e.revisar(1, &m, apps);
    let esperadas = [
        "a.descomprimido",
        "a.entera",
        "a.entradas",
        "a.memoria",
        "a.piezas",
        "a.tablas",
    ];
    assert_eq!(e.cache.nombres(), esperadas);
}

#[test]
fn s09_r09_lleva_su_fecha() {
    let apps = || vec![app("a.b", &[])];
    let m = mundo(&apps());
    let mut e = Escena::nueva();
    let dias = [1, 2, 3].map(|dia| {
        let revision = e.revisar(dia, &m, apps());
        de(&revision, "a.b").analizado.unwrap().to_string()
    });
    assert_eq!(dias, ["2026-12-01"; 3]);
}

#[test]
fn s09_r10_sin_hallazgos_y_se_borra() {
    let mut mala = troyano("a.mala", "a.trae");
    mala.etiqueta = Lectura::Presente("Banco Ejemplo".to_owned());
    let m = mundo(std::slice::from_ref(&mala));
    let mut e = Escena::nueva();
    e.revisar(1, &m, vec![mala]);
    let bytes = String::from_utf8(e.cache.bytes.clone().unwrap()).unwrap();
    for dato in [
        "TRO-",
        "accesibilidad",
        "sms.",
        "Banco",
        "critica",
        "a.trae",
        "base.apk",
    ] {
        assert!(!bytes.contains(dato), "{dato}");
    }
    struct SinCasos;
    impl AlmacenCasos for SinCasos {
        fn leer(&self) -> Result<EstadoCasos, ErrorAlmacen> {
            Err(ErrorAlmacen::Lectura)
        }
        fn guardar(&mut self, _: &Casos) -> Result<(), ErrorAlmacen> {
            Err(ErrorAlmacen::Escritura)
        }
        fn borrar(&mut self) -> Result<(), ErrorAlmacen> {
            Err(ErrorAlmacen::Escritura)
        }
    }
    // Que falle uno no deja los demás sin borrar.
    let resultado = borrar_datos(&mut e.telefono, &mut SinCasos, &mut e.cache);
    assert_eq!(resultado, Err(ErrorAlmacen::Escritura));
    assert!(e.cache.bytes.is_none() && e.telefono.base.is_none());
}

#[test]
fn s09_r11_danada_se_descarta() {
    let apps = || vec![app("a.b", &[])];
    let m = mundo(&apps());
    let mut e = Escena::nueva();
    e.revisar(1, &m, apps());
    let buena = e.cache.bytes.clone().unwrap();
    let con_espacio = [&buena[..buena.len() - 1], b" \n"].concat();
    let enorme = vec![b' '; contrato::limites::CACHE_BYTES + 1];
    let otro_formato = String::from_utf8(buena.clone()).unwrap();
    let otro_formato = otro_formato
        .replace("\"contrato\":1", "\"contrato\":2")
        .into_bytes();
    for mala in [
        buena[..buena.len() / 2].to_vec(),
        con_espacio,
        enorme,
        otro_formato,
        vec![],
    ] {
        assert!(leer_cache(&mala).is_err());
        e.cache.bytes = Some(mala);
        abiertas(&m);
        let revision = e.revisar(2, &m, apps());
        assert_eq!(revision.fin, FinRevision::Completa);
        assert_eq!(abiertas(&m), ["a.b"]);
        assert!(leer_cache(e.cache.bytes.as_ref().unwrap()).is_ok());
    }
    e.cache.falla = true;
    assert_eq!(e.revisar(3, &m, apps()).fin, FinRevision::Completa);
}

/// Si la semilla no valiera, el fuzzing no pasaría de la primera comprobación.
#[test]
fn s09_r11_la_semilla_es_valida() {
    let guion = include_str!("../../../fuzz/preparar-semillas.sh");
    let linea = guion
        .lines()
        .find(|l| l.contains("analisis_guardados"))
        .unwrap();
    let semilla = format!("{}\n", linea.split('\'').nth(3).unwrap());
    let cache = leer_cache(semilla.as_bytes()).unwrap();
    assert_eq!(escribir_cache(&cache).unwrap(), semilla.as_bytes());
}

#[test]
fn s09_r12_olvida_las_desinstaladas() {
    let apps = vec![app("a.a", &[]), app("a.b", &[])];
    let m = mundo(&apps);
    let mut e = Escena::nueva();
    e.revisar(1, &m, apps);
    e.inventario_completo = false;
    e.revisar(2, &m, vec![app("a.a", &[])]);
    assert_eq!(e.cache.nombres(), ["a.a", "a.b"]);
    e.inventario_completo = true;
    e.revisar(3, &m, vec![app("a.a", &[])]);
    assert_eq!(e.cache.nombres(), ["a.a"]);
}

// ---- Progreso, cancelación y último resultado -----------------------------------------------------------------------

#[test]
fn s09_r14_cancelar_dice_lo_que_falta() {
    let apps = || vec![app("a.a", &[]), app("a.b", &[]), app("a.c", &[])];
    for corte in [Continuar::Cancelado, Continuar::SinTiempo] {
        let mut completas = 0;
        for aguanta in 0..40 {
            let m = Mundo {
                aguanta: Some(aguanta),
                corte: Some(corte),
                ..mundo(&apps())
            };
            let mut e = Escena::nueva();
            let revision = e.revisar(1, &m, apps());
            let hechas = e.avances.len();
            assert_eq!(revision.sin_archivo.len(), 3 - hechas, "{aguanta}");
            assert!(revision.sin_senales.is_empty());
            if hechas == 3 {
                completas += 1;
                assert_eq!(revision.fin, FinRevision::Completa);
            } else {
                let fin = match corte {
                    Continuar::Cancelado => FinRevision::Cancelada,
                    _ => FinRevision::SinTiempo,
                };
                assert_eq!(revision.fin, fin);
                // Para en cuanto se entera: como mucho, una consulta más para saber el motivo.
                assert!(
                    m.consultas.get() <= aguanta + 5,
                    "{aguanta} {}",
                    m.consultas.get()
                );
            }
            assert_eq!(e.cache.nombres().len(), hechas);
        }
        assert!(completas > 0);
    }
    // Las que no se leyeron son otra cosa.
    let mut e = Escena::nueva();
    e.sin_leer = BTreeSet::from([paquete("a.z")]);
    let revision = e.revisar(1, &mundo(&apps()), apps());
    assert_eq!(revision.fin, FinRevision::FaltanSenales);
    assert_eq!(revision.sin_senales, e.sin_leer);
    assert!(revision.sin_archivo.is_empty());
}

#[test]
fn s09_r14_una_app_enorme_no_gasta_el_tiempo_de_todas() {
    let apps = || vec![app("a.a", &[]), app("a.b", &[])];
    let m = Mundo {
        por_app: Some(2),
        ..mundo(&apps())
    };
    let mut e = Escena::nueva();
    let revision = e.revisar(1, &m, apps());
    assert_eq!(abiertas(&m), ["a.a", "a.b"]);
    assert_eq!(revision.fin, FinRevision::Completa);
    let Some(Lectura::Presente(a)) = &de(&revision, "a.a").analisis else {
        panic!("sin análisis");
    };
    assert!(a.cobertura.motivos.contains(&MotivoParcial::Tiempo));
    assert!(e.cache.nombres().is_empty());
}

#[test]
fn s09_r15_sin_terminar_no_reemplaza() {
    let mut e = Escena::nueva();
    let mut ultimo = UltimoValido::default();
    let apps = vec![app("a.a", &[])];
    let primera = e.revisar(1, &mundo(&apps), apps);
    assert!(ultimo.registrar(&primera));
    let apps = vec![app("a.a", &[]), troyano("a.mala", "a.trae")];
    let m = Mundo {
        aguanta: Some(0),
        corte: Some(Continuar::Cancelado),
        ..mundo(&apps)
    };
    let segunda = e.revisar(2, &m, apps);
    assert!(!ultimo.registrar(&segunda));
    assert_eq!(ultimo.informe(), Some(&primera.informe));
    assert_eq!(reglas_de(&segunda.informe, "a.mala"), ["TRO-01"]);
    ultimo.olvidar();
    assert_eq!(ultimo.informe(), None);
}

#[test]
fn s09_r16_nunca_dice_que_es_actual() {
    let apps = vec![app("a.a", &[]), app("a.b", &[])];
    let ahora: BTreeMap<_, _> = apps
        .iter()
        .map(|a| (a.paquete.clone(), Some(archivos(a))))
        .collect();
    let mut ultimo = UltimoValido::default();
    let revision = Escena::nueva().revisar(1, &mundo(&apps), apps);
    ultimo.registrar(&revision);
    assert_eq!(ultimo.informe().unwrap().instante, Some(mediodia(1)));
    let v = revision.versiones;
    let siempre = Desfase::Accesos;
    assert_eq!(ultimo.desfase(v, &ahora), BTreeSet::from([siempre]));
    for (versiones, cual) in [
        (Versiones { reglas: 9, ..v }, Desfase::Reglas),
        (
            Versiones {
                indicadores: 9,
                ..v
            },
            Desfase::Indicadores,
        ),
        (Versiones { motor: 9, ..v }, Desfase::Motor),
    ] {
        assert_eq!(
            ultimo.desfase(versiones, &ahora),
            BTreeSet::from([siempre, cual])
        );
    }
    let apps_distintas = BTreeSet::from([siempre, Desfase::Apps]);
    let mut quitada = ahora.clone();
    quitada.remove(&paquete("a.a"));
    let mut puesta = ahora.clone();
    puesta.insert(paquete("a.c"), ahora[&paquete("a.a")].clone());
    let mut cambiada = ahora.clone();
    cambiada
        .get_mut(&paquete("a.a"))
        .unwrap()
        .as_mut()
        .unwrap()
        .version = 2;
    let mut ilegible = ahora.clone();
    ilegible.insert(paquete("a.a"), None);
    for otras in [quitada, puesta, cambiada, ilegible] {
        assert_eq!(ultimo.desfase(v, &otras), apps_distintas);
    }
    for d in Desfase::TODOS {
        let mut palabras = d.descripcion().split(|c: char| !c.is_alphanumeric());
        assert!(palabras.all(|p| p != "actual"));
    }
}

#[test]
fn s09_r17_el_informe_lleva_fecha() {
    let apps = vec![troyano("a.mala", "a.trae")];
    let revision = Escena::nueva().revisar(7, &mundo(&apps), apps);
    let informe = salida(&revision);
    assert_eq!(informe["fecha"], "2026-12-07");
    assert_eq!(informe["instante"], mediodia(7).segundos());
    let texto = informe.to_string().to_lowercase();
    for promesa in ["tiempo real", "protegid", "vigilamos", "siempre activ"] {
        assert!(!texto.contains(promesa), "{promesa}");
    }
}

// ---- Lo que encontró la revisión independiente ----------------------------------------------------------------------

#[test]
fn s09_r15_lista_cortada_no_reemplaza() {
    let mut e = Escena::nueva();
    let mut ultimo = UltimoValido::default();
    let apps = vec![app("a.a", &[]), troyano("a.mala", "a.trae")];
    assert!(ultimo.registrar(&e.revisar(1, &mundo(&apps), apps)));
    let apps = vec![app("a.a", &[])];
    // Android no dio la lista entera.
    e.inventario_completo = false;
    let revision = e.revisar(2, &mundo(&apps), apps.clone());
    assert_eq!(revision.fin, FinRevision::ListaIncompleta);
    assert!(!ultimo.registrar(&revision));
    // La dio, pero falta leer una y nadie lo dijo.
    e.inventario_completo = true;
    e.sin_leidas_en_inventario = BTreeSet::from([paquete("a.mala")]);
    let revision = e.revisar(3, &mundo(&apps), apps);
    assert_eq!(revision.fin, FinRevision::FaltanSenales);
    assert_eq!(revision.sin_senales, BTreeSet::from([paquete("a.mala")]));
    assert!(!ultimo.registrar(&revision));
    assert_eq!(ultimo.informe().unwrap().apps.len(), 2);
}

#[test]
fn s09_r14_unas_lentas_no_dejan_a_otra_sin_turno() {
    let nombres = ["nombre.a1", "nombre.a2", "nombre.a3", "nombre.z"];
    let apps = || nombres.map(|n| app(n, &[])).to_vec();
    let mut e = Escena::nueva();
    let mut dia = |n| {
        // Alcanza para tres. Todas gastan su límite.
        let m = Mundo {
            por_app: Some(2),
            aguanta: Some(4 + 3 * 5),
            corte: Some(Continuar::SinTiempo),
            ..mundo(&apps())
        };
        let revision = e.revisar(n, &m, apps());
        assert_eq!(revision.fin, FinRevision::SinTiempo);
        assert!(revision.sin_archivo.contains(&paquete("nombre.a1")));
        abiertas(&m)
    };
    assert!(!dia(1).contains(&"nombre.z".to_owned()));
    assert_eq!(dia(2)[0], "nombre.z");
}

#[test]
fn s09_r02_version_ilegible_se_abre_sin_guardar() {
    let mut mala = troyano("a.mala", "a.trae");
    let m = mundo(std::slice::from_ref(&mala));
    mala.version_codigo = Lectura::NoComprobable(Motivo::ErrorLectura);
    let mut e = Escena::nueva();
    let revision = e.revisar(1, &m, vec![mala]);
    assert_eq!(abiertas(&m), ["a.mala"]);
    assert!(revision.sin_archivo.is_empty());
    assert!(e.cache.nombres().is_empty());
}

#[test]
fn s09_r03_a_medias_no_es_analizado() {
    let apps = vec![app("a.a", &[])];
    for motivo in MotivoParcial::TODOS {
        let mut m = mundo(&apps);
        let mut analisis = AnalisisApk::default();
        analisis.cobertura.motivos.insert(*motivo);
        m.resultados.insert(paquete("a.a"), analisis);
        let revision = Escena::nueva().revisar(1, &m, apps.clone());
        let archivo = &salida(&revision)["apps"][0]["archivo"];
        assert_eq!(archivo["estado"], "analizado_en_parte", "{motivo:?}");
    }
}

// ---- Propiedades ----------------------------------------------------------------------------------------------------

prop_compose! {
    fn analisis()(
        anomalias in prop::sample::subsequence(Anomalia::TODOS.to_vec(), 0..=Anomalia::TODOS.len()),
        vistas in prop::sample::subsequence(Referencia::TODOS.to_vec(), 0..=Referencia::TODOS.len()),
        opaco in prop::sample::subsequence(CausaOpaca::TODOS.to_vec(), 0..=CausaOpaca::TODOS.len()),
        diferencias in prop::sample::subsequence(DiferenciaManifiesto::TODOS.to_vec(), 0..=4),
        datos_cifrados in any::<bool>(),
        ruta in ".{0,20}",
        division in proptest::option::of(any::<u16>()),
        tipo in prop::sample::select(vec![
            TipoIncrustado::Apk(None), TipoIncrustado::Apk(Some(paquete("a.dentro"))),
            TipoIncrustado::Dex, TipoIncrustado::Elf, TipoIncrustado::ZipSinAbrir,
        ]),
    ) -> AnalisisApk {
        AnalisisApk {
            anomalias: anomalias.into_iter().collect(),
            vistas: vistas.into_iter().zip([Aparicion::Metodo, Aparicion::Texto].into_iter().cycle()).collect(),
            opaco: opaco.into_iter().collect(),
            diferencias: diferencias.into_iter().collect(),
            datos_cifrados,
            incrustados: BTreeSet::from([Incrustado {
                pieza: division.map_or(Pieza::Base, Pieza::Division),
                ruta, tipo, tamano: 7, sha256: HuellaSha256::desde_bytes([3; 32]),
            }]),
            ..AnalisisApk::default()
        }
    }
}

fn mezcladas(cuantas: usize) -> Vec<ObservacionApp> {
    (0..cuantas)
        .map(|i| {
            let nombre = format!("a.a{i}");
            match i % 4 {
                0 => troyano(&nombre, "a.trae"),
                1 => acc_03(&nombre, "a.trae"),
                2 => pendiente(&nombre),
                _ => app(&nombre, &[]),
            }
        })
        .collect()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn s09_r04_primero_lo_urgente(
        cuantas in 1usize..12,
        semilla in any::<prop::sample::Index>(),
    ) {
        let apps = mezcladas(cuantas);
        let mut otras = apps.clone();
        otras.rotate_left(semilla.index(cuantas));
        let (m, n) = (mundo(&apps), mundo(&otras));
        let revision = Escena::nueva().revisar(1, &m, apps);
        Escena::nueva().revisar(1, &n, otras);
        let orden = abiertas(&m);
        prop_assert_eq!(&orden, &abiertas(&n));
        let riesgo: Vec<_> = orden.iter().map(|p| {
            let r = &de(&revision, p).resultado;
            (r.gravedad(), r.gravedad_sin_comprobar().filter(|g| *g >= Gravedad::Media))
        }).collect();
        prop_assert!(riesgo.windows(2).all(|p| p[0] >= p[1]), "{:?}", riesgo);
    }

    #[test]
    fn s09_r05_la_profunda_no_rebaja(
        cuantas in 1usize..8,
        resultados in proptest::collection::vec(analisis(), 8),
    ) {
        let apps = mezcladas(cuantas);
        let mut m = mundo(&apps);
        m.resultados = apps.iter().map(|a| a.paquete.clone()).zip(resultados).collect();
        let sola = una_vez(apps.clone());
        let revision = Escena::nueva().revisar(20, &m, apps);
        for (antes, despues) in sola.apps.iter().zip(&revision.informe.apps) {
            prop_assert_eq!(&antes.resultado, &despues.resultado);
        }
        let grupos = |i: &InformeRevision| {
            let h = i.correlacion.historias.as_ref().unwrap();
            h.grupos.iter().map(|g| (g.gravedad, g.guia, g.pasos.clone())).collect::<Vec<_>>()
        };
        prop_assert_eq!(grupos(&sola), grupos(&revision.informe));
    }

    #[test]
    fn s09_r11_ida_y_vuelta(resultado in analisis()) {
        let apps = vec![app("a.b", &[])];
        let mut m = mundo(&apps);
        m.resultados.insert(paquete("a.b"), resultado.clone());
        let mut e = Escena::nueva();
        e.revisar(1, &m, apps);
        let cache = leer_cache(e.cache.bytes.as_ref().unwrap()).unwrap();
        prop_assert_eq!(&cache.apps[&paquete("a.b")].analisis, &resultado);
    }

    #[test]
    fn s09_r11_bytes_al_azar(bytes in proptest::collection::vec(any::<u8>(), 0..200)) {
        prop_assert!(leer_cache(&bytes).is_err());
    }

    #[test]
    fn s09_r13_progreso_real(cuantas in 0usize..10, aguanta in 0usize..60) {
        let apps = mezcladas(cuantas);
        let m = Mundo { aguanta: Some(aguanta), corte: Some(Continuar::Cancelado), ..mundo(&apps) };
        let mut e = Escena::nueva();
        let revision = e.revisar(1, &m, apps);
        for (i, a) in e.avances.iter().enumerate() {
            prop_assert_eq!(*a, Avance { terminadas: i + 1, total: cuantas });
        }
        let llego = e.avances.last().is_some_and(|a| a.terminadas == a.total);
        prop_assert_eq!(llego || cuantas == 0, revision.fin == FinRevision::Completa);
    }
}

/// `cargo test --release -p cli --test revision -- --ignored --nocapture`
#[test]
#[ignore = "mide tiempo y tamaño"]
#[allow(clippy::print_stdout)]
fn medir_la_revision() {
    let incrustado = |app: usize, n: usize| Incrustado {
        pieza: Pieza::Base,
        ruta: format!("assets/modulos/contenido-{app:05}-{n:03}.bin"),
        tipo: TipoIncrustado::Apk(Some(paquete(&format!("a.dentro{app}.modulo{n}")))),
        tamano: 1_234_567,
        sha256: HuellaSha256::desde_bytes([3; 32]),
    };
    for (cuantas, dentro) in [(300, 0), (300, 3), (2000, 0), (2000, 3), (2000, 32)] {
        let apps = mezcladas(cuantas);
        let mut m = mundo(&apps);
        for (i, a) in apps.iter().enumerate() {
            let analisis = AnalisisApk {
                vistas: Referencia::TODOS
                    .iter()
                    .map(|r| (*r, Aparicion::Metodo))
                    .collect(),
                incrustados: (0..dentro).map(|n| incrustado(i, n)).collect(),
                ..AnalisisApk::default()
            };
            m.resultados.insert(a.paquete.clone(), analisis);
        }
        let mut e = Escena::nueva();
        let inicio = std::time::Instant::now();
        let rapida = e.telefono.en("2026-12-01", Some(mediodia(1)), apps.clone());
        let sola = inicio.elapsed();
        let grupos = |i: &InformeRevision| i.correlacion.historias.as_ref().unwrap().grupos.len();
        let historias = grupos(&rapida);
        let mut tiempos = Vec::new();
        for dia in [2, 3] {
            let inicio = std::time::Instant::now();
            e.revisar(dia, &m, apps.clone());
            tiempos.push((inicio.elapsed(), abiertas(&m).len()));
        }
        let bytes = e.cache.bytes.as_ref().map(Vec::len);
        println!(
            "{cuantas} apps, {dentro} dentro: rápida {sola:?}, {historias} grupos; completa sin leer APK y abiertas {tiempos:?}; caché {bytes:?} bytes"
        );
    }
}
