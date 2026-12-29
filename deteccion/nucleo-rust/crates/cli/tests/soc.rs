//! Informe para Seguridad (S12).
#![allow(
    missing_docs,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic
)]

mod comun;

use std::collections::BTreeSet;

use aplicacion::*;
use comun::*;
use dominio::*;
use proptest::prelude::*;
use reglas::Canal;
use serde_json::Value;

fn hoy() -> Fecha {
    Fecha::desde_texto("2026-12-20").unwrap()
}

fn vista(
    informe: &InformeRevision,
    caso: Option<&Caso>,
    nombre: &str,
    con_instalador: bool,
) -> Option<VistaPrevia> {
    let planes = PlanesActivos::de_laboratorio();
    VistaPrevia::nueva(
        &planes,
        informe,
        caso,
        &paquete(nombre),
        OpcionesSoc { con_instalador },
    )
}

fn bytes(informe: &InformeRevision, caso: Option<&Caso>, nombre: &str) -> String {
    let v = vista(informe, caso, nombre, false).unwrap();
    String::from_utf8(v.aceptar().unwrap()).unwrap()
}

fn json(texto: &str) -> Value {
    let esquema = std::fs::read(carpeta().join("../contratos/v1/informe-soc.schema.json")).unwrap();
    let esquema: Value = serde_json::from_slice(&esquema).unwrap();
    let valor = serde_json::from_str(texto).unwrap();
    let errores: Vec<_> = (jsonschema::validator_for(&esquema)
        .unwrap()
        .iter_errors(&valor))
    .map(|e| format!("{}: {e}", e.instance_path()))
    .collect();
    assert_eq!(errores, Vec::<String>::new());
    valor
}

fn en_memoria(informe: &InformeRevision, nombre: &str) -> Caso {
    let planes = PlanesActivos::de_laboratorio();
    caso_sin_guardar(&planes, informe, &Casos::new(), &paquete(nombre)).unwrap()
}

fn dar(caso: &mut Caso, eventos: &[Evento]) {
    for e in eventos {
        caso.aplicar(*e, hoy())
            .unwrap_or_else(|_| panic!("{e:?} en {:?}", caso.paso()));
    }
}

const SIN_ACCESOS: Evento = Evento::AccesosObservados {
    vistos: AccesosVistos {
        accesibilidad: NO,
        administrador: NO,
        notificaciones: NO,
        superposicion: NO,
    },
    segun_la_persona: true,
};

/// Un teléfono con varias apps relacionadas.
fn revision() -> InformeRevision {
    let mut apps = vec![
        troyano("a.mala", "z.trae"),
        troyano("z.trae", "a.nav"),
        app("a.nav", &[]),
        app("espia.x", &[]),
    ];
    let mut hermana = app("a.hermana", &[]);
    hermana.certificados_sha256 = Lectura::Presente(certificado("a.mala"));
    apps.push(hermana);
    apps.extend((0..5).map(|n| app(&format!("privada.app{n}"), &[])));
    una_vez(apps)
}

#[test]
fn s12_r01_una_sola_app() {
    let informe = revision();
    let caso = en_memoria(&informe, "a.mala");
    let texto = bytes(&informe, Some(&caso), "a.mala");
    json(&texto);
    for otra in &informe.apps {
        let nombre = otra.paquete.texto();
        assert_eq!(texto.contains(nombre), nombre == "a.mala", "{nombre}");
    }
    assert!(!texto.contains("\"apps\"") && !texto.contains("CAD-"));
    // Una app sin avisos ni caso no se exporta. Tampoco con el caso de otra.
    assert!(vista(&informe, None, "a.nav", true).is_none());
    assert!(vista(&informe, Some(&caso), "a.nav", true).is_none());
}

#[test]
fn s12_r02_instalador_si_acepta() {
    let informe = revision();
    for acepta in [false, true] {
        let v = vista(&informe, None, "a.mala", acepta).unwrap();
        let texto = String::from_utf8(v.aceptar().unwrap()).unwrap();
        json(&texto);
        assert_eq!(texto.contains("z.trae"), acepta);
    }
}

