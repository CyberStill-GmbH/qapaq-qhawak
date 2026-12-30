//! Casos de uso con un almacén en memoria y un evaluador que solo devuelve las señales que recibe.
#![allow(missing_docs, clippy::unwrap_used, clippy::indexing_slicing)]

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use aplicacion::contrato::{ErrorContrato, escribir_informe, escribir_linea_base, leer_linea_base};
use aplicacion::{
    AlmacenCache, AlmacenCasos, AlmacenLineaBase, CacheAnalisis, Casos, CatalogoIndicadores,
    Correlador, EntradaCorrelacion, ErrorAceptar, ErrorAlmacen, ErrorRevision, EstadoCache,
    EstadoCasos, EstadoLineaBase, EvaluadorReglas, InformeApp, ReferenciaLineaBase,
    SolicitudRevision, aceptar_cambios, borrar_datos, revisar,
};
use dominio::*;
use proptest::prelude::*;

const SI: Valor = Lectura::Presente(());

#[derive(Default)]
struct Espia(RefCell<Vec<Senales>>);

impl EvaluadorReglas for Espia {
    fn sin_activar(&self) -> &[dominio::DeteccionSinActivar] {
        &[]
    }

    fn evaluar(&self, _: Ambito, senales: &Senales) -> ResultadoReglas {
        self.0.borrow_mut().push(senales.clone());
        ResultadoReglas::default()
    }
}

/// Sin indicadores: nada se confirma ni se descarta.
struct SinIndicadores;

impl CatalogoIndicadores for SinIndicadores {
    fn es_certificado_publico(&self, _: &HuellaSha256) -> bool {
        false
    }
    fn version(&self) -> u64 {
        1
    }
    fn comparar(&self, _: &ObservacionApp) -> Coincidencias {
        Coincidencias::no_comprobables(Motivo::NoInformada)
    }
}

/// El grafo se prueba en su crate.
struct SinGrafo;
impl Correlador for SinGrafo {
    fn correlacionar(&self, _: &EntradaCorrelacion<'_>) -> Correlacion {
        Correlacion::default()
    }
}

struct SinCache;
impl AlmacenCache for SinCache {
    fn leer(&self) -> Result<EstadoCache, ErrorAlmacen> {
        Ok(EstadoCache::NoCreada)
    }
    fn guardar(&mut self, _: &CacheAnalisis) -> Result<(), ErrorAlmacen> {
        Ok(())
    }
    fn borrar(&mut self) -> Result<(), ErrorAlmacen> {
        Ok(())
    }
}

struct Memoria {
    estado: Result<EstadoLineaBase, ErrorAlmacen>,
    falla_al_guardar: bool,
}

impl Memoria {
    fn nueva() -> Self {
        Self {
            estado: Ok(EstadoLineaBase::NoCreada),
            falla_al_guardar: false,
        }
    }

    fn base(&self) -> &LineaBase {
        match &self.estado {
            Ok(EstadoLineaBase::Disponible(base)) => base,
            otro => unreachable!("{otro:?}"),
        }
    }
}

impl AlmacenLineaBase for Memoria {
    fn leer(&self) -> Result<EstadoLineaBase, ErrorAlmacen> {
        self.estado.clone()
    }
    fn guardar(&mut self, base: &LineaBase) -> Result<(), ErrorAlmacen> {
        if self.falla_al_guardar {
            return Err(ErrorAlmacen::Escritura);
        }
        self.estado = Ok(EstadoLineaBase::Disponible(base.clone()));
        Ok(())
    }
    fn borrar(&mut self) -> Result<(), ErrorAlmacen> {
        self.estado = Ok(EstadoLineaBase::NoCreada);
        Ok(())
    }
}

fn hoy() -> Fecha {
    Fecha::desde_texto("2026-12-26").unwrap()
}

fn paquete(nombre: &str) -> Paquete {
    Paquete::nuevo(nombre).unwrap()
}

