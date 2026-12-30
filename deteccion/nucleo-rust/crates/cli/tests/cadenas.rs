//! S04: cadenas de ataque con las reglas y las cadenas del repositorio, revisión tras revisión.
#![allow(
    missing_docs,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic
)]

mod comun;

use std::collections::{BTreeMap, BTreeSet};

use comun::*;

use aplicacion::contrato::{escribir_informe, escribir_linea_base, leer_linea_base};
use aplicacion::*;
use dominio::*;
use proptest::prelude::*;
use reglas::compilador::Causa;
use reglas::{Canal, ConjuntoReglas, ErrorRegla, escribir_paquete, leer_paquete};

// ---- Definición -----------------------------------------------------------------------------------------------------

#[test]
fn s04_r01_etapas_cerradas() {
    let causa = con_cad_01(|t| t.replace("etapa: control", "etapa: exfiltracion"));
    assert_eq!(causa, Causa::Regla(ErrorRegla::Campo("etapa")));
}

#[test]
fn s04_r02_engano_no_observable() {
    let definidas = laboratorio();
    for c in definidas.cadenas() {
        for e in c.etapas.iter().filter(|e| e.etapa == Etapa::Engano) {
            assert!(e.exige.is_empty() && !e.obligatoria, "{}", c.id);
        }
    }
    let informe = una_vez(vec![troyano("a.mala", "a.trae")]);
    assert_eq!(
        *etapa(&informe, "CAD-01", Etapa::Engano),
        EstadoEtapa::NoObservable
    );
    let obligatorio = |t: &str| t.replace("etapa: engano", "etapa: engano\n    obligatoria: true");
    assert_eq!(
        con_cad_01(obligatorio),
        Causa::Regla(ErrorRegla::Campo("exige"))
    );
}

#[test]
fn s04_r04_las_cinco_compilan() {
    let conjunto = laboratorio();
    let ids: Vec<_> = conjunto.cadenas().iter().map(|c| c.id.texto()).collect();
    assert_eq!(ids, ["CAD-01", "CAD-02", "CAD-03", "CAD-04", "CAD-05"]);
    // Viajan en el paquete firmado y se validan otra vez al abrirlo.
    let bytes = escribir_paquete(&conjunto).unwrap();
    assert_eq!(leer_paquete(&bytes, Canal::Laboratorio).unwrap(), conjunto);
}

#[test]
fn s04_r04_tecnicas_vigentes() {
    let vigentes = include_str!("datos/attack-mobile-20.2.txt");
    let vigente = |t: &str| {
        vigentes
            .lines()
            .any(|l| l.split_once(' ').is_some_and(|(id, _)| id == t))
    };
    let conjunto = laboratorio();
    for (_, tecnica) in conjunto
        .cadenas()
        .iter()
        .flat_map(|c| &c.etapas)
        .flat_map(|e| &e.citas)
    {
        assert!(vigente(tecnica), "{tecnica}");
    }
    for tecnica in conjunto.reglas().iter().flat_map(|r| &r.tecnicas) {
        assert!(vigente(tecnica), "{tecnica}");
    }
    // Existe, pero no describe esa pista.
    let otra = |t: &str| t.replace("tecnica: T1516", "tecnica: T1430");
    assert_eq!(con_cad_01(otra), Causa::Regla(ErrorRegla::Campo("citas")));
}

#[test]
fn s04_r26_validador() {
    let grave = |t: &str| t.replace("version: 1\n", "version: 1\ngravedad: critica\n");
    assert!(matches!(con_cad_01(grave), Causa::Yaml(_)));
    let sin_regla = |t: &str| {
        t.replace(
            "    exige: [[regla.TRO-01, regla.TRO-02, regla.ACC-02, regla.ACC-03]]\n",
            "    exige: [[accesibilidad.activo]]\n",
        )
    };
    assert_eq!(
        con_cad_01(sin_regla),
        Causa::Regla(ErrorRegla::CadenaSinRegla)
    );
    let inventada = |t: &str| t.replace("regla.ACC-02", "regla.ACC-99");
    assert_eq!(
        con_cad_01(inventada),
        Causa::Regla(ErrorRegla::CadenaDesconocida)
    );
}

#[test]
fn s04_r26_apagada_en_publicacion() {
    let publicado = compilar(&archivos())
        .unwrap()
        .para(Canal::Publicacion)
        .unwrap();
    assert!(publicado.cadenas().is_empty());
    let bytes = escribir_paquete(&publicado).unwrap();
    assert!(!String::from_utf8(bytes).unwrap().contains("cadenas"));
    let mut telefono = Telefono {
        reglas: publicado,
        base: None,
    };
    let informe = telefono.dia(
        20,
        vec![por(app("espia.x", &["app.sin_icono_visible"]), "a.trae")],
    );
    assert!(informe.correlacion.historias.is_none());
    let salida = String::from_utf8(escribir_informe(&informe).unwrap()).unwrap();
    assert!(!salida.contains("historias"));
}

// ---- Tiempo ---------------------------------------------------------------------------------------------------------

fn intervalo(no_antes: Option<i64>, no_despues: Option<i64>) -> Intervalo {
    let en = |s: Option<i64>| s.map(|s| Instante::nuevo(s).unwrap());
    Intervalo {
        no_antes: en(no_antes),
        no_despues: en(no_despues),
    }
}

#[test]
fn s04_r06_intervalos_abiertos() {
    let abierto = Intervalo::ABIERTO;
    let i = |a, b| intervalo(Some(a), Some(b));
    for (a, b, esperado) in [
        (i(1, 2), i(3, 4), Orden::Seguro),
        (i(3, 4), i(1, 2), Orden::Contrario),
        (i(1, 3), i(2, 4), Orden::Posible),
        (i(1, 2), i(2, 3), Orden::Posible),
        // Con un extremo basta si es el que decide.
        (
            intervalo(None, Some(2)),
            intervalo(Some(3), None),
            Orden::Seguro,
        ),
        (
            intervalo(Some(3), None),
            intervalo(None, Some(2)),
            Orden::Contrario,
        ),
        (intervalo(Some(1), None), i(3, 4), Orden::Desconocido),
        (abierto, i(3, 4), Orden::Desconocido),
        (abierto, abierto, Orden::Desconocido),
    ] {
        assert_eq!(a.antes_que(b), esperado, "{a:?} {b:?}");
    }
}

