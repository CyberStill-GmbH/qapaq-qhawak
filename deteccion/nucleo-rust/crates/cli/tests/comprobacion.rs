//! Qué queda después de retirar una app (S11).
#![allow(missing_docs, clippy::unwrap_used, clippy::indexing_slicing)]

mod comun;

use std::collections::BTreeSet;

use aplicacion::*;
use comun::*;
use dominio::*;
use proptest::prelude::*;

const LIMPIA: ObservacionRetirada = ObservacionRetirada {
    archivada: NO,
    con_accesos: NO,
    con_dueno: NO,
    otro_perfil: NO,
    dialogo: None,
};
const NO_SE: Valor = Lectura::NoComprobable(DUDA);

fn caso(informe: &InformeRevision, nombre: &str) -> Caso {
    let planes = PlanesActivos::de_laboratorio();
    caso_sin_guardar(&planes, informe, &Casos::new(), &paquete(nombre)).unwrap()
}

fn rapida(t: &mut Telefono, solicitud: SolicitudRevision) -> RevisionRapida {
    let reglas = t.reglas.clone();
    revisar_senales(&reglas, &Indicadores, t, &motor::GRAFO, solicitud).unwrap()
}

/// Un teléfono con la app mala el día 1 y, el 5, sin ella y con estas otras.
struct Escena {
    antes: Vec<ObservacionApp>,
    despues: Vec<ObservacionApp>,
    retirada: ObservacionRetirada,
    con_lista: bool,
    /// Instaladas que no se llegan a leer.
    sin_leer: Vec<Paquete>,
}

impl Escena {
    fn nueva(despues: Vec<ObservacionApp>) -> Self {
        let mut antes = vec![mala()];
        antes.extend(
            despues
                .iter()
                .filter(|a| a.paquete.texto() != "a.mala")
                .cloned(),
        );
        Self {
            antes,
            despues,
            retirada: LIMPIA,
            con_lista: true,
            sin_leer: vec![],
        }
    }

    fn comprobar(&self) -> Comprobacion {
        self.con_caso(|_| {})
    }

    fn con_caso(&self, cambiar: impl Fn(&mut Caso)) -> Comprobacion {
        let mut t = Telefono::nuevo();
        let mut caso = caso(&t.dia(1, self.antes.clone()), "a.mala");
        cambiar(&mut caso);
        let mut s = solicitud("2026-12-05", Some(mediodia(5)), self.despues.clone());
        s.inventario = s.inventario.filter(|_| self.con_lista);
        if let Some(lista) = &mut s.inventario {
            lista.extend(self.sin_leer.iter().cloned());
        }
        rapida(&mut t, s).comprobar_retirada(&caso, &self.retirada, &Indicadores)
    }
}

/// TRO-01. No declara que instale apps.
fn mala() -> ObservacionApp {
    troyano("a.mala", "a.nav")
}

fn tipos(c: &Comprobacion, nombre: &str) -> Vec<TipoResto> {
    let resto = c.restos.iter().find(|r| r.paquete.texto() == nombre);
    resto.map_or_else(Vec::new, |r| r.tipos.iter().copied().collect())
}

use ResultadoRetirada::{ConRestos, NoComprobable, Resuelto, SiguePresente};

#[test]
fn s11_r01_cuatro_resultados() {
    let otra = || app("a.otra", &[]);
    assert_eq!(
        Escena::nueva(vec![otra()]).comprobar().resultado(),
        Resuelto
    );
    let trajo = por(otra(), "a.mala");
    assert_eq!(
        Escena::nueva(vec![trajo]).comprobar().resultado(),
        ConRestos
    );
    let sigue = Escena::nueva(vec![otra(), mala()]).comprobar();
    assert_eq!(sigue.resultado(), SiguePresente);
    let mut sin_lista = Escena::nueva(vec![otra()]);
    sin_lista.con_lista = false;
    assert_eq!(sin_lista.comprobar().resultado(), NoComprobable);
}

#[test]
fn s11_r02_lista_incompleta() {
    let mut e = Escena::nueva(vec![app("a.otra", &[])]);
    e.con_lista = false;
    let c = e.comprobar();
    assert!(c.faltan.contains(&Falta::ListaIncompleta));
    assert!(matches!(c.presencia(), Lectura::NoComprobable(_)));
}

