//! Ataques a S10 y S11 que escribió un revisor independiente. Cada prueba afirma lo que promete la especificación.
#![allow(
    missing_docs,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic
)]
mod comun;
use aplicacion::contrato::{escribir_casos, leer_casos};
use aplicacion::*;
use comun::*;
use dominio::*;
use proptest::prelude::*;
use std::collections::{BTreeMap, BTreeSet};

const NO_SE: Valor = Lectura::NoComprobable(DUDA);
const LIMPIA: ObservacionRetirada = ObservacionRetirada {
    archivada: NO,
    con_accesos: NO,
    con_dueno: NO,
    otro_perfil: NO,
    dialogo: None,
};
const SIN: AccesosVistos = AccesosVistos {
    accesibilidad: NO,
    administrador: NO,
    notificaciones: NO,
    superposicion: NO,
};

#[derive(Default)]
struct Mem {
    bytes: Option<Vec<u8>>,
    escrituras: usize,
}
impl AlmacenCasos for Mem {
    fn leer(&self) -> Result<EstadoCasos, ErrorAlmacen> {
        Ok(self.bytes.as_deref().map_or(EstadoCasos::Ninguno, |b| {
            leer_casos(b).map_or(EstadoCasos::Danados, EstadoCasos::Disponibles)
        }))
    }
    fn guardar(&mut self, c: &Casos) -> Result<(), ErrorAlmacen> {
        self.escrituras += 1;
        self.bytes = Some(escribir_casos(c).unwrap());
        Ok(())
    }
    fn borrar(&mut self) -> Result<(), ErrorAlmacen> {
        self.bytes = None;
        Ok(())
    }
}
impl Mem {
    fn casos(&self) -> Casos {
        match self.leer().unwrap() {
            EstadoCasos::Disponibles(c) => c,
            EstadoCasos::Ninguno => Casos::new(),
            EstadoCasos::Danados => panic!("DAÑADOS: {}", self.texto()),
        }
    }
    fn texto(&self) -> String {
        String::from_utf8(self.bytes.clone().unwrap_or_default()).unwrap()
    }
}
fn hoy() -> Fecha {
    Fecha::desde_texto("2026-12-20").unwrap()
}
fn abrir(m: &mut Mem, i: &InformeRevision, n: &str, g: Guardado) -> Result<Caso, ErrorCaso> {
    abrir_caso(m, &PlanesActivos::de_laboratorio(), i, &paquete(n), g)
}
fn memoria(i: &InformeRevision, n: &str) -> Caso {
    caso_sin_guardar(
        &PlanesActivos::de_laboratorio(),
        i,
        &Casos::new(),
        &paquete(n),
    )
    .unwrap()
}
fn dar(c: &mut Caso, es: &[Evento]) {
    for e in es {
        c.aplicar(*e, hoy())
            .unwrap_or_else(|_| panic!("{e:?} en {:?}", c.paso()));
    }
}
fn rapida(t: &mut Telefono, dia: i64, apps: Vec<ObservacionApp>) -> RevisionRapida {
    let r = t.reglas.clone();
    revisar_senales(
        &r,
        &Indicadores,
        t,
        &motor::GRAFO,
        solicitud(&format!("2026-12-{dia:02}"), Some(mediodia(dia)), apps),
    )
    .unwrap()
}