#[test]
fn s04_r06_fecha_sin_zona() {
    let dia = |t| Intervalo::del_dia(Fecha::desde_texto(t).unwrap());
    assert_eq!(
        dia("2026-12-01").antes_que(dia("2026-12-02")),
        Orden::Posible
    );
    assert_eq!(
        dia("2026-12-01").antes_que(dia("2026-12-04")),
        Orden::Seguro
    );
    let uno = dia("2026-12-01");
    assert_eq!(uno.no_antes.unwrap().segundos(), 1_796_083_200 - 14 * 3_600);
}

/// Lo que recuerda la línea base de un acceso.
fn acceso(t: &Telefono, nombre: &str, cual: Capacidad) -> Option<AccesoVisto> {
    let base = leer_linea_base(t.base.as_ref().unwrap()).unwrap();
    base.apps[&paquete(nombre)]
        .cronologia
        .accesos
        .get(&cual)
        .copied()
}

#[test]
fn s04_r07_acceso_entre_revisiones() {
    let mut t = Telefono::nuevo();
    let (sin, tiene) = (|| app("a.b", &[]), || app("a.b", &["sms.concedido"]));
    t.dia(1, vec![sin()]);
    t.dia(9, vec![tiene()]);
    t.dia(10, vec![tiene()]);
    let esperado = AccesoVisto {
        sin: Some(mediodia(1)),
        con: Some(mediodia(9)),
    };
    assert_eq!(acceso(&t, "a.b", Capacidad::Sms), Some(esperado));
    // Si se quita y vuelve, cuenta la última vez.
    t.dia(11, vec![sin()]);
    t.dia(12, vec![tiene()]);
    assert_eq!(
        acceso(&t, "a.b", Capacidad::Sms).unwrap().sin,
        Some(mediodia(11))
    );
    // Nunca constó sin él: desde la instalación.
    let informe = una_vez(vec![troyano("a.mala", "a.trae")]);
    let orden = &cadena(&informe, "CAD-01").unwrap().orden;
    assert_eq!(
        *orden,
        [(Hecho::Instalacion, Hecho::Accesos, Orden::Posible)]
    );
}

#[test]
fn s04_r08_ilegible_no_es_sin_acceso() {
    let mut t = Telefono::nuevo();
    t.dia(1, vec![app("a.b", &[])]);
    t.dia(5, vec![duda(app("a.b", &[]), "sms.concedido")]);
    t.dia(9, vec![app("a.b", &["sms.concedido"])]);
    let visto = acceso(&t, "a.b", Capacidad::Sms).unwrap();
    assert_eq!(
        (visto.sin, visto.con),
        (Some(mediodia(1)), Some(mediodia(9)))
    );
}

/// Limpia el día 1, actualizada y peligrosa el 9.
fn actualizada(t: &mut Telefono) -> InformeRevision {
    let limpia = || por(app("a.b", &[]), "a.tienda");
    let peligrosa = version(por(app("a.b", &DE_TROYANO), "a.tienda"), 2, 5);
    t.dia(1, vec![limpia()]);
    t.dia(9, vec![servicio(peligrosa, &TODO_EL_CONTROL)])
}

#[test]
fn s04_r03_orden_posible_no_es_determinante() {
    let mut t = Telefono::nuevo();
    let informe = actualizada(&mut t);
    let c = cadena(&informe, "CAD-05").unwrap();
    // La actualización fue el día 5; los accesos, entre el 1 y el 9.
    assert_eq!(
        c.orden,
        [(Hecho::Actualizacion, Hecho::AccesosGanados, Orden::Posible)]
    );
    let salida = String::from_utf8(escribir_informe(&informe).unwrap()).unwrap();
    assert!(salida.contains("Posiblemente primero cambió de versión"));
    let confianza = historias(&informe).grupos[0].confianza;

    let mut t = Telefono::nuevo();
    t.dia(1, vec![por(app("a.b", &[]), "a.tienda")]);
    t.dia(6, vec![version(por(app("a.b", &[]), "a.tienda"), 2, 5)]);
    let peligrosa = version(por(app("a.b", &DE_TROYANO), "a.tienda"), 2, 5);
    let informe = t.dia(9, vec![servicio(peligrosa, &TODO_EL_CONTROL)]);
    let c = cadena(&informe, "CAD-05").unwrap();
    assert_eq!(c.orden[0].2, Orden::Seguro);
    let salida = String::from_utf8(escribir_informe(&informe).unwrap()).unwrap();
    assert!(salida.contains("Primero cambió de versión; después ganó los accesos nuevos"));
    // Saber el orden no suma confianza.
    assert_eq!(historias(&informe).grupos[0].confianza, confianza);
}

#[test]
fn s04_r09_reloj_atrasado() {
    let mut t = Telefono::nuevo();
    t.dia(10, vec![troyano("a.mala", "a.trae")]);
    let informe = t.dia(8, vec![troyano("a.mala", "a.trae")]);
    assert!(historias(&informe).reloj_no_fiable);
    let c = cadena(&informe, "CAD-01").unwrap();
    assert_eq!(c.orden[0].2, Orden::Desconocido);
}

#[test]
fn s04_r09_hecho_en_el_futuro() {
    let mut t = Telefono::nuevo();
    t.dia(1, vec![por(app("a.b", &[]), "a.tienda")]);
    // Se actualizó con el reloj adelantado al día 25 y luego lo devolvieron a su hora.
    let peligrosa = version(por(app("a.b", &DE_TROYANO), "a.tienda"), 2, 25);
    let informe = t.dia(9, vec![peligrosa]);
    assert!(historias(&informe).reloj_no_fiable);
    let c = cadena(&informe, "CAD-05").unwrap();
    assert_eq!(c.orden[0].2, Orden::Desconocido);
}