#[test]
fn s11_r02_revision_anterior_no_cuenta() {
    // Se revisó antes de desinstalarla: verla no es un intento fallido.
    for despues in [vec![mala()], vec![app("a.otra", &[])]] {
        let mut e = Escena::nueva(despues);
        e.retirada.dialogo = Some(mediodia(6));
        let c = e.comprobar();
        assert_eq!(c.resultado(), NoComprobable);
        assert!(matches!(c.presencia(), Lectura::NoComprobable(_)));
        e.retirada.dialogo = Some(mediodia(4));
        assert_ne!(e.comprobar().resultado(), NoComprobable);
    }
}

#[test]
fn s11_r03_accesos_vivos() {
    for valor in [SI, NO_SE] {
        let mut e = Escena::nueva(vec![app("a.otra", &[])]);
        e.retirada.con_accesos = valor;
        let c = e.comprobar();
        assert_eq!(c.resultado(), NoComprobable);
        assert!(c.faltan.contains(&Falta::AccesosVivos));
        assert!(matches!(c.presencia(), Lectura::NoComprobable(_)));
    }
}

#[test]
fn s11_r04_con_administracion() {
    for (valor, esperado) in [(NO, Resuelto), (SI, NoComprobable), (NO_SE, NoComprobable)] {
        let mut e = Escena::nueva(vec![app("a.otra", &[])]);
        e.retirada.con_dueno = valor;
        let c = e.comprobar();
        assert_eq!(c.resultado(), esperado);
        assert_eq!(c.presencia() == NO, esperado == Resuelto);
    }
}

#[test]
fn s11_r04_venia_con_el_telefono() {
    let mut e = Escena::nueva(vec![app("a.otra", &[])]);
    // Solo la señala lo que se sabe de ella, no su comportamiento.
    let mut sistema = app("espia.b", &[]);
    sistema.senales.fijar(senal("app.app_del_sistema"), SI);
    e.antes = vec![sistema];
    let mut t = Telefono::nuevo();
    let caso = caso(&t.dia(1, e.antes.clone()), "espia.b");
    let s = solicitud("2026-12-05", Some(mediodia(5)), e.despues.clone());
    let c = rapida(&mut t, s).comprobar_retirada(&caso, &LIMPIA, &Indicadores);
    assert_eq!(c.resultado(), NoComprobable);
    assert!(c.faltan.contains(&Falta::DelSistema));
}

#[test]
fn s11_r05_archivada() {
    let mut e = Escena::nueva(vec![app("a.otra", &[])]);
    e.retirada.archivada = SI;
    let c = e.comprobar();
    assert_eq!(c.resultado(), ConRestos);
    assert_eq!(tipos(&c, "a.mala"), [TipoResto::Archivada]);
    assert!(c.restos[0].que_hacer().contains("Termina de borrarla"));
    // La app ya no puede hacer nada: el plan sigue.
    assert_eq!(c.presencia(), NO);
    e.retirada.archivada = NO_SE;
    let c = e.comprobar();
    assert_eq!(c.resultado(), NoComprobable);
    assert!(c.faltan.contains(&Falta::Archivada));
}

#[test]
fn s11_r06_apps_que_instalo() {
    let hoy = por(app("a.hoy", &[]), "a.mala");
    // En Android 10 no hay iniciador.
    let mut en_10 = app("a.diez", &[]);
    en_10.instalador = Lectura::Presente(paquete("a.mala"));
    en_10.iniciador = Lectura::NoComprobable(Motivo::VersionAndroid);
    // Al desinstalarla, Android deja de decirlo. La línea base lo recuerda.
    let olvidada = sin_origen(app("a.recordada", &[]), Motivo::RestringidoPorSistema);
    let mut e = Escena::nueva(vec![hoy, en_10, olvidada]);
    e.antes = vec![
        mala(),
        por(app("a.recordada", &[]), "a.mala"),
        app("a.hoy", &[]),
    ];
    let c = e.comprobar();
    for nombre in ["a.hoy", "a.diez", "a.recordada"] {
        assert_eq!(tipos(&c, nombre), [TipoResto::LaInstalo], "{nombre}");
    }
    assert_eq!(c.resultado(), ConRestos);
}