#[test]
fn s12_r03_sin_identificadores() {
    let mut mala = troyano("a.mala", "a.nav");
    mala.etiqueta = Lectura::Presente("MARCA-RECONOCIBLE".to_owned());
    let informe = una_vez(vec![mala]);
    let v = vista(&informe, None, "a.mala", true).unwrap();
    let filas = format!("{:?}", v.filas().unwrap());
    let texto = String::from_utf8(v.aceptar().unwrap()).unwrap();
    assert!(!texto.contains("MARCA") && !filas.contains("MARCA"));
    let claves: BTreeSet<_> = json(&texto).as_object().unwrap().keys().cloned().collect();
    for prohibida in [
        "telefono",
        "modelo",
        "fabricante",
        "nivel_api",
        "persona",
        "etiqueta",
        "dispositivo",
        "caso",
    ] {
        assert!(!claves.contains(prohibida));
    }
}

#[test]
fn s12_r04_lo_necesario() {
    let informe = revision();
    let j = json(&bytes(&informe, None, "a.mala"));
    assert_eq!(j["app"]["paquete"], "a.mala");
    assert_eq!(j["app"]["version_codigo"], 1);
    assert_eq!(j["app"]["origen"], "otro");
    assert_eq!(j["app"]["certificados_sha256"].as_array().unwrap().len(), 1);
    assert_eq!(j["hallazgos"][0]["regla"]["id"], "TRO-01");
    assert_eq!(j["hallazgos"][0]["gravedad"], "critica");
    assert!(
        j["hallazgos"][0]["causas"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c == "accesibilidad.activo")
    );
    assert!(
        j["app"]["accesos_concedidos"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c == "sms")
    );
    assert_eq!(j["ya_no_instalada"], false);
    assert!(j["version_reglas"].is_u64() && j["version_indicadores"].is_u64());
}

#[test]
fn s12_r04_app_ya_retirada() {
    let informe = una_vez(vec![troyano("a.mala", "a.nav")]);
    let mut caso = en_memoria(&informe, "a.mala");
    dar(
        &mut caso,
        &[
            Evento::ConexionCortada,
            Evento::BancoAvisado,
            Evento::EvidenciaOmitida,
            SIN_ACCESOS,
            Evento::DialogoCerrado,
        ],
    );
    let despues = una_vez(vec![app("a.otra", &[])]);
    let mut dicho = caso.clone();
    dar(&mut caso, &[Evento::PresenciaObservada(NO)]);
    dar(&mut dicho, &[Evento::DiceQueNoEsta]);
    let j = json(&bytes(&despues, Some(&caso), "a.mala"));
    assert_eq!(j["ya_no_instalada"], true);
    assert_eq!(j["reglas_anteriores"][0]["id"], "TRO-01");
    assert_eq!(j["hallazgos"].as_array().unwrap().len(), 0);
    // La palabra de la persona no es una comprobación, y no se le atribuye. Tampoco los accesos que dijo quitar.
    let j = json(&bytes(&despues, Some(&dicho), "a.mala"));
    assert_eq!(j["ya_no_instalada"], false);
    assert!(j["app"]["accesos_concedidos"].is_null());
}

/// Otra app con el mismo identificador, o un cambio de clave: no se callan los avisos de antes, y se dice.
#[test]
fn s12_r04_cambio_de_firma() {
    let antes = una_vez(vec![troyano("a.mala", "a.nav")]);
    let caso = en_memoria(&antes, "a.mala");
    let j = json(&bytes(&antes, Some(&caso), "a.mala"));
    assert_eq!(j["cambio_de_firma"], false);
    let mut otra = app("a.mala", &[]);
    otra.certificados_sha256 = Lectura::Presente(certificado("la auténtica"));
    let hoy = una_vez(vec![otra]);
    let j = json(&bytes(&hoy, Some(&caso), "a.mala"));
    assert_eq!(j["cambio_de_firma"], true);
    assert_eq!(j["reglas_anteriores"][0]["id"], "TRO-01");
}

#[test]
fn s12_r05_cobertura() {
    let dudosa = duda(troyano("a.mala", "a.nav"), "app.sin_icono_visible");
    let mut t = Telefono::nuevo();
    let mut s = solicitud("2026-12-20", Some(mediodia(20)), vec![dudosa]);
    let mut analisis = AnalisisApk::default();
    analisis.cobertura.motivos.insert(MotivoParcial::Tiempo);
    s.analisis
        .insert(paquete("a.mala"), Lectura::Presente(analisis));
    let publicadas = compilar(&archivos())
        .unwrap()
        .para(Canal::Publicacion)
        .unwrap();
    let laboratorio = t.reglas.clone();
    let informe = revisar(&laboratorio, &Indicadores, &mut t, &motor::GRAFO, s).unwrap();
    let j = json(&bytes(&informe, None, "a.mala"));
    assert_eq!(j["cobertura"]["archivo"], "analizado_en_parte");
    assert_eq!(j["reglas_sin_comprobar"][0]["regla"]["id"], "ESP-02");
    assert_eq!(
        j["reglas_sin_comprobar"][0]["faltan"][0]["senal"],
        "app.sin_icono_visible"
    );
    // En publicación dice qué no se aplica, solo por su código: el título nombraría amenazas que esta app no tiene.
    let s = solicitud("2026-12-20", Some(mediodia(20)), vec![app("espia.x", &[])]);
    let informe = revisar(&publicadas, &Indicadores, &mut t, &motor::GRAFO, s).unwrap();
    let texto = bytes(&informe, None, "espia.x");
    assert!(texto.contains("TRO-01") && !texto.contains("bancario"));
}