#[test]
fn s04_r09_contradice_el_inventario() {
    let mut t = Telefono::nuevo();
    let otra = || app("a.otra", &[]);
    t.dia(10, vec![otra()]);
    // Dice que se instaló el día 1, pero el 10 no estaba.
    for dia in [11, 12] {
        let informe = t.dia(dia, vec![otra(), troyano("a.mala", "a.trae")]);
        assert!(historias(&informe).reloj_no_fiable, "{dia}");
        assert_eq!(
            cadena(&informe, "CAD-01").unwrap().orden[0].2,
            Orden::Desconocido
        );
    }
    // Una hora posterior al inventario no contradice nada.
    let mut t = Telefono::nuevo();
    t.dia(10, vec![otra()]);
    let informe = t.dia(11, vec![otra(), instalada(troyano("a.mala", "a.trae"), 11)]);
    assert!(!historias(&informe).reloj_no_fiable);
}

#[test]
fn s04_r09_viajar_no_es_retroceder() {
    let mut t = Telefono::nuevo();
    t.en(
        "2026-12-10",
        Some(mediodia(10)),
        vec![troyano("a.mala", "a.trae")],
    );
    let despues = Instante::nuevo(mediodia(10).segundos() + 3_600).unwrap();
    let informe = t.en(
        "2026-12-09",
        Some(despues),
        vec![troyano("a.mala", "a.trae")],
    );
    assert!(!historias(&informe).reloj_no_fiable);
}

#[test]
fn s04_r10_orden_contrario_no_oculta() {
    let mut t = Telefono::nuevo();
    let limpia = || por(app("a.b", &[]), "a.tienda");
    t.dia(1, vec![limpia()]);
    // Con las reglas apagadas no avisa: los accesos llegan antes que la actualización, y se sabe.
    let conjunto = t.reglas.clone();
    let accesos = || por(app("a.b", &DE_TROYANO), "a.tienda");
    t.reglas =
        ConjuntoReglas::nuevo(1, Canal::Laboratorio, vec![conjunto.reglas()[3].clone()]).unwrap();
    t.dia(3, vec![accesos()]);
    t.dia(4, vec![limpia()]);
    t.reglas = conjunto;
    // Los tuvo el día 3, los perdió el 4 y los recuperó antes del 6. La versión cambió el 8.
    let mut base = leer_linea_base(t.base.as_ref().unwrap()).unwrap();
    let registro = base.apps.get_mut(&paquete("a.b")).unwrap();
    for visto in registro.cronologia.accesos.values_mut() {
        *visto = AccesoVisto {
            sin: Some(mediodia(4)),
            con: Some(mediodia(6)),
        };
    }
    base.revision = Some(mediodia(7));
    t.base = Some(escribir_linea_base(&base).unwrap());
    let informe = t.dia(9, vec![version(accesos(), 2, 8)]);
    assert!(cadena(&informe, "CAD-05").is_none());
    assert_eq!(reglas_de(&informe, "a.b"), ["TRO-01"]);
    // Las otras cadenas de la app no se pierden.
    assert!(cadena(&informe, "CAD-01").is_some());
}

// ---- Reconocimiento -------------------------------------------------------------------------------------------------

#[test]
fn s04_r05_dice_lo_que_falta() {
    let accesos = ["accesibilidad.activo", "administrador.activo"];
    let mut gestos = servicio(
        por(app("a.b", &accesos), "a.trae"),
        &[CapacidadServicio::Gestos],
    );
    if let Lectura::Presente(d) = &mut gestos.detalle.accesibilidad
        && let Lectura::Presente(c) = &mut d.servicios[0].enlazada
    {
        c.eventos.clear();
    }
    let informe = una_vez(vec![gestos]);
    let robo = etapa(&informe, "CAD-01", Etapa::RoboDeCodigos);
    assert_eq!(robo.frases(), ["No se vio que pueda leer códigos"]);
}

#[test]
fn s04_r05_no_contradice_al_perfil() {
    let base = || {
        por(
            app("a.b", &["accesibilidad.activo", "administrador.activo"]),
            "a.trae",
        )
    };
    let robo = |app| {
        let informe = una_vez(vec![app]);
        etapa(&informe, "CAD-01", Etapa::RoboDeCodigos).clone()
    };
    let lee = robo(servicio(base(), &TODO_EL_CONTROL));
    assert_eq!(lee.nombre(), "observada");
    let mut avisos = servicio(base(), &[]);
    if let Lectura::Presente(d) = &mut avisos.detalle.accesibilidad
        && let Lectura::Presente(c) = &mut d.servicios[0].enlazada
    {
        c.eventos = BTreeSet::from([EventoServicio::Notificacion]);
    }
    assert_eq!(robo(avisos).nombre(), "observada");
    let sin_detalle = robo(base());
    assert_eq!(sin_detalle.nombre(), "no_comprobable");
    assert_eq!(
        sin_detalle.frases(),
        ["No se pudo comprobar si puede leer códigos"]
    );
}

#[test]
fn s04_r11_pulsar_atras_no_es_control() {
    let accesos = ["accesibilidad.activo", "sms.concedido"];
    let informe = una_vez(vec![servicio(por(app("a.b", &accesos), "a.trae"), &[])]);
    assert_eq!(reglas_de(&informe, "a.b"), ["TRO-02"]);
    assert_eq!(cadenas(&informe), [["CAD-01 a.b"]]);
    let salida = String::from_utf8(escribir_informe(&informe).unwrap()).unwrap();
    assert!(!salida.contains("T1516"));
}

#[test]
fn s04_r12_obligatoria_ilegible() {
    // Android 10 no dice quién pidió la instalación.
    let en_diez = |nombre, accesos: &[&str]| {
        let mut app = sin_origen(app(nombre, accesos), Motivo::VersionAndroid);
        app.instalador = Lectura::Presente(paquete("a.tienda"));
        app
    };
    let informe = una_vez(vec![
        en_diez("a.uno", &DE_TROYANO),
        en_diez("a.dos", &["accesibilidad.activo", "sms.concedido"]),
        en_diez("a.tres", &["accesibilidad.activo", "administrador.activo"]),
    ]);
    assert!(historias(&informe).grupos.is_empty());
    for (nombre, regla) in [
        ("a.uno", "TRO-01"),
        ("a.dos", "TRO-02"),
        ("a.tres", "ACC-03"),
    ] {
        assert_eq!(reglas_de(&informe, nombre), [regla]);
        let notas = historias(&informe).notas.iter();
        let nota = notas.clone().find(|n| n.paquete.texto() == nombre).unwrap();
        assert!(nota.faltan.contains(&Pista::TraidaPorOtraApp));
    }
    let salida = String::from_utf8(escribir_informe(&informe).unwrap()).unwrap();
    assert!(salida.contains("No se sabe quién la instaló o actualizó"));
}