#[test]
fn s11_r06_quien_la_trajo_sigue_ahi() {
    let nav = || app("a.nav", &[]);
    let c = Escena::nueva(vec![nav()]).comprobar();
    assert_eq!(tipos(&c, "a.nav"), [TipoResto::LaTrajo]);
    assert_eq!(c.resultado(), ConRestos);
    // Si es una app del teléfono, instala muchas cosas y no dice nada.
    let mut sistema = nav();
    sistema.senales.fijar(senal("app.app_del_sistema"), SI);
    assert_eq!(
        Escena::nueva(vec![sistema]).comprobar().resultado(),
        Resuelto
    );
    // Si no se recuerda quién fue, se dice.
    let mut e = Escena::nueva(vec![app("a.otra", &[])]);
    e.antes = vec![app("espia.b", &[]), app("a.otra", &[])];
    let mut t = Telefono::nuevo();
    let caso = caso(&t.dia(1, e.antes.clone()), "espia.b");
    let mut otro = Telefono::nuevo();
    let s = solicitud("2026-12-05", Some(mediodia(5)), e.despues.clone());
    let c = rapida(&mut otro, s).comprobar_retirada(&caso, &LIMPIA, &Indicadores);
    assert!(c.faltan.contains(&Falta::QuienLaTrajo));
}

/// Con el certificado de «a.mala» marcado como público.
struct Publico;
impl CatalogoIndicadores for Publico {
    fn version(&self) -> u64 {
        1
    }
    fn comparar(&self, app: &ObservacionApp) -> Coincidencias {
        Indicadores.comparar(app)
    }
    fn es_certificado_publico(&self, h: &HuellaSha256) -> bool {
        certificado("a.mala").contains(h)
    }
}

#[test]
fn s11_r07_misma_firma() {
    let mut hermana = app("a.hermana", &[]);
    hermana.certificados_sha256 = Lectura::Presente(certificado("a.mala"));
    let e = Escena::nueva(vec![hermana.clone(), app("a.otra", &[])]);
    let c = e.comprobar();
    assert_eq!(tipos(&c, "a.hermana"), [TipoResto::MismaFirma]);
    assert_eq!(c.restos.len(), 1);
    // Una firma que usa mucha gente no une a nadie, y tampoco deja buscar.
    let mut t = Telefono::nuevo();
    let caso = caso(&t.dia(1, vec![mala()]), "a.mala");
    let s = solicitud("2026-12-05", Some(mediodia(5)), vec![hermana]);
    let c = rapida(&mut t, s).comprobar_retirada(&caso, &LIMPIA, &Publico);
    assert!(c.restos.is_empty());
    assert_eq!(c.faltan, [Falta::SuFirma].into());
}

#[test]
fn s11_r08_un_resto_no_es_malware() {
    let mut del_sistema = por(app("a.sistema", &[]), "a.mala");
    del_sistema.senales.fijar(senal("app.app_del_sistema"), SI);
    let c = Escena::nueva(vec![
        troyano("a.aviso", "a.mala"),
        por(app("a.nada", &[]), "a.mala"),
        del_sistema,
    ])
    .comprobar();
    let que = |nombre: &str| {
        let resto = c.restos.iter().find(|r| r.paquete.texto() == nombre);
        resto.unwrap().que_hacer()
    };
    assert!(que("a.aviso").contains("su propio aviso"));
    assert!(que("a.nada").contains("¿La reconoces?") && que("a.nada").contains("ayuda"));
    assert!(que("a.sistema").contains("no hace falta tocarla"));
    for texto in c
        .restos
        .iter()
        .map(|r| r.que_hacer())
        .chain(TipoResto::TODOS.iter().map(|t| t.descripcion()))
    {
        let texto = texto.to_lowercase();
        for palabra in ["desinst", "malware", "virus", "espía", "troyano"] {
            assert!(!texto.contains(palabra), "{texto}");
        }
    }
}