/// Los bytes salen solo de la vista que la persona vio, y la vista exige un canal comprobado.
#[test]
fn s12_r06_solo_tras_aceptar() {
    assert_eq!(PlanesActivos::con_canales(vec![]), None);
    let codigo = include_str!("../../aplicacion/src/soc.rs");
    let publicas: Vec<_> = (codigo.lines().map(str::trim))
        .filter(|l| l.starts_with("pub fn") || l.starts_with("pub const fn"))
        .collect();
    assert_eq!(publicas.len(), 4, "{publicas:?}");
    let da_bytes = publicas.iter().filter(|l| l.contains("Vec<u8>"));
    assert_eq!(
        da_bytes.collect::<Vec<_>>(),
        [&"pub fn aceptar(self) -> Result<Vec<u8>, ErrorContrato> {"]
    );
}

/// Hojas de un JSON, como las enseña la vista previa.
fn hojas(valor: &Value, en: &mut Vec<String>) {
    match valor {
        Value::Object(m) => m.values().for_each(|v| hojas(v, en)),
        Value::Array(a) if a.is_empty() => en.push("Ninguno".to_owned()),
        Value::Array(a) => a.iter().for_each(|v| hojas(v, en)),
        Value::Bool(b) => en.push(if *b { "Sí" } else { "No" }.to_owned()),
        Value::String(s) => en.push(s.clone()),
        otro => en.push(otro.to_string()),
    }
}

fn iguales(v: VistaPrevia) {
    let mut filas: Vec<_> = v.filas().unwrap().into_iter().map(|f| f.valor).collect();
    let texto = String::from_utf8(v.aceptar().unwrap()).unwrap();
    let mut valores = Vec::new();
    hojas(&json(&texto), &mut valores);
    filas.sort();
    valores.sort();
    assert_eq!(filas, valores);
}

#[test]
fn s12_r07_cada_dato_tiene_nombre() {
    let informe = una_vez(vec![duda(
        troyano("a.mala", "a.nav"),
        "app.sin_icono_visible",
    )]);
    let caso = en_memoria(&informe, "a.mala");
    for fila in vista(&informe, Some(&caso), "a.mala", true)
        .unwrap()
        .filas()
        .unwrap()
    {
        // Un dato sin nombre saldría con el del archivo, en minúscula y con guion bajo.
        assert!(!fila.nombre.contains('_'), "{}", fila.nombre);
        assert!(
            fila.nombre.starts_with(|c: char| c.is_uppercase()),
            "{}",
            fila.nombre
        );
    }
}

#[test]
fn s12_r08_avisa_siempre() {
    for a in [
        app("espia.b", &[]),
        app("doble.b", &[]),
        app("nombre.b", &[]),
        troyano("a.b", "a.nav"),
    ] {
        let nombre = a.paquete.texto().to_owned();
        let aviso = vista(&una_vez(vec![a]), None, &nombre, false)
            .unwrap()
            .aviso();
        assert!(aviso.contains("podría ver el archivo") && aviso.contains("bórralo"));
        assert!(aviso.contains("Nadie debería pedírtelo"));
        // Una app con accesibilidad vería la vista previa y el envío.
        assert!(aviso.contains("no lo envíes desde aquí") && aviso.contains("otro teléfono"));
    }
}