#[test]
fn s04_r13_completa_o_incompleta() {
    let trae = || por(app("a.trae", &[]), "a.navegador");
    let estado = |mala| {
        let informe = una_vez(vec![mala, trae()]);
        cadena(&informe, "CAD-01").unwrap().estado
    };
    let oculta = con(troyano("a.mala", "a.trae"), &["app.sin_icono_visible"]);
    assert_eq!(estado(oculta), EstadoCadena::Completa);
    assert_eq!(
        estado(troyano("a.mala", "a.trae")),
        EstadoCadena::Incompleta
    );
}

#[test]
fn s04_r14_solo_une_instalo() {
    let mut otra = troyano("a.dos", "a.y");
    otra.certificados_sha256 = Lectura::Presente(certificado("a.uno"));
    let informe = una_vez(vec![troyano("a.uno", "a.x"), otra]);
    let mut grupos = cadenas(&informe);
    grupos.sort();
    // Cada una por su lado, aunque compartan certificado, día y accesos.
    assert_eq!(grupos.len(), 2, "{grupos:?}");
}

#[test]
fn s04_r14_quien_actualiza_no_es_origen() {
    let mut t = Telefono::nuevo();
    t.dia(1, vec![troyano("a.b", "a.primera")]);
    let informe = t.dia(9, vec![version(troyano("a.b", "a.tercera"), 2, 5)]);
    let portadora = cadena(&informe, "CAD-01")
        .unwrap()
        .portadora
        .clone()
        .unwrap();
    assert_eq!(portadora.paquete.texto(), "a.primera");
    assert!(!portadora.la_instalo);
    assert!(portadora.frase().starts_with("La instaló o actualizó"));
}

#[test]
fn s04_r15_instalador_retirado() {
    let mut t = Telefono::nuevo();
    t.dia(3, vec![troyano("a.mala", "a.trae"), app("a.trae", &[])]);
    let sola = sin_origen(troyano("a.mala", "a.trae"), Motivo::ErrorLectura);
    let informe = t.dia(9, vec![sola]);
    let portadora = cadena(&informe, "CAD-01")
        .unwrap()
        .portadora
        .clone()
        .unwrap();
    assert_eq!(portadora.presente, Some(false));
    assert_eq!(
        portadora.frase(),
        "La instaló una app que ya no está. Se vio el 2026-12-03"
    );
}

#[test]
fn s04_r16_instalador_nunca_visto() {
    let b = sin_origen(
        app("a.b", &["accesibilidad.activo", "sms.concedido"]),
        Motivo::ErrorLectura,
    );
    let informe = una_vez(vec![b]);
    assert!(historias(&informe).grupos.is_empty());
    let resultado = &informe.apps[0].resultado;
    let acc_02 = &resultado.hallazgos[0];
    assert_eq!(acc_02.regla.id.texto(), "ACC-02");
    assert_eq!(
        (acc_02.gravedad, acc_02.guia),
        (Gravedad::Alta, Guia::Prudente)
    );
    let nota = &historias(&informe).notas[0];
    assert_eq!(
        Pista::TraidaPorOtraApp.duda(),
        "No se sabe quién la instaló o actualizó"
    );
    assert!(nota.faltan.contains(&Pista::TraidaPorOtraApp));
}

#[test]
fn s04_r17_acc_03_en_cadena() {
    let informe = una_vez(vec![acc_03("a.b", "a.trae")]);
    let grupo = &historias(&informe).grupos[0];
    let EstadoEtapa::Observada { pistas, .. } = etapa(&informe, "CAD-01", Etapa::Control) else {
        panic!("sin control");
    };
    assert!(pistas.contains(&Pista::desde_nombre("regla.ACC-03").unwrap()));
    assert_eq!(grupo.miembros[0].clasificacion, Clasificacion::Revisar);
    assert_eq!(grupo.gravedad, Gravedad::Media);
    assert_eq!(grupo.titulo, "Una app instaló otra que conviene revisar");
}

#[test]
fn s04_r18_doble_uso_sigue_igual() {
    let localizador = servicio(app("doble.x", &["accesibilidad.activo"]), &TODO_EL_CONTROL);
    let informe = una_vez(vec![localizador]);
    assert_eq!(cadenas(&informe), [["CAD-02 doble.x"]]);
    let miembro = &historias(&informe).grupos[0].miembros[0];
    assert_eq!(miembro.clasificacion, Clasificacion::DobleUso);
    assert_eq!(miembro.guia, Guia::ConfirmarSiLaReconoces);

    let informe = una_vez(vec![app("supervision.x", &["app.sin_icono_visible"])]);
    assert_eq!(cadenas(&informe), [["CAD-03 supervision.x"]]);
    let miembro = &historias(&informe).grupos[0].miembros[0];
    assert_eq!(miembro.clasificacion, Clasificacion::AppDeSupervision);
    assert_eq!(miembro.guia, Guia::PedirAyudaAntesDeDesinstalar);
}

// ---- Agrupación -----------------------------------------------------------------------------------------------------

#[test]
fn s04_r19_un_hallazgo_con_miembros() {
    let mala = con(troyano("a.mala", "a.trae"), &["administrador.activo"]);
    let informe = una_vez(vec![mala]);
    let grupos = &historias(&informe).grupos;
    assert_eq!(grupos.len(), 1);
    let miembro = &grupos[0].miembros[0];
    assert_eq!(miembro.regla.id.texto(), "TRO-01");
    assert_eq!(miembro.sustituye[0].texto(), "ACC-03");
}

#[test]
fn s04_r21_guia_mas_protectora() {
    let mala = troyano("a.mala", "nombre.x");
    let mut trae = app("nombre.x", &[]);
    trae.certificados_sha256 = Lectura::Presente(certificado("nombre.x"));
    let informe = una_vez(vec![mala, trae]);
    assert_eq!(reglas_de(&informe, "nombre.x"), ["ESP-06"]);
    let grupo = &historias(&informe).grupos[0];
    assert_eq!(grupo.miembros.len(), 2);
    assert_eq!(grupo.guia, Guia::Prudente);
    for paso in [
        PasoGuia::CortarConexion,
        PasoGuia::LlamarAlBanco,
        PasoGuia::PedirAyuda,
    ] {
        assert!(grupo.pasos.contains(&paso), "{paso:?}");
    }
}