#[test]
fn s11_r09_lo_que_falta_se_dice() {
    let resto = || por(app("a.resto", &[]), "a.mala");
    let ver = |c: Comprobacion, falta| {
        assert_eq!(c.resultado(), NoComprobable);
        assert_eq!(c.faltan, [falta].into());
        assert_eq!(tipos(&c, "a.resto"), [TipoResto::LaInstalo], "{falta:?}");
    };
    let mut sin_firma = app("a.otra", &[]);
    sin_firma.certificados_sha256 = NO_SE_FIRMA;
    ver(
        Escena::nueva(vec![resto(), sin_firma]).comprobar(),
        Falta::FirmasDeOtras,
    );
    let mut sin_leer = Escena::nueva(vec![resto()]);
    sin_leer.sin_leer = vec![paquete("a.muda")];
    ver(sin_leer.comprobar(), Falta::AppsSinLeer);
    // La retirada podía instalar, y de otra no se sabe quién la puso.
    let instaladora = || con(mala(), &["instalar_apps.declarado"]);
    let huerfana = || sin_origen(app("a.huerfana", &[]), DUDA);
    let mut e = Escena::nueva(vec![resto(), huerfana()]);
    e.antes[0] = instaladora();
    ver(e.comprobar(), Falta::QuienInstalo);
    // Con el instalador de Android, consta Android: no falta un dato, pero se dice.
    let mut a_mano = por(app("a.mano", &[]), "a.android");
    a_mano.senales.fijar(senal("app.iniciador_del_sistema"), SI);
    let mut android = app("a.android", &[]);
    android.senales.fijar(senal("app.app_del_sistema"), SI);
    let mut e = Escena::nueva(vec![a_mano, android]);
    e.antes[0] = instaladora();
    let c = e.comprobar();
    assert_eq!(c.resultado(), Resuelto);
    assert!(c.avisos.contains(&AvisoComprobacion::PudoInstalarOtras));
}

const NO_SE_FIRMA: Lectura<BTreeSet<HuellaSha256>> = Lectura::NoComprobable(DUDA);

#[test]
fn s11_r09_sin_permiso_de_instalar() {
    let huerfana = sin_origen(app("a.huerfana", &[]), DUDA);
    let c = Escena::nueva(vec![huerfana]).comprobar();
    assert_eq!(c.resultado(), Resuelto);
    assert!(!c.avisos.contains(&AvisoComprobacion::PudoInstalarOtras));
}

#[test]
fn s11_r10_dos_maneras_de_no_saber() {
    let mut sin_lista = Escena::nueva(vec![app("a.otra", &[])]);
    sin_lista.con_lista = false;
    let mut muda = app("a.otra", &[]);
    muda.certificados_sha256 = NO_SE_FIRMA;
    let sin_firma = Escena::nueva(vec![muda]).comprobar();
    let sin_lista = sin_lista.comprobar();
    assert_eq!(sin_lista.resultado(), sin_firma.resultado());
    assert!(sin_lista.texto().contains("si la app sigue"));
    assert!(sin_firma.texto().contains("ya no está"));
    // Solo la segunda deja seguir el plan.
    assert_ne!(sin_lista.presencia(), NO);
    assert_eq!(sin_firma.presencia(), NO);
}

/// La revisión ya guardó su línea base. Comprobar después no escribe nada.
#[test]
fn s11_r11_no_guarda_nada() {
    let mut t = Telefono::nuevo();
    let caso = caso(&t.dia(1, vec![mala()]), "a.mala");
    let s = solicitud(
        "2026-12-05",
        Some(mediodia(5)),
        vec![por(app("a.otra", &[]), "a.mala")],
    );
    let revision = rapida(&mut t, s);
    let (base, informe) = (t.base.clone(), revision.informe().clone());
    let antes = caso.clone();
    revision.comprobar_retirada(&caso, &LIMPIA, &Indicadores);
    assert_eq!(
        (t.base, revision.informe(), &caso),
        (base, &informe, &antes)
    );
}

#[test]
fn s11_r12_vuelve() {
    // Igual, y hoy nada la señala.
    let c = Escena::nueva(vec![app("a.mala", &[])]).comprobar();
    assert_eq!(c.resultado(), SiguePresente);
    // Con otra firma puede ser la original: ni se da por buena ni se pide quitarla.
    let mut otra = app("a.mala", &[]);
    otra.certificados_sha256 = Lectura::Presente(certificado("oficial"));
    let c = Escena::nueva(vec![otra]).comprobar();
    assert_eq!(c.resultado(), NoComprobable);
    assert!(c.faltan.contains(&Falta::OtraFirma));
    assert!(matches!(c.presencia(), Lectura::NoComprobable(_)));
    assert!(c.texto().contains("de otro autor"));
}