// ---- S11
#[test]
fn s11_r06_quien_la_trajo_en_la_segunda_revision() {
    let mut t = Telefono::nuevo();
    let caso = memoria(
        &t.dia(1, vec![troyano("a.mala", "a.nav"), app("a.nav", &[])]),
        "a.mala",
    );
    rapida(&mut t, 5, vec![app("a.nav", &[])]);
    let dos =
        rapida(&mut t, 6, vec![app("a.nav", &[])]).comprobar_retirada(&caso, &LIMPIA, &Indicadores);
    assert_ne!(
        dos.resultado(),
        ResultadoRetirada::Resuelto,
        "el dropper sigue instalado"
    );
}
#[test]
fn s11_r09_se_quita_el_permiso_de_instalar() {
    let mut t = Telefono::nuevo();
    let mut m = Mem::default();
    let otra = || sin_origen(app("a.carga", &[]), DUDA);
    let v1 = con(troyano("a.mala", PLAY), &["instalar_apps.declarado"]);
    let i = t.dia(1, vec![v1, otra()]);
    abrir(&mut m, &i, "a.mala", Guardado::Aceptado).unwrap();
    let i = t.dia(3, vec![version(troyano("a.mala", PLAY), 2, 3), otra()]);
    actualizar_casos(&mut m, &i, Caducidad::PROPUESTA).unwrap();
    let caso = m.casos()[&paquete("a.mala")].clone();
    let r = rapida(&mut t, 5, vec![otra()]);
    let c = r.comprobar_retirada(&caso, &LIMPIA, &Indicadores);
    assert!(c.faltan.contains(&Falta::QuienInstalo));
}
#[test]
fn s11_r07_rota_su_firma() {
    let mut t = Telefono::nuevo();
    let mut m = Mem::default();
    let mut hermana = app("a.hermana", &[]);
    hermana.certificados_sha256 = Lectura::Presente(certificado("a.mala"));
    let i = t.dia(1, vec![troyano("a.mala", PLAY), hermana.clone()]);
    abrir(&mut m, &i, "a.mala", Guardado::Aceptado).unwrap();
    let mut v2 = version(troyano("a.mala", PLAY), 2, 3);
    v2.certificados_sha256 = Lectura::Presente(certificado("nueva"));
    v2.certificados_anteriores = Lectura::Presente(certificado("a.mala"));
    let i = t.dia(3, vec![v2, hermana.clone()]);
    actualizar_casos(&mut m, &i, Caducidad::PROPUESTA).unwrap();
    let caso = m.casos()[&paquete("a.mala")].clone();
    let c = rapida(&mut t, 5, vec![hermana]).comprobar_retirada(&caso, &LIMPIA, &Indicadores);
    assert_ne!(c.resultado(), ResultadoRetirada::Resuelto);
}
#[test]
fn s11_r04_no_se_leyo_si_era_del_sistema() {
    let mut t = Telefono::nuevo();
    let mala = duda(app("espia.b", &[]), "app.app_del_sistema");
    let mut m = Mem::default();
    let i = t.dia(1, vec![mala, app("a.otra", &[])]);
    abrir(&mut m, &i, "espia.b", Guardado::Aceptado).unwrap();
    // Después sí se lee: es del sistema.
    let i = t.dia(
        3,
        vec![
            con(app("espia.b", &[]), &["app.app_del_sistema"]),
            app("a.otra", &[]),
        ],
    );
    actualizar_casos(&mut m, &i, Caducidad::PROPUESTA).unwrap();
    let mut caso = m.casos()[&paquete("espia.b")].clone();
    let c = rapida(&mut t, 5, vec![app("a.otra", &[])]).comprobar_retirada(
        &caso,
        &LIMPIA,
        &Indicadores,
    );
    dar(&mut caso, &[Evento::PresenciaObservada(c.presencia())]);
    assert_ne!(c.resultado(), ResultadoRetirada::Resuelto);
}
#[test]
fn s11_r02_sin_hora_del_dialogo() {
    let mut t = Telefono::nuevo();
    let i = t.dia(1, vec![troyano("a.mala", PLAY)]);
    let mut caso = memoria(&i, "a.mala");
    dar(
        &mut caso,
        &[
            Evento::ConexionCortada,
            Evento::BancoAvisado,
            Evento::EvidenciaOmitida,
            Evento::AccesosObservados {
                vistos: SIN,
                segun_la_persona: false,
            },
            Evento::DialogoCerrado,
        ],
    );
    let c = rapida(&mut t, 2, vec![troyano("a.mala", PLAY)]).comprobar_retirada(
        &caso,
        &LIMPIA,
        &Indicadores,
    );
    dar(&mut caso, &[Evento::PresenciaObservada(c.presencia())]);
    assert_eq!(
        caso.progreso().intentos,
        0,
        "una revisión vieja no es un intento"
    );
}
#[test]
fn s10_r15_app_del_sistema_desactivada() {
    let mut t = Telefono::nuevo();
    let mala = || con(app("espia.b", &[]), &["app.app_del_sistema"]);
    let mut caso = memoria(&t.dia(1, vec![mala()]), "espia.b");
    let mut apagada = mala();
    apagada.instalacion.habilitada = Lectura::Presente(false);
    let c = rapida(&mut t, 5, vec![apagada]).comprobar_retirada(&caso, &LIMPIA, &Indicadores);
    dar(
        &mut caso,
        &[
            Evento::AyudaRecibida,
            Evento::OtroTelefonoListo,
            Evento::EvidenciaOmitida,
        ],
    );
    assert!(c.desactivada && c.texto().contains("desactivada"));
    dar(
        &mut caso,
        &[
            Evento::AccesosObservados {
                vistos: SIN,
                segun_la_persona: false,
            },
            Evento::DialogoCerrado,
            Evento::PresenciaObservada(c.presencia()),
        ],
    );
    assert_eq!(
        (caso.paso(), caso.progreso().intentos),
        (Paso::Comprobar, 0)
    );
    dar(&mut caso, &[Evento::ConstaDesactivada]);
    // Mirarla otra vez no la da por vuelta.
    dar(
        &mut caso,
        &[Evento::PresenciaObservada(SI), Evento::CuentasRevisadas],
    );
    assert_eq!(caso.progreso().cierre, Some(Cierre::Desactivada));
}