#[test]
fn s04_r21_conservar_no_se_mezcla() {
    let informe = una_vez(vec![
        troyano("a.mala", "a.trae"),
        por(acc_03("a.trae", "a.x"), "a.x"),
    ]);
    let grupo = &historias(&informe).grupos[0];
    assert_eq!(grupo.miembros.len(), 2);
    let texto: String = grupo.pasos.iter().map(|p| p.descripcion()).collect();
    assert!(!texto.contains("conserv") && !texto.contains("reconoces"));
    for m in &grupo.miembros {
        let conserva = m
            .guia
            .pasos()
            .iter()
            .any(|p| p.contains("puedes conservarla"));
        assert_eq!(conserva, m.regla.id.texto() == "ACC-03", "{}", m.regla.id);
    }
}

#[test]
fn s04_r22_no_abre_p11() {
    let espia = |nombre| {
        let accesos = [
            "accesibilidad.activo",
            "sms.concedido",
            "app.sin_icono_visible",
        ];
        servicio(por(app(nombre, &accesos), "a.trae"), &TODO_EL_CONTROL)
    };
    let abre = |informe: &InformeRevision| {
        let miembros = historias(informe).grupos.iter().flat_map(|g| &g.miembros);
        miembros
            .filter(|m| m.clasificacion == Clasificacion::SoftwareEspia)
            .count()
    };
    let informe = una_vez(vec![espia("a.b")]);
    assert!(cadena(&informe, "CAD-03").is_some());
    assert_eq!(abre(&informe), 0);
    let informe = una_vez(vec![espia("espia.b")]);
    assert!(cadena(&informe, "CAD-03").is_some());
    assert_eq!(abre(&informe), 1);
}

#[test]
fn s04_r23_una_sola_vez() {
    let mut t = Telefono::nuevo();
    let informe = actualizada(&mut t);
    assert_eq!(cadenas(&informe), [["CAD-01 a.b", "CAD-05 a.b"]]);
    assert_eq!(historias(&informe).grupos[0].miembros.len(), 1);
}

#[test]
fn s04_r24_recorte_deja_ver_lo_distinto() {
    let mut apps: Vec<_> = (0..9)
        .map(|i| troyano(&format!("a.mala{i}"), "supervision.x"))
        .collect();
    apps.push(app("supervision.x", &[]));
    let informe = una_vez(apps);
    let grupo = &historias(&informe).grupos[0];
    assert_eq!(grupo.miembros.len(), 10);
    let visibles = grupo.visibles(5);
    assert_eq!(visibles.iter().filter(|v| **v).count(), 6);
    let supervision = grupo
        .miembros
        .iter()
        .position(|m| m.regla.id.texto() == "ESP-04");
    assert!(visibles[supervision.unwrap()]);
    let salida: serde_json::Value =
        serde_json::from_slice(&escribir_informe(&informe).unwrap()).unwrap();
    let grupo = &salida["historias"]["grupos"][0];
    assert_eq!(grupo["ocultos"], 4);
    assert_eq!(grupo["miembros"].as_array().unwrap().len(), 10);
}

#[test]
fn s04_r25_fuera_de_cadena_intacto() {
    let suelta = app("a.b", &DE_TROYANO);
    let informe = una_vez(vec![suelta]);
    assert_eq!(reglas_de(&informe, "a.b"), ["ACC-01"]);
    assert!(historias(&informe).grupos.is_empty() && historias(&informe).notas.is_empty());
}

#[test]
fn s04_r28_titulo_neutro() {
    let informe = una_vez(vec![
        acc_03("a.antirrobo", "a.tienda"),
        app("familia.x", &["app.sin_icono_visible"]),
    ]);
    let grupos = &historias(&informe).grupos;
    assert_eq!(grupos.len(), 2);
    for grupo in grupos {
        let titulo = grupo.titulo.to_lowercase();
        for palabra in ["troyano", "espía", "vigil"] {
            assert!(!titulo.contains(palabra), "{titulo}");
        }
    }
}

#[test]
fn s04_r28_titulo_de_troyano() {
    let informe = una_vez(vec![troyano("a.mala", "a.trae"), app("a.trae", &[])]);
    let grupo = &historias(&informe).grupos[0];
    assert_eq!(grupo.titulo, "Posible troyano bancario");
    let accesos = [&DE_TROYANO[..], &["app.sin_icono_visible"]].concat();
    let doble = servicio(por(app("espia.b", &accesos), "a.trae"), &TODO_EL_CONTROL);
    let informe = una_vez(vec![doble]);
    let titulo = &historias(&informe).grupos[0].titulo;
    assert_eq!(titulo, "Posible software espía y troyano bancario");
}

#[test]
fn s04_r28_confianza_del_titulo() {
    let informe = una_vez(vec![acc_03("a.b", "a.trae")]);
    assert_eq!(
        historias(&informe).grupos[0].hipotesis,
        Some(Hipotesis::ControlAmplio)
    );
    let informe = una_vez(vec![app("supervision.x", &["app.sin_icono_visible"])]);
    let grupo = &historias(&informe).grupos[0];
    assert_eq!(grupo.hipotesis, Some(Hipotesis::Supervision));
    assert_eq!(grupo.confianza, Confianza::Alta);
}

#[test]
fn s04_r29_quien_instala_no_se_acusa() {
    let informe = una_vez(vec![troyano("a.mala", "a.tienda"), app("a.tienda", &[])]);
    let grupo = &historias(&informe).grupos[0];
    assert!(
        grupo
            .miembros
            .iter()
            .all(|m| m.paquete.texto() != "a.tienda")
    );
    assert!(
        grupo.acompanantes[0]
            .frase()
            .starts_with("No se encontró nada en ella por sí misma")
    );
    // Si no se pudo revisar del todo, no se dice que no se encontró nada.
    let a_medias = duda(
        app(
            "a.tienda",
            &["accesibilidad.activo", "superposicion.declarado"],
        ),
        "sms.concedido",
    );
    let informe = una_vez(vec![troyano("a.mala", "a.tienda"), a_medias]);
    let grupo = &historias(&informe).grupos[0];
    assert!(
        grupo.acompanantes[0]
            .frase()
            .starts_with("No se pudo comprobar del todo")
    );
}