fn app(nombre: &str, certificado: char) -> ObservacionApp {
    let huella = HuellaSha256::desde_hex(&certificado.to_string().repeat(64)).unwrap();
    let mut senales = Senales::default();
    for &c in Capacidad::TODOS {
        for n in [Nivel::Declarado, Nivel::Concedido] {
            senales.fijar(IdSenal::Capacidad(c, n), Lectura::Ausente);
        }
    }
    ObservacionApp {
        visible: Default::default(),
        paquete: paquete(nombre),
        version_codigo: Lectura::Presente(7),
        etiqueta: Lectura::Presente("Nombre privado".to_owned()),
        instalador: Lectura::Presente(paquete("com.android.vending")),
        iniciador: Lectura::NoComprobable(Motivo::NoInformada),
        certificados_anteriores: Lectura::Ausente,
        iniciador_certificados_sha256: Lectura::NoComprobable(Motivo::NoInformada),
        certificados_sha256: Lectura::Presente(BTreeSet::from([huella])),
        certificados_sha1: Lectura::NoComprobable(Motivo::ErrorLectura),
        senales,
        detalle: dominio::DetalleAccesos::default(),
        instalacion: dominio::InstalacionApp::default(),
    }
}

fn solicitud(apps: Vec<ObservacionApp>) -> SolicitudRevision {
    SolicitudRevision {
        analisis: BTreeMap::new(),
        paquete: None,
        apps,
        inventario: None,
        dispositivo: None,
        hoy: hoy(),
        instante: None,
    }
}

/// Señales de cambio que recibió el evaluador para la única app revisada.
fn cambios(almacen: &mut Memoria, app: ObservacionApp) -> (ReferenciaLineaBase, [Valor; 3]) {
    let espia = Espia::default();
    let informe = revisar(
        &espia,
        &SinIndicadores,
        almacen,
        &SinGrafo,
        solicitud(vec![app]),
    )
    .unwrap();
    let vistas = espia.0.borrow();
    let leer = |r| vistas[0].valor(IdSenal::Rasgo(r));
    let valores = [
        leer(Rasgo::CambioCertificado),
        leer(Rasgo::CambioPermisosDeclarados),
        leer(Rasgo::CambioPermisosConcedidos),
    ];
    (informe.linea_base, valores)
}

#[test]
fn la_primera_revision_crea_la_linea_base_sin_informar_cambios() {
    let mut almacen = Memoria::nueva();
    let (referencia, valores) = cambios(&mut almacen, app("pe.a", 'a'));
    assert_eq!(referencia, ReferenciaLineaBase::NoCreada);
    assert_eq!(
        valores,
        [Lectura::NoComprobable(Motivo::PrimeraRevision); 3]
    );
    assert_eq!(almacen.base().apps.len(), 1);
    let (referencia, valores) = cambios(&mut almacen, app("pe.a", 'a'));
    assert_eq!(referencia, ReferenciaLineaBase::Disponible);
    assert_eq!(valores, [Lectura::Ausente; 3]);
}

#[test]
fn un_registro_que_falta_o_esta_danado_no_es_comprobable() {
    let mut almacen = Memoria::nueva();
    cambios(&mut almacen, app("pe.a", 'a'));
    let (_, valores) = cambios(&mut almacen, app("pe.b", 'a'));
    assert_eq!(
        valores,
        [Lectura::NoComprobable(Motivo::RegistroAusente); 3]
    );

    almacen.estado = Ok(EstadoLineaBase::Danada);
    let (referencia, valores) = cambios(&mut almacen, app("pe.a", 'a'));
    assert_eq!(referencia, ReferenciaLineaBase::Danada);
    assert_eq!(valores, [Lectura::NoComprobable(Motivo::RegistroDanado); 3]);
    assert_eq!(almacen.base().apps.len(), 1);
}

#[test]
fn un_fallo_de_lectura_no_sobrescribe_la_linea_base() {
    let mut almacen = Memoria::nueva();
    almacen.estado = Err(ErrorAlmacen::Lectura);
    let informe = revisar(
        &Espia::default(),
        &SinIndicadores,
        &mut almacen,
        &SinGrafo,
        solicitud(vec![app("pe.a", 'a')]),
    );
    let informe = informe.unwrap();
    assert_eq!(informe.linea_base, ReferenciaLineaBase::Ilegible);
    assert!(!informe.linea_base_guardada);
    assert!(almacen.estado.is_err());
}