#[test]
fn s11_r13_sin_promesas() {
    let textos = (ResultadoRetirada::TODOS.iter().map(|r| r.descripcion()))
        .chain(Falta::TODOS.iter().map(|f| f.descripcion()))
        .chain(AvisoComprobacion::TODOS.iter().map(|a| a.descripcion()))
        .chain(TipoResto::TODOS.iter().map(|t| t.descripcion()));
    for texto in textos {
        for promesa in ["limpi", "segur", "protegid"] {
            let a_seguridad = texto.replace("Seguridad", "");
            assert!(!a_seguridad.to_lowercase().contains(promesa), "{texto}");
        }
    }
    assert!(Resuelto.descripcion().contains("de este aviso"));
    assert!(Resuelto.descripcion().contains("no dice nada de las demás"));
}

#[test]
fn s11_r14_otro_perfil() {
    for (valor, avisa) in [(NO, false), (SI, true), (NO_SE, true)] {
        let mut e = Escena::nueva(vec![app("a.otra", &[])]);
        e.retirada.otro_perfil = valor;
        let c = e.comprobar();
        assert_eq!(c.avisos.contains(&AvisoComprobacion::OtroPerfil), avisa);
        assert_eq!(c.resultado(), Resuelto);
    }
}

#[test]
fn s11_r15_no_cambia_nada_mas() {
    let mut t = Telefono::nuevo();
    let caso = caso(&t.dia(1, vec![mala()]), "a.mala");
    let apps = vec![
        troyano("a.aviso", "a.mala"),
        por(app("a.nada", &[]), "a.mala"),
    ];
    let s = solicitud("2026-12-05", Some(mediodia(5)), apps);
    let revision = rapida(&mut t, s);
    let antes = revision.informe().clone();
    let c = revision.comprobar_retirada(&caso, &LIMPIA, &Indicadores);
    assert_eq!(c.restos.len(), 2);
    assert_eq!(revision.informe(), &antes);
}

/// Una tienda alternativa que instaló diez apps no es diez alarmas.
#[test]
fn s11_r08_legitima_una_tienda_retirada() {
    let apps: Vec<_> = (0..10)
        .map(|n| por(app(&format!("a.app{n}"), &[]), "a.mala"))
        .collect();
    let c = Escena::nueva(apps).comprobar();
    assert_eq!(c.restos.len(), 10);
    assert!(c.restos.iter().all(|r| !r.con_aviso));
}

proptest! {
    /// Sea lo que sea lo que falte, nunca se llega a «resuelto» por no saber.
    #[test]
    fn s11_r01_resuelto_solo_si_consta_todo(
        archivada in 0usize..3, accesos in 0usize..3, dueno in 0usize..3, lista in any::<bool>(),
        sigue in any::<bool>(), muda in any::<bool>(), trajo in any::<bool>(),
    ) {
        let valor = |n: usize| [NO, SI, NO_SE][n];
        let mut otra = app("a.otra", &[]);
        if trajo { otra = por(otra, "a.mala"); }
        let mut apps = vec![otra];
        if sigue { apps.push(mala()); }
        let mut e = Escena::nueva(apps);
        e.con_lista = lista;
        if muda { e.sin_leer = vec![paquete("a.muda")]; }
        e.retirada = ObservacionRetirada {
            archivada: valor(archivada), con_accesos: valor(accesos), con_dueno: valor(dueno), ..LIMPIA
        };
        let c = e.comprobar();
        let consta = lista && !muda && [archivada, accesos, dueno] == [0; 3];
        prop_assert_eq!(c.resultado() == Resuelto, consta && !sigue && !trajo);
        prop_assert_eq!(c.resultado() == SiguePresente, sigue);
        prop_assert!(c.presencia() != NO || !sigue && lista && accesos == 0 && dueno == 0);
    }
}

#[test]
#[ignore = "mide tiempo"]
#[allow(clippy::print_stdout)]
fn medir_la_comprobacion() {
    let mut t = Telefono::nuevo();
    let caso = caso(&t.dia(1, vec![mala()]), "a.mala");
    let apps = |n| {
        (0..n)
            .map(|i| por(app(&format!("a.app{i}"), &[]), "a.mala"))
            .collect::<Vec<_>>()
    };
    for cuantas in [300, 2000] {
        let s = solicitud("2026-12-05", Some(mediodia(5)), apps(cuantas));
        let revision = rapida(&mut t, s);
        let inicio = std::time::Instant::now();
        let c = revision.comprobar_retirada(&caso, &LIMPIA, &Indicadores);
        println!(
            "{cuantas} apps, {} restos: {:?}",
            c.restos.len(),
            inicio.elapsed()
        );
    }
}