// ---- Por cadena -----------------------------------------------------------------------------------------------------

#[test]
fn cad_01_gestor_de_otra_tienda_no_avisa() {
    let gestor = por(app("a.claves", &["accesibilidad.activo"]), "a.tienda");
    let informe = una_vez(vec![
        servicio(gestor, &TODO_EL_CONTROL),
        app("a.tienda", &[]),
    ]);
    assert!(historias(&informe).grupos.is_empty());
}

#[test]
fn cad_02_sin_detalle_no_hay_cadena() {
    let sin_detalle = app("doble.x", &["accesibilidad.activo"]);
    let informe = una_vez(vec![sin_detalle]);
    assert!(historias(&informe).grupos.is_empty());
    assert_eq!(historias(&informe).notas.len(), 1);
}

#[test]
fn cad_03_icono_no_comprobable() {
    let informe = una_vez(vec![duda(
        app("supervision.x", &[]),
        "app.sin_icono_visible",
    )]);
    assert!(historias(&informe).grupos.is_empty());
    assert_eq!(reglas_de(&informe, "supervision.x"), ["ESP-04"]);
}

#[test]
fn cad_04_rele_nfc() {
    let nfc = ["app.emula_tarjeta_nfc", "notificaciones.activo"];
    let informe = una_vez(vec![por(app("a.pagos", &nfc), "a.navegador")]);
    assert_eq!(cadenas(&informe), [["CAD-04 a.pagos"]]);
    let grupo = &historias(&informe).grupos[0];
    assert_eq!(
        (grupo.gravedad, grupo.titulo.as_str()),
        (Gravedad::Media, "Una app que conviene revisar")
    );
    // Sin robo de códigos: una cartera se ve así, y solo se pregunta.
    let informe = una_vez(vec![por(app("a.bus", &nfc[..1]), "a.navegador")]);
    assert_eq!(
        cadena(&informe, "CAD-04").unwrap().estado,
        EstadoCadena::Incompleta
    );
}

#[test]
fn cad_05_exige_una_revision_anterior() {
    let informe = una_vez(vec![troyano("a.mala", "a.trae")]);
    assert!(cadena(&informe, "CAD-05").is_none());
    // Que sea la primera revisión no es un fallo que haya que contar.
    assert!(historias(&informe).notas.is_empty());
}

#[test]
fn cad_05_no_culpa_a_la_app_si_cambiaron_las_reglas() {
    let mut t = Telefono::nuevo();
    let lab = t.reglas.clone();
    t.dia(1, vec![por(app("a.b", &[]), "a.tienda")]);
    t.reglas = ConjuntoReglas::nuevo(2, Canal::Laboratorio, lab.reglas().to_vec())
        .and_then(|c| c.con_cadenas(lab.cadenas().to_vec()))
        .unwrap();
    let informe = t.dia(
        9,
        vec![version(por(app("a.b", &DE_TROYANO), "a.tienda"), 2, 5)],
    );
    assert!(cadena(&informe, "CAD-05").is_none());
}

#[test]
fn cad_05_mensajeria_que_pide_camara() {
    let mut t = Telefono::nuevo();
    t.dia(1, vec![app("a.chat", &["sms.concedido"])]);
    let nueva = version(app("a.chat", &["sms.concedido", "camara.concedido"]), 2, 5);
    assert!(historias(&t.dia(9, vec![nueva])).grupos.is_empty());
}

// ---- Evasiones ------------------------------------------------------------------------------------------------------

#[test]
fn evasion_instalador_de_android() {
    let mut mala = troyano("a.mala", "com.google.android.packageinstaller");
    mala.senales.fijar(senal("app.iniciador_del_sistema"), SI);
    let informe = una_vez(vec![mala]);
    assert_eq!(reglas_de(&informe, "a.mala"), ["TRO-01"]);
    assert!(cadena(&informe, "CAD-01").is_none());
}

#[test]
fn evasion_actualizacion_en_dos_pasos() {
    let mut t = Telefono::nuevo();
    let nueva = |accesos: &[&str]| version(por(app("a.b", accesos), "a.tienda"), 2, 5);
    t.dia(1, vec![por(app("a.b", &[]), "a.tienda")]);
    t.dia(6, vec![nueva(&[])]);
    // Primero la versión, después los accesos, y otra actualización para tapar el rastro.
    for (dia, app) in [
        (9, nueva(&DE_TROYANO)),
        (12, nueva(&DE_TROYANO)),
        (15, version(nueva(&DE_TROYANO), 3, 14)),
    ] {
        let informe = t.dia(dia, vec![app]);
        assert!(cadena(&informe, "CAD-05").is_some(), "{dia}");
    }
}

#[test]
fn evasion_asistencia_desde_play() {
    let accesos = ["accesibilidad.activo", "superposicion.declarado"];
    let informe = una_vez(vec![servicio(app("a.remota", &accesos), &TODO_EL_CONTROL)]);
    assert!(informe.apps[0].resultado.hallazgos.is_empty());
    assert!(historias(&informe).grupos.is_empty());
}

#[test]
fn evasion_nfc_solo_lee() {
    let informe = una_vez(vec![por(app("a.lector", &[]), "a.navegador")]);
    assert!(informe.apps[0].resultado.hallazgos.is_empty());
}

#[test]
fn evasion_tres_apps() {
    let informe = una_vez(vec![
        troyano("a.tres", "a.dos"),
        por(app("a.dos", &[]), "a.uno"),
        app("a.uno", &[]),
    ]);
    let grupo = &historias(&informe).grupos[0];
    let apps: Vec<_> = grupo
        .acompanantes
        .iter()
        .map(|a| a.paquete.texto())
        .collect();
    assert_eq!(apps, ["a.dos"]);
}

#[test]
fn evasion_reloj_adelantado() {
    let mut t = Telefono::nuevo();
    let otra = || app("a.otra", &[]);
    t.dia(5, vec![otra()]);
    let informe = t.dia(9, vec![otra(), instalada(troyano("a.mala", "a.trae"), 28)]);
    assert!(historias(&informe).reloj_no_fiable);
    assert_eq!(
        cadena(&informe, "CAD-01").unwrap().orden[0].2,
        Orden::Desconocido
    );
}