#[test]
fn un_fallo_al_guardar_se_informa_y_no_impide_evaluar() {
    let mut almacen = Memoria::nueva();
    almacen.falla_al_guardar = true;
    let informe = revisar(
        &Espia::default(),
        &SinIndicadores,
        &mut almacen,
        &SinGrafo,
        solicitud(vec![app("pe.a", 'a')]),
    );
    let informe = informe.unwrap();
    assert!(!informe.linea_base_guardada);
    assert_eq!(informe.apps.len(), 1);
}

fn informe(almacen: &mut Memoria, app: ObservacionApp) -> InformeApp {
    revisar(
        &Espia::default(),
        &SinIndicadores,
        almacen,
        &SinGrafo,
        solicitud(vec![app]),
    )
    .unwrap()
    .apps
    .remove(0)
}

fn con_sms(certificado: char) -> ObservacionApp {
    let mut app = app("pe.a", certificado);
    app.senales
        .fijar(IdSenal::Capacidad(Capacidad::Sms, Nivel::Concedido), SI);
    app
}

#[test]
fn el_cambio_persiste_hasta_que_la_persona_lo_acepta() {
    let mut almacen = Memoria::nueva();
    informe(&mut almacen, app("pe.a", 'a'));
    for _ in 0..3 {
        assert_eq!(
            informe(&mut almacen, app("pe.a", 'b')).cambios.certificado,
            SI
        );
    }
    let visto = informe(&mut almacen, app("pe.a", 'b'));
    aceptar_cambios(&mut almacen, &visto).unwrap();
    let despues = informe(&mut almacen, app("pe.a", 'b'));
    assert_eq!(despues.cambios.certificado, Lectura::Ausente);
    let ajeno = informe(&mut Memoria::nueva(), app("pe.z", 'b'));
    assert_eq!(
        aceptar_cambios(&mut almacen, &ajeno),
        Err(ErrorAceptar::SinRegistro)
    );
}

#[test]
fn aceptar_no_oculta_un_cambio_posterior_al_informe() {
    let mut almacen = Memoria::nueva();
    informe(&mut almacen, app("pe.a", 'a'));
    let visto = informe(&mut almacen, app("pe.a", 'b'));
    informe(&mut almacen, con_sms('b'));
    aceptar_cambios(&mut almacen, &visto).unwrap();
    let despues = informe(&mut almacen, con_sms('b'));
    assert_eq!(despues.cambios.certificado, Lectura::Ausente);
    assert_eq!(despues.cambios.permisos_concedidos, SI);
}

#[test]
fn tras_una_linea_base_danada_la_duda_no_caduca() {
    let mut almacen = Memoria::nueva();
    almacen.estado = Ok(EstadoLineaBase::Danada);
    for _ in 0..3 {
        let cambios = informe(&mut almacen, con_sms('b')).cambios;
        assert!(matches!(cambios.certificado, Lectura::NoComprobable(_)));
        assert!(matches!(
            cambios.permisos_concedidos,
            Lectura::NoComprobable(_)
        ));
    }
    let visto = informe(&mut almacen, con_sms('b'));
    aceptar_cambios(&mut almacen, &visto).unwrap();
    let despues = informe(&mut almacen, con_sms('b')).cambios;
    assert_eq!(despues.certificado, Lectura::Ausente);
    assert_eq!(despues.permisos_concedidos, Lectura::Ausente);
}

#[test]
fn el_informe_escribe_los_cambios_en_duda() {
    let mut almacen = Memoria::nueva();
    almacen.estado = Ok(EstadoLineaBase::Danada);
    informe(&mut almacen, con_sms('b'));
    let segunda = solicitud(vec![con_sms('b')]);
    let segunda = revisar(
        &Espia::default(),
        &SinIndicadores,
        &mut almacen,
        &SinGrafo,
        segunda,
    )
    .unwrap();
    assert_eq!(segunda.linea_base, ReferenciaLineaBase::Disponible);
    let json = escribir_informe(&segunda).unwrap();
    let json: serde_json::Value = serde_json::from_slice(&json).unwrap();
    let en_duda = json["apps"][0]["cambios_sin_comprobar"].as_array().unwrap();
    let en_duda: Vec<_> = en_duda
        .iter()
        .map(|s| s["senal"].as_str().unwrap())
        .collect();
    assert_eq!(
        en_duda,
        ["app.cambio_certificado", "app.cambio_permisos_concedidos"]
    );
}