// ---- S10
#[test]
fn s10_r32_guiada_no_se_conserva() {
    let mut caso = memoria(&una_vez(vec![app("doble.b", &[])]), "doble.b");
    dar(
        &mut caso,
        &[
            Evento::LaReconoce,
            Evento::LaPidio(Quien::Desconocido),
            Evento::AyudaRecibida,
            Evento::BancoAvisado,
            Evento::ConexionCortada,
        ],
    );
    assert_eq!(
        caso.aplicar(Evento::Conservar, hoy()),
        Err(EventoFueraDeLugar)
    );
    // Pedir ayuda otra vez no lo borra.
    dar(&mut caso, &[Evento::NecesitaAyuda, Evento::AyudaRecibida]);
    assert_eq!(
        caso.aplicar(Evento::Conservar, hoy()),
        Err(EventoFueraDeLugar)
    );
    assert_ne!(
        caso.progreso().cierre,
        Some(Cierre::Conservada),
        "R32: solo se conserva si nadie se la pidió"
    );
}
#[test]
fn s10_r32_troyano_conservado_pregunta() {
    let mut caso = memoria(&una_vez(vec![troyano("a.b", "a.nav")]), "a.b");
    dar(
        &mut caso,
        &[
            Evento::ConexionCortada,
            Evento::BancoAvisado,
            Evento::Conservar,
        ],
    );
    assert_eq!(caso.paso(), Paso::QuienLaPidio);
    let mut suya = caso.clone();
    dar(&mut suya, &[Evento::LaPidio(Quien::Nadie)]);
    assert_eq!(suya.progreso().cierre, Some(Cierre::Conservada));
    dar(&mut caso, &[Evento::LaPidio(Quien::Desconocido)]);
    assert_eq!(caso.paso(), Paso::PedirAyuda);
}
#[test]
fn s10_r23_el_temor_no_se_guarda() {
    let mut m = Mem::default();
    let i = una_vez(vec![troyano("a.b", "a.nav")]);
    abrir(&mut m, &i, "a.b", Guardado::SinPreguntar).unwrap();
    actualizar_casos(
        &mut m,
        &una_vez(vec![con(
            troyano("a.b", "a.nav"),
            &["app.sin_icono_visible"],
        )]),
        Caducidad::PROPUESTA,
    )
    .unwrap();
    avanzar_grupo(&mut m, &[paquete("a.b")].into(), Evento::Teme(true), hoy()).unwrap();
    assert!(!m.texto().contains("teme"));
}
#[test]
fn s10_r23_reabrir_avisa() {
    let mut m = Mem::default();
    let i = una_vez(vec![troyano("a.b", "a.nav")]);
    abrir(&mut m, &i, "a.b", Guardado::SinPreguntar).unwrap();
    for e in [
        Evento::ConexionCortada,
        Evento::BancoAvisado,
        Evento::PresenciaObservada(NO),
        Evento::EvidenciaOmitida,
        Evento::CuentasRevisadas,
    ] {
        avanzar_caso(&mut m, &paquete("a.b"), e, hoy()).unwrap();
    }
    let n = m.escrituras;
    let i = una_vez(vec![con(
        troyano("a.b", "a.nav"),
        &["app.sin_icono_visible"],
    )]);
    actualizar_casos(&mut m, &i, Caducidad::PROPUESTA).unwrap();
    let c = &m.casos()[&paquete("a.b")];
    assert!(m.escrituras > n && c.plan().avisos.contains(&AvisoPlan::SeGuardaAqui));
}
struct Nada;
impl CatalogoIndicadores for Nada {
    fn version(&self) -> u64 {
        1
    }
    fn comparar(&self, _: &ObservacionApp) -> Coincidencias {
        Indicadores.comparar(&app("z.z", &[]))
    }
    fn es_certificado_publico(&self, _: &HuellaSha256) -> bool {
        false
    }
}
#[test]
fn s10_r23_pasa_a_doble_uso_y_avisa() {
    let mut t = Telefono::nuevo();
    let r = t.reglas.clone();
    let mut hallado = false;
    for a in [
        acc_03("doble.b", "a.nav"),
        app("doble.b", &["accesibilidad.activo"]),
        servicio(
            por(app("doble.b", &["accesibilidad.activo"]), "a.nav"),
            &TODO_EL_CONTROL,
        ),
    ] {
        let i = revisar(
            &r,
            &Nada,
            &mut t,
            &motor::GRAFO,
            solicitud("2026-12-20", Some(mediodia(20)), vec![a.clone()]),
        )
        .unwrap();
        let mut m = Mem::default();
        if abrir(&mut m, &i, "doble.b", Guardado::SinPreguntar).is_err() {
            continue;
        }
        let i2 = una_vez(vec![a]);
        actualizar_casos(&mut m, &i2, Caducidad::PROPUESTA).unwrap();
        let d = m.casos()[&paquete("doble.b")].clone();
        let clases: Vec<_> = i2.apps[0]
            .resultado
            .hallazgos
            .iter()
            .map(|h| h.clasificacion)
            .collect();
        if clases.iter().any(|c| c.puede_haber_alguien())
            && !d.plan().avisos.contains(&AvisoPlan::SeGuardaAqui)
        {
            hallado = true;
        }
    }
    assert!(
        !hallado,
        "puede haber alguien y no se avisa de que está guardado"
    );
}
#[test]
fn s10_r08_ilegible_no_desaparece() {
    let espia = duda(
        con(
            app("espia.b", &["accesibilidad.activo"]),
            &["administrador.declarado"],
        ),
        "administrador.concedido",
    );
    let mut caso = memoria(&una_vez(vec![espia]), "espia.b");
    dar(
        &mut caso,
        &[
            Evento::AyudaRecibida,
            Evento::OtroTelefonoListo,
            Evento::EvidenciaOmitida,
        ],
    );
    dar(
        &mut caso,
        &[Evento::AccesosObservados {
            vistos: AccesosVistos {
                accesibilidad: SI,
                administrador: NO_SE,
                ..SIN
            },
            segun_la_persona: true,
        }],
    );
    assert!(
        caso.accesos_por_quitar()
            .iter()
            .any(|a| a.acceso == AccesoRetirable::Administrador),
        "R08: se muestra como «compruébalo tú»"
    );
}
#[test]
fn s10_r16_retirada_ya_no_esta_bloqueada() {
    let mut caso = memoria(&una_vez(vec![app("espia.b", &[])]), "espia.b");
    dar(
        &mut caso,
        &[
            Evento::AyudaRecibida,
            Evento::OtroTelefonoListo,
            Evento::EvidenciaOmitida,
        ],
    );
    for _ in 0..3 {
        dar(
            &mut caso,
            &[Evento::AccesosObservados {
                vistos: AccesosVistos {
                    accesibilidad: SI,
                    ..SIN
                },
                segun_la_persona: true,
            }],
        );
    }
    dar(&mut caso, &[Evento::PresenciaObservada(NO)]);
    assert_eq!(caso.plan().bloqueo, None);
}