#[test]
fn s04_r05_el_informe_cumple_su_esquema() {
    const ESQUEMA: &str = include_str!("../../../../contratos/v1/informe-revision.schema.json");
    let esquema = jsonschema::validator_for(&serde_json::from_str(ESQUEMA).unwrap()).unwrap();
    let mut t = Telefono::nuevo();
    let varias = || {
        vec![
            troyano("a.mala", "a.trae"),
            por(app("a.trae", &[]), "a.navegador"),
            app("supervision.x", &["app.sin_icono_visible"]),
            sin_origen(app("a.duda", &DE_TROYANO), Motivo::VersionAndroid),
        ]
    };
    for (dia, apps) in [
        (1, vec![app("a.b", &[])]),
        (9, varias()),
        (
            8,
            vec![
                app("a.b", &["app.sin_icono_visible"]),
                troyano("a.mala", "a.trae"),
            ],
        ),
    ] {
        let informe = t.dia(dia, apps);
        let salida = serde_json::from_slice(&escribir_informe(&informe).unwrap()).unwrap();
        let errores: Vec<_> = (esquema.iter_errors(&salida))
            .map(|e| format!("{}: {e}", e.instance_path()))
            .collect();
        assert_eq!(errores, Vec::<String>::new());
    }
    assert_eq!(historias(&t.dia(9, varias())).grupos.len(), 2);
}

// ---- Propiedades ----------------------------------------------------------------------------------------------------

const NOMBRES: [&str; 6] = ["a.a", "a.b", "a.c", "espia.d", "doble.e", "nombre.f"];

prop_compose! {
    fn cualquiera()(
        apps in proptest::collection::vec(
            (proptest::collection::vec(0u8..8, IdSenal::todas().count()), 0usize..8, 1i64..30, any::<bool>()),
            NOMBRES.len(),
        ),
        cuantas in 1..=NOMBRES.len(),
    ) -> Vec<ObservacionApp> {
        NOMBRES.iter().zip(apps).take(cuantas).map(|(nombre, (valores, quien, dia, detalle))| {
            let mut app = instalada(app(nombre, &[]), dia);
            if let Some(quien) = NOMBRES.get(quien).filter(|q| *q != nombre) {
                app = por(app, quien);
            }
            for (id, v) in IdSenal::todas().zip(valores) {
                if id.ambito() == Ambito::App && !id.es_derivada() {
                    match v {
                        0..=2 => app.senales.fijar(id, SI),
                        3 => app.senales.fijar(id, Lectura::NoComprobable(DUDA)),
                        _ => {}
                    }
                }
            }
            if detalle { servicio(app, &TODO_EL_CONTROL) } else { app }
        }).collect()
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(96))]

    #[test]
    fn s04_r11_sin_regla_no_hay_cadena(apps in cualquiera()) {
        let mut t = Telefono::nuevo();
        t.reglas = ConjuntoReglas::nuevo(1, Canal::Laboratorio, vec![]).unwrap();
        // Ninguna regla se cumple, pero las cadenas siguen ahí.
        struct SoloCadenas(ConjuntoReglas, Vec<Cadena>);
        impl EvaluadorReglas for SoloCadenas {
            fn evaluar(&self, a: Ambito, s: &Senales) -> ResultadoReglas { self.0.evaluar(a, s) }
            fn sin_activar(&self) -> &[DeteccionSinActivar] { &[] }
            fn cadenas(&self) -> &[Cadena] { &self.1 }
        }
        let evaluador = SoloCadenas(t.reglas.clone(), laboratorio().cadenas().to_vec());
        let informe = revisar(&evaluador, &Indicadores, &mut t, &motor::GRAFO, SolicitudRevision {
            apps, inventario: None, dispositivo: None,
            hoy: Fecha::desde_texto("2026-12-20").unwrap(),
            instante: Some(mediodia(20)), analisis: BTreeMap::new(), paquete: None,
        }).unwrap();
        prop_assert!(historias(&informe).grupos.is_empty());
    }

    #[test]
    fn s04_r20_gravedad_no_supera(apps in cualquiera()) {
        for grupo in &historias(&una_vez(apps)).grupos {
            prop_assert_eq!(Some(grupo.gravedad), grupo.miembros.iter().map(|m| m.gravedad).max());
        }
    }

    #[test]
    fn s04_r21_agrupar_no_quita_pasos(apps in cualquiera()) {
        for grupo in &historias(&una_vez(apps)).grupos {
            for paso in grupo.miembros.iter().flat_map(|m| m.guia.proteccion()) {
                prop_assert!(grupo.pasos.contains(paso));
            }
            prop_assert!(grupo.pasos.windows(2).all(|p| p[0] < p[1]));
        }
    }

    #[test]
    fn s04_r25_todo_hallazgo_sigue_en_el_informe(apps in cualquiera()) {
        let con_cadenas = una_vez(apps.clone());
        let mut t = Telefono::nuevo();
        let sin_activar = t.reglas.sin_activar().to_vec();
        t.reglas = ConjuntoReglas::nuevo(1, Canal::Laboratorio, t.reglas.reglas().to_vec()).unwrap()
            .declarar_sin_activar(sin_activar).unwrap();
        prop_assert_eq!(sin_historias(&con_cadenas), t.dia(20, apps));
    }

    #[test]
    fn s04_r27_orden_indiferente(apps in cualquiera(), semilla in any::<usize>()) {
        let mut otras = apps.clone();
        otras.rotate_left(semilla % apps.len());
        otras.reverse();
        let (a, b) = (una_vez(apps), una_vez(otras));
        prop_assert_eq!(escribir_informe(&a).unwrap(), escribir_informe(&b).unwrap());
    }
}

// ---- Lo que encontró la revisión independiente ----------------------------------------------------------------------

/// Lector de pantalla con lo mismo que un troyano.
fn lector(de: &str) -> ObservacionApp {
    con(troyano("a.lector", de), &[])
}

fn etapa_de(informe: &InformeRevision, cual: &str, etapa: Etapa) -> EstadoEtapa {
    cadena(informe, cual).unwrap().etapas[&etapa].clone()
}