#[test]
fn no_se_acepta_un_informe_que_no_pudo_comparar() {
    let mut almacen = Memoria::nueva();
    informe(&mut almacen, app("pe.a", 'a'));
    let valida = almacen.estado.clone();
    almacen.estado = Err(ErrorAlmacen::Lectura);
    let sin_comparar = informe(&mut almacen, con_sms('b'));
    almacen.estado = valida;
    assert_eq!(
        aceptar_cambios(&mut almacen, &sin_comparar),
        Err(ErrorAceptar::SinComparar)
    );
    assert_eq!(informe(&mut almacen, con_sms('b')).cambios.certificado, SI);
}

#[test]
fn una_app_revisada_conserva_su_registro_aunque_falte_en_el_inventario() {
    let mut almacen = Memoria::nueva();
    informe(&mut almacen, app("pe.a", 'a'));
    let mut contradictoria = solicitud(vec![app("pe.a", 'b')]);
    contradictoria.inventario = Some(BTreeSet::new());
    let r = revisar(
        &Espia::default(),
        &SinIndicadores,
        &mut almacen,
        &SinGrafo,
        contradictoria,
    )
    .unwrap();
    assert_eq!(r.apps[0].cambios.certificado, SI);
}

#[test]
fn al_desinstalar_se_borra_el_registro_solo_con_inventario_completo() {
    let mut almacen = Memoria::nueva();
    let dos = vec![app("pe.a", 'a'), app("pe.b", 'a')];
    revisar(
        &Espia::default(),
        &SinIndicadores,
        &mut almacen,
        &SinGrafo,
        solicitud(dos),
    )
    .unwrap();
    // Revisión incremental sin inventario: no se sabe si «pe.b» sigue instalada.
    revisar(
        &Espia::default(),
        &SinIndicadores,
        &mut almacen,
        &SinGrafo,
        solicitud(vec![]),
    )
    .unwrap();
    assert_eq!(almacen.base().apps.len(), 2);
    let mut completa = solicitud(vec![]);
    completa.inventario = Some(BTreeSet::from([paquete("pe.a")]));
    revisar(
        &Espia::default(),
        &SinIndicadores,
        &mut almacen,
        &SinGrafo,
        completa,
    )
    .unwrap();
    assert_eq!(
        almacen.base().apps.keys().collect::<Vec<_>>(),
        [&paquete("pe.a")]
    );
    let mut casos = CasosDePrueba { borrados: false };
    borrar_datos(&mut almacen, &mut casos, &mut SinCache).unwrap();
    assert!(casos.borrados);
    assert_eq!(almacen.leer(), Ok(EstadoLineaBase::NoCreada));
}

#[test]
fn rechaza_apps_repetidas_y_exceso_de_apps() {
    let mut almacen = Memoria::nueva();
    let repetidas = solicitud(vec![app("pe.a", 'a'), app("pe.a", 'b')]);
    assert_eq!(
        revisar(
            &Espia::default(),
            &SinIndicadores,
            &mut almacen,
            &SinGrafo,
            repetidas
        ),
        Err(ErrorRevision::AppDuplicada)
    );
    let muchas = (0..=aplicacion::MAXIMO_APPS)
        .map(|n| app(&format!("pe.a{n}"), 'a'))
        .collect();
    assert_eq!(
        revisar(
            &Espia::default(),
            &SinIndicadores,
            &mut almacen,
            &SinGrafo,
            solicitud(muchas)
        ),
        Err(ErrorRevision::DemasiadasApps)
    );
    assert_eq!(almacen.leer(), Ok(EstadoLineaBase::NoCreada));
}

#[test]
fn la_linea_base_no_guarda_la_etiqueta() {
    let mut almacen = Memoria::nueva();
    cambios(&mut almacen, app("pe.a", 'a'));
    let bytes = escribir_linea_base(almacen.base()).unwrap();
    assert!(!String::from_utf8(bytes).unwrap().contains("Nombre privado"));
}