// ---- Grupo
#[test]
fn s10_r20_instalador_con_aviso_sin_caso() {
    let i = una_vez(vec![troyano("a.b", "z.trae"), troyano("z.trae", "a.nav")]);
    let mut m = Mem::default();
    abrir(&mut m, &i, "a.b", Guardado::Aceptado).unwrap();
    let z = paquete("z.trae");
    let p = plan_de_grupo(
        &i,
        &m.casos(),
        &[paquete("a.b"), z.clone()].into(),
        &[(z.clone(), SobreElInstalador::LaReconoce)].into(),
    );
    assert_eq!(p.instaladores[&z], InstaladorDelGrupo::ConAviso);
}
#[test]
fn s10_r20_ayuda_comun_con_salida() {
    let i = una_vez(vec![
        troyano("a.b", "z.trae"),
        app("z.trae", &["instalar_apps.concedido"]),
    ]);
    let mut m = Mem::default();
    abrir(&mut m, &i, "a.b", Guardado::Aceptado).unwrap();
    let g: BTreeSet<_> = [paquete("a.b")].into();
    let r: BTreeMap<_, _> = [(paquete("z.trae"), SobreElInstalador::NoLaReconoce)].into();
    for e in [Evento::ConexionCortada, Evento::BancoAvisado] {
        avanzar_grupo(&mut m, &g, e, hoy()).unwrap();
    }
    // Al no reconocerla, la app pide ayuda en los casos del grupo.
    avanzar_grupo(&mut m, &g, Evento::NecesitaAyuda, hoy()).unwrap();
    let antes = plan_de_grupo(&i, &m.casos(), &g, &r);
    assert_eq!(antes.comunes, [Paso::PedirAyuda]);
    let e = avanzar_grupo(&mut m, &g, Evento::AyudaRecibida, hoy());
    let p = plan_de_grupo(&i, &m.casos(), &g, &r);
    let sin = una_vez(vec![troyano("a.b", "z.trae"), app("z.trae", &[])]);
    let q = plan_de_grupo(&sin, &m.casos(), &g, &r);
    assert!(e.is_ok(), "la ayuda común no se puede dar por recibida");
    assert!(!p.comunes.contains(&Paso::PedirAyuda));
    let instalar = |p: &PlanDeGrupo| {
        p.por_app
            .iter()
            .any(|p| p.paso == PasoConcreto::QuitarInstalacion)
    };
    assert!(
        instalar(&p) && !instalar(&q),
        "sin el permiso no hay nada que quitar"
    );
}
#[test]
fn s10_r19_el_banco_de_otra_app() {
    let mut m = Mem::default();
    let i = una_vez(vec![troyano("a.a", PLAY)]);
    abrir(&mut m, &i, "a.a", Guardado::Aceptado).unwrap();
    for e in [Evento::ConexionCortada, Evento::BancoAvisado] {
        avanzar_caso(&mut m, &paquete("a.a"), e, hoy()).unwrap();
    }
    let i = una_vez(vec![troyano("a.a", PLAY), troyano("a.b", "a.a")]);
    abrir(&mut m, &i, "a.b", Guardado::Aceptado).unwrap();
    let p = plan_de_grupo(
        &i,
        &m.casos(),
        &[paquete("a.a"), paquete("a.b")].into(),
        &BTreeMap::new(),
    );
    let b = m.casos()[&paquete("a.b")].paso();
    assert!(!p.comunes.is_empty() || !matches!(b, Paso::CortarConexion | Paso::LlamarAlBanco));
}
#[test]
fn s10_r20_instalador_conservado() {
    let i = una_vez(vec![troyano("a.b", "z.trae"), troyano("z.trae", "a.nav")]);
    let mut m = Mem::default();
    abrir(&mut m, &i, "z.trae", Guardado::Aceptado).unwrap();
    for e in [
        Evento::ConexionCortada,
        Evento::BancoAvisado,
        Evento::Conservar,
    ] {
        avanzar_caso(&mut m, &paquete("z.trae"), e, hoy()).unwrap();
    }
    abrir(&mut m, &i, "a.b", Guardado::Aceptado).unwrap();
    let z = paquete("z.trae");
    let p = plan_de_grupo(
        &i,
        &m.casos(),
        &[paquete("a.b"), z.clone()].into(),
        &BTreeMap::new(),
    );
    assert_eq!(p.instaladores[&z], InstaladorDelGrupo::ConAviso);
}