/// Dos personas con lo mismo en el teléfono y respuestas distintas exportan lo mismo.
#[test]
fn s12_r09_sin_respuestas_de_la_persona() {
    let informe = una_vez(vec![app("doble.b", &[])]);
    let nuevo = || en_memoria(&informe, "doble.b");
    let sin_caso = bytes(&informe, None, "doble.b");
    let recorridos: [&[Evento]; 7] = [
        &[],
        &[Evento::NoLaReconoce],
        &[Evento::LaReconoce, Evento::LaPidio(Quien::Nadie)],
        &[
            Evento::LaReconoce,
            Evento::LaPidio(Quien::Desconocido),
            Evento::HayAlguien(true),
            Evento::BancoAvisado,
        ],
        &[
            Evento::LaReconoce,
            Evento::LaPidio(Quien::MiTrabajo),
            Evento::SinOtroTelefono,
        ],
        &[
            Evento::LaReconoce,
            Evento::LaPidio(Quien::AlguienConocido),
            Evento::Teme(false),
            Evento::AyudaRecibida,
        ],
        &[
            Evento::NoLaReconoce,
            Evento::AyudaRecibida,
            Evento::SeguridadSeEncarga,
        ],
    ];
    // Guardar o no la evidencia tampoco se nota cuando la app ya no está.
    let mala = una_vez(vec![troyano("a.mala", "a.nav")]);
    let fuera = una_vez(vec![app("a.otra", &[])]);
    let mut casos = [en_memoria(&mala, "a.mala"), en_memoria(&mala, "a.mala")];
    for caso in &mut casos {
        dar(caso, &[Evento::ConexionCortada, Evento::BancoAvisado]);
    }
    let evidencia = Evidencia {
        fecha: hoy(),
        version_codigo: Some(1),
        certificados: None,
        instalador: Some(paquete("a.nav")),
        origen: Origen::Otro,
        permisos: Permisos::default(),
        reglas: BTreeSet::default(),
    };
    casos[0].guardar_evidencia(evidencia, hoy()).unwrap();
    dar(&mut casos[1], &[Evento::EvidenciaOmitida]);
    let con = |c| bytes(&fuera, Some(c), "a.mala");
    assert_eq!(con(&casos[0]), con(&casos[1]));
    for eventos in recorridos {
        let mut caso = nuevo();
        dar(&mut caso, eventos);
        assert_eq!(
            bytes(&informe, Some(&caso), "doble.b"),
            sin_caso,
            "{eventos:?}"
        );
    }
}

#[test]
fn s12_r10_mismos_bytes() {
    let informe = revision();
    assert_eq!(
        bytes(&informe, None, "a.mala"),
        bytes(&informe, None, "a.mala")
    );
    // Muchos hallazgos: se recorta y se dice.
    let mut muchos = una_vez(vec![troyano("a.mala", "a.nav")]);
    let modelo = muchos.apps[0].resultado.hallazgos[0].clone();
    muchos.apps[0].resultado.hallazgos = vec![modelo; 200];
    let texto = bytes(&muchos, None, "a.mala");
    let j = json(&texto);
    assert_eq!(
        (
            j["hallazgos"].as_array().unwrap().len(),
            &j["cobertura"]["recortado"]
        ),
        (32, &Value::Bool(true))
    );
    assert!(texto.len() < 64 * 1024);
}

#[test]
fn s12_r11_sin_afirmaciones() {
    let texto = bytes(&revision(), None, "a.mala").to_lowercase();
    assert!(texto.contains("no confirma que sea dañina"));
    for palabra in ["malicios", "malware", "limpio", "seguro "] {
        assert!(!texto.contains(palabra), "{palabra}");
    }
}

#[test]
fn s12_r12_no_guarda_nada() {
    let mut t = Telefono::nuevo();
    let informe = t.dia(20, vec![troyano("a.mala", "a.nav")]);
    let (base, antes) = (t.base.clone(), informe.clone());
    let caso = en_memoria(&informe, "a.mala");
    let copia = caso.clone();
    iguales(vista(&informe, Some(&caso), "a.mala", true).unwrap());
    assert_eq!((t.base, informe, caso), (base, antes, copia));
}

proptest! {
    #[test]
    fn s12_r07_vista_igual_al_archivo(valores in prop::collection::vec(0u8..4, IdSenal::todas().count()), con in any::<bool>(), cual in 0usize..5) {
        let nombre = ["a.b", "espia.b", "supervision.b", "doble.b", "familia.b"][cual];
        let mut a = por(app(nombre, &[]), "a.nav");
        for (id, v) in IdSenal::todas().zip(valores) {
            if id.ambito() == Ambito::App && !id.es_derivada() {
                a.senales.fijar(id, [SI, NO, Lectura::NoComprobable(DUDA), NO][usize::from(v)]);
            }
        }
        if let Some(v) = vista(&una_vez(vec![a]), None, nombre, con) {
            iguales(v);
        }
    }
}