#[test]
fn la_linea_base_maxima_cabe_en_su_limite() {
    let mut base = LineaBase::default();
    let certificados: BTreeSet<_> = (0..16)
        .map(|n| HuellaSha256::desde_hex(&format!("{n:064x}")).unwrap())
        .collect();
    for n in 0..aplicacion::MAXIMO_APPS {
        let largo = paquete(&format!("a{n:04}.{}", "b".repeat(249)));
        let permiso = PermisoGuardado {
            declarado: Some(true),
            concedido: Some(false),
        };
        let visto = IniciadorVisto {
            paquete: largo.clone(),
            certificados: Some(certificados.clone()),
            del_sistema: Some(false),
            visto: hoy(),
        };
        let registro = RegistroApp {
            iniciadores: Some(Iniciadores {
                certificados: Some(certificados.clone()),
                primero: visto.clone(),
                ultimo: Some(visto),
            }),
            version_codigo: Some(u64::MAX),
            certificados: Some(certificados.clone()),
            instalador: Some(largo.clone()),
            origen: Some(OrigenVisto {
                origen: Origen::TiendaFabricante,
                certificados: Some(certificados.clone()),
                fecha: hoy(),
            }),
            permisos: Capacidad::TODOS.iter().map(|&c| (c, permiso)).collect(),
            ultima_revision: hoy(),
            cronologia: Cronologia::default(),
        };
        base.apps.insert(largo, registro);
    }
    let bytes = escribir_linea_base(&base).unwrap();
    assert_eq!(leer_linea_base(&bytes).unwrap(), base);
}

#[test]
fn una_linea_base_alterada_se_rechaza() {
    let mut almacen = Memoria::nueva();
    cambios(&mut almacen, app("pe.a", 'a'));
    let bytes = escribir_linea_base(almacen.base()).unwrap();
    assert_eq!(&leer_linea_base(&bytes).unwrap(), almacen.base());
    for corte in 0..bytes.len() {
        assert!(leer_linea_base(&bytes[..corte]).is_err(), "{corte}");
    }
    let mut con_espacio = bytes;
    con_espacio.push(b' ');
    assert_eq!(
        leer_linea_base(&con_espacio),
        Err(ErrorContrato::NoCanonico)
    );
}

fn acceso() -> impl Strategy<Value = Option<bool>> {
    prop::option::of(any::<bool>())
}

proptest! {
    /// Lo que se guarda se recupera idéntico.
    #[test]
    fn la_linea_base_ida_y_vuelta(
        apps in prop::collection::btree_map(
            "[a-z]{1,5}\\.[a-z]{1,5}",
            (any::<Option<u64>>(), 0..4_usize, prop::collection::vec((acceso(), acceso()), Capacidad::TODOS.len())),
            0..20,
        )
    ) {
        let mut base = LineaBase::default();
        for (nombre, (version_codigo, visto, accesos)) in apps {
            let permisos = Capacidad::TODOS.iter().zip(accesos)
                .map(|(&c, (declarado, concedido))| (c, PermisoGuardado { declarado, concedido }))
                .collect();
            base.apps.insert(paquete(&nombre), RegistroApp {
                iniciadores: None,
                version_codigo, certificados: None, instalador: None, permisos,
                origen: [Origen::Play, Origen::TiendaFabricante, Origen::Otro].get(visto).map(|&origen| OrigenVisto {
                    origen, certificados: None, fecha: hoy(),
                }),
                ultima_revision: hoy(),
                cronologia: Cronologia::default(),
            });
        }
        prop_assert_eq!(leer_linea_base(&escribir_linea_base(&base).unwrap()).unwrap(), base);
    }
}

struct CasosDePrueba {
    borrados: bool,
}

impl AlmacenCasos for CasosDePrueba {
    fn leer(&self) -> Result<EstadoCasos, ErrorAlmacen> {
        Err(ErrorAlmacen::Lectura)
    }
    fn guardar(&mut self, _: &Casos) -> Result<(), ErrorAlmacen> {
        Err(ErrorAlmacen::Escritura)
    }
    fn borrar(&mut self) -> Result<(), ErrorAlmacen> {
        self.borrados = true;
        Ok(())
    }
}