// ---- Propiedades
#[derive(Debug, Clone)]
enum Op {
    Ev(usize, Evento),
    Rev(usize),
    Evid(usize),
    Abrir(usize),
    Retomar(usize, Valor),
    Grupo(Evento),
}
fn valor() -> impl Strategy<Value = Valor> {
    prop_oneof![Just(SI), Just(NO), Just(NO_SE)]
}
fn evento() -> impl Strategy<Value = Evento> {
    use Evento::*;
    prop_oneof![
        4 => prop::sample::select(vec![LaReconoce, NoLaReconoce, AyudaRecibida, ConexionCortada, BancoAvisado, OtroTelefonoListo, SinOtroTelefono, AceptaGuardar, EvidenciaOmitida, EvidenciaEntregada, DialogoCerrado, DiceQueNoEsta, ConstaDesactivada, CuentasRevisadas, NecesitaAyuda, Conservar, SeguridadSeEncarga]),
        1 => any::<bool>().prop_map(Teme),
        1 => any::<bool>().prop_map(HayAlguien),
        1 => prop::sample::select(Quien::TODOS).prop_map(LaPidio),
        1 => prop::sample::select(MotivoBloqueo::TODOS).prop_map(NoSePuede),
        1 => valor().prop_map(PresenciaObservada),
        2 => (valor(), valor(), valor(), any::<bool>()).prop_map(|(a, b, c, d)| AccesosObservados { vistos: AccesosVistos { accesibilidad: a, administrador: b, notificaciones: c, superposicion: NO }, segun_la_persona: d }),
    ]
}
const NOMBRES: [&str; 3] = ["a.b", "doble.b", "espia.b"];
fn informes() -> &'static Vec<InformeRevision> {
    static I: std::sync::LazyLock<Vec<InformeRevision>> = std::sync::LazyLock::new(|| {
        let s = |a: ObservacionApp| con(a, &["app.app_del_sistema"]);
        vec![
            una_vez(vec![
                troyano("a.b", "a.nav"),
                app("doble.b", &[]),
                app("espia.b", &[]),
            ]),
            una_vez(vec![
                app("a.b", &[]),
                acc_03("doble.b", "a.nav"),
                troyano("espia.b", "a.b"),
            ]),
            una_vez(vec![
                con(troyano("a.b", "a.nav"), &["app.sin_icono_visible"]),
                troyano("doble.b", "a.b"),
            ]),
            una_vec_sistema(s),
            una_vez(vec![]),
            una_vez(vec![
                duda(troyano("a.b", "a.nav"), "app.sin_icono_visible"),
                version(app("doble.b", &["administrador.activo"]), 3, 5),
            ]),
            una_vez(vec![acc_03("a.b", "a.nav")]),
        ]
    });
    &I
}
fn una_vec_sistema(s: impl Fn(ObservacionApp) -> ObservacionApp) -> InformeRevision {
    una_vez(vec![s(app("espia.b", &[])), s(app("doble.b", &[]))])
}
fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        8 => (0usize..3, evento()).prop_map(|(a, e)| Op::Ev(a, e)),
        2 => (0usize..7).prop_map(Op::Rev),
        1 => (0usize..3).prop_map(Op::Evid),
        1 => (0usize..3).prop_map(Op::Abrir),
        1 => (0usize..3, valor()).prop_map(|(a, v)| Op::Retomar(a, v)),
        1 => evento().prop_map(Op::Grupo),
    ]
}
/// Con sus eventos se sale siempre: sin ayuda de Seguridad no; con ella, sí.
fn tiene_salida(mut c: Caso) -> bool {
    for _ in 0..3 {
        for e in [
            Evento::Teme(false),
            Evento::NoLaReconoce,
            Evento::ConexionCortada,
            Evento::BancoAvisado,
            Evento::AyudaRecibida,
            Evento::OtroTelefonoListo,
            Evento::EvidenciaOmitida,
            Evento::AccesosObservados {
                vistos: SIN,
                segun_la_persona: true,
            },
            Evento::DialogoCerrado,
            Evento::DiceQueNoEsta,
            Evento::CuentasRevisadas,
        ] {
            let _ = c.aplicar(e, hoy());
        }
    }
    c.paso() == Paso::Cerrado
}
proptest! {
    #[test]
    fn s10_r22_todo_junto(inicio in 0usize..7, ops in prop::collection::vec(op(), 0..30)) {
        let mut m = Mem::default();
        let mut actual = &informes()[inicio];
        for n in NOMBRES { let _ = abrir(&mut m, actual, n, Guardado::Aceptado); }
        let todas: BTreeSet<_> = NOMBRES.iter().map(|n| paquete(n)).collect();
        for op in ops {
            match op.clone() {
                Op::Ev(a, e) => { let _ = avanzar_caso(&mut m, &paquete(NOMBRES[a]), e, hoy()); }
                Op::Rev(i) => { actual = &informes()[i]; prop_assert!(actualizar_casos(&mut m, actual, Caducidad::PROPUESTA).is_ok()); }
                Op::Evid(a) => { let _ = guardar_evidencia(&mut m, actual, &paquete(NOMBRES[a])); }
                Op::Abrir(a) => { let _ = abrir(&mut m, actual, NOMBRES[a], Guardado::Aceptado); }
                Op::Retomar(a, v) => { let _ = retomar_caso(&mut m, &paquete(NOMBRES[a]), v, SIN, hoy()); }
                Op::Grupo(e) => { let _ = avanzar_grupo(&mut m, &todas, e, hoy()); }
            }
            let leidos = m.leer().unwrap();
            prop_assert!(leidos != EstadoCasos::Danados, "dañados tras {op:?}: {}", m.texto());
            let casos = if let EstadoCasos::Disponibles(casos) = leidos { casos } else { Casos::new() };
            for c in casos.values() {
                let p = c.progreso();
                let h = |x| p.hechos.contains(&x);
                if matches!(c.paso(), Paso::QuitarAccesos | Paso::Desinstalar | Paso::Comprobar) {
                    prop_assert!(!p.camino.troyano() || h(Paso::CortarConexion) && h(Paso::LlamarAlBanco));
                    prop_assert!(p.camino.ruta() == Ruta::Troyano || h(Paso::PedirAyuda));
                }
                prop_assert!(!(p.del_sistema && p.cierre == Some(Cierre::Retirada)));
                let _ = c.plan();
            }
            let _ = plan_de_grupo(actual, &casos, &todas, &BTreeMap::new());
        }
        for c in m.casos().values() {
            prop_assert!(tiene_salida(c.clone()), "atrapado {c:?}");
        }
    }
    /// JSON tocado: cualquier cambio da error o un caso usable, nunca pánico.
    #[test]
    fn s10_r22_json_tocado(inicio in 0usize..7, eventos in prop::collection::vec((0usize..3, evento()), 0..20), cambios in prop::collection::vec((any::<prop::sample::Index>(), prop::sample::select(b"0123456789truefalsn\"{}[],:_-".to_vec())), 1..3), despues in prop::collection::vec(evento(), 0..10)) {
        let mut m = Mem::default();
        for n in NOMBRES { let _ = abrir(&mut m, &informes()[inicio], n, Guardado::Aceptado); }
        for (a, e) in eventos { let _ = avanzar_caso(&mut m, &paquete(NOMBRES[a]), e, hoy()); }
        if let Some(b) = &mut m.bytes { for (i, c) in cambios { let i = i.index(b.len()); b[i] = c; } }
        if let EstadoCasos::Disponibles(casos) = m.leer().unwrap() {
            for i in informes() { let _ = actualizar_casos(&mut m, i, Caducidad::PROPUESTA); }
            for n in casos.keys() { for e in &despues { let _ = avanzar_caso(&mut m, n, *e, hoy()); } }
            prop_assert!(m.leer().unwrap() != EstadoCasos::Danados);
        }
    }
}