#[test]
fn s04_r29_no_atribuye_origen_a_quien_vino_de_play() {
    let mut t = Telefono::nuevo();
    t.dia(1, vec![app("a.navegador", &[])]);
    // Hoy no se llegó a leer el navegador.
    let mut s = solicitud("2026-12-05", Some(mediodia(5)), vec![lector("a.navegador")]);
    s.inventario = Some([paquete("a.navegador"), paquete("a.lector")].into());
    let reglas = t.reglas.clone();
    let informe = revisar(&reglas, &Indicadores, &mut t, &motor::GRAFO, s).unwrap();
    let entrada = etapa_de(&informe, "CAD-01", Etapa::Entrada);
    assert!(
        matches!(entrada, EstadoEtapa::NoComprobable(_)),
        "{entrada:?}"
    );
}

#[test]
fn s04_r07_reinstalar_empieza_de_nuevo() {
    let mut t = Telefono::nuevo();
    let trae = || app("a.trae", &[]);
    t.dia(1, vec![por(app("a.lector", &[]), "a.trae"), trae()]);
    assert!(cadena(&t.dia(5, vec![lector("a.trae"), trae()]), "CAD-01").is_some());
    // La quitó y la volvió a instalar el 8: los accesos del 5 eran de la instalación anterior.
    let otra = || app("a.otra", &[]);
    let informe = t.dia(9, vec![instalada(lector("a.otra"), 8), trae(), otra()]);
    let vista = cadena(&informe, "CAD-01").unwrap();
    assert!(!historias(&informe).reloj_no_fiable);
    // Quien se vio el 5 no es quien la instaló el 8.
    assert!(!vista.portadora.as_ref().unwrap().la_instalo);
}

#[test]
fn s04_r09_una_revision_cortada_no_es_un_reloj_movido() {
    let mut t = Telefono::nuevo();
    let otra = || app("a.otra", &[]);
    t.dia(1, vec![por(app("a.lector", &[]), "a.trae"), otra()]);
    let mut cortada = solicitud("2026-12-05", Some(mediodia(5)), vec![otra()]);
    cortada.inventario = None;
    let reglas = t.reglas.clone();
    revisar(&reglas, &Indicadores, &mut t, &motor::GRAFO, cortada).unwrap();
    let informe = t.dia(6, vec![version(lector("a.trae"), 2, 4), otra()]);
    assert!(!historias(&informe).reloj_no_fiable);
    assert!(cadena(&informe, "CAD-05").is_some());
}

#[test]
fn s04_r09_cambio_de_certificado_sin_aceptar() {
    let mut t = Telefono::nuevo();
    let nueva = |mut a: ObservacionApp| {
        a.certificados_sha256 = Lectura::Presente(certificado("otra"));
        a.instalacion.instalada = Lectura::Presente(mediodia(2));
        a
    };
    let base = || por(app("a.lector", &[]), "a.trae");
    t.dia(1, vec![base()]);
    for dia in [3, 4] {
        t.dia(dia, vec![nueva(instalada(base(), 2))]);
    }
    let informe = t.dia(6, vec![nueva(version(lector("a.trae"), 2, 5))]);
    assert!(cadena(&informe, "CAD-05").is_some());
    assert!(!historias(&informe).reloj_no_fiable);
}

#[test]
fn s04_r12_revision_anterior_con_dudas() {
    let mut t = Telefono::nuevo();
    let limpia = por(app("a.b", &["accesibilidad.activo"]), "a.trae");
    t.dia(1, vec![duda(limpia, "sms.concedido")]);
    let informe = t.dia(6, vec![version(troyano("a.b", "a.trae"), 2, 5)]);
    assert!(cadena(&informe, "CAD-05").is_none());
    assert!(
        historias(&informe).notas[0]
            .faltan
            .contains(&Pista::SinAvisosAntes)
    );
}

#[test]
fn s04_r05_desactivada_no_se_oculta() {
    let mut tienda = app("a.trae", &["app.sin_icono_visible"]);
    tienda.instalacion.habilitada = Lectura::Presente(false);
    let informe = una_vez(vec![lector("a.trae"), tienda]);
    let oculta = etapa_de(&informe, "CAD-01", Etapa::Ocultamiento);
    assert!(matches!(oculta, EstadoEtapa::NoVista(_)), "{oculta:?}");
}

#[test]
fn s04_r21_no_desinstalar_lleva_el_aviso() {
    for mala in [
        duda(troyano("a.b", "a.trae"), "app.sin_icono_visible"),
        app("familia.x", &["app.sin_icono_visible"]),
    ] {
        let informe = una_vez(vec![mala]);
        let pasos = &historias(&informe).grupos[0].pasos;
        assert!(pasos.contains(&PasoGuia::NoDesinstalar));
        assert_eq!(pasos[0], PasoGuia::AvisoDeVigilancia);
    }
}

#[test]
fn s04_r05_actualizacion_vieja_y_acceso_reciente() {
    let mut t = Telefono::nuevo();
    let limpia = || version(por(app("a.b", &[]), "a.trae"), 2, 2);
    t.dia(1, vec![por(app("a.b", &[]), "a.trae")]);
    t.dia(3, vec![limpia()]);
    t.dia(20, vec![limpia()]);
    let informe = t.dia(25, vec![version(troyano("a.b", "a.trae"), 2, 2)]);
    let salida = String::from_utf8(escribir_informe(&informe).unwrap()).unwrap();
    assert!(salida.contains("hubo una revisión sin avisos: pueden no tener relación"));
}

#[test]
fn s04_r24_quien_instalo_a_las_demas_se_ve() {
    let mut apps: Vec<_> = (0..7)
        .map(|n| acc_03(&format!("a.app{n}"), "a.mdm"))
        .collect();
    apps.push(acc_03("a.mdm", "a.web"));
    let informe = una_vez(apps);
    let grupo = &historias(&informe).grupos[0];
    let mdm = (grupo.miembros.iter()).position(|m| m.paquete.texto() == "a.mdm");
    assert!(grupo.visibles(5)[mdm.unwrap()]);
    let salida: serde_json::Value =
        serde_json::from_slice(&escribir_informe(&informe).unwrap()).unwrap();
    assert_eq!(salida["historias"]["grupos"][0]["apps_ocultas"], 2);
}
