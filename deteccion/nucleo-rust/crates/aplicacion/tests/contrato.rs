//! El motor y los esquemas JSON deben aceptar y rechazar lo mismo.
#![allow(
    missing_docs,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::path::PathBuf;

use aplicacion::contrato::{
    ErrorContrato, leer_observacion_app, leer_observacion_dispositivo, limites,
};
use dominio::{IdSenal, Motivo};
use serde_json::Value;

/// Casos que JSON Schema no puede expresar y solo rechaza el motor.
const SOLO_MOTOR: [&str; 3] = [
    "senal-repetida.json",
    "dispositivo-fecha-inexistente.json",
    "servicio-total-no-cuadra.json",
];

fn contratos() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../contratos/v1")
}

fn esquema(nombre: &str) -> Value {
    let ruta = contratos().join(format!("{nombre}.schema.json"));
    serde_json::from_slice(&std::fs::read(ruta).unwrap()).unwrap()
}

fn ejemplos(carpeta: &str) -> Vec<(String, Vec<u8>)> {
    let mut casos: Vec<_> = std::fs::read_dir(contratos().join("ejemplos").join(carpeta))
        .unwrap()
        .map(|entrada| {
            let ruta = entrada.unwrap().path();
            let nombre = ruta.file_name().unwrap().to_str().unwrap().to_owned();
            (nombre, std::fs::read(ruta).unwrap())
        })
        .filter(|(nombre, _)| !nombre.starts_with("informe"))
        .collect();
    casos.sort();
    assert!(!casos.is_empty());
    casos
}

fn leer(nombre: &str, bytes: &[u8]) -> Result<(), ErrorContrato> {
    if nombre.starts_with("dispositivo") {
        leer_observacion_dispositivo(bytes).map(drop)
    } else {
        leer_observacion_app(bytes).map(drop)
    }
}

fn cumple_esquema(nombre: &str, bytes: &[u8]) -> bool {
    let tipo = if nombre.starts_with("dispositivo") {
        "observacion-dispositivo"
    } else {
        "observacion-app"
    };
    jsonschema::validator_for(&esquema(tipo))
        .unwrap()
        .is_valid(&serde_json::from_slice(bytes).unwrap())
}

#[test]
fn acepta_los_ejemplos_validos() {
    for (nombre, bytes) in ejemplos("validos") {
        assert_eq!(leer(&nombre, &bytes), Ok(()), "{nombre}");
        assert!(cumple_esquema(&nombre, &bytes), "{nombre}");
    }
}

/// Los escribe el recolector de Kotlin, y su prueba `ContratoTest` comprueba que siguen siendo idénticos.
#[test]
fn acepta_lo_que_escribe_el_recolector() {
    for (nombre, bytes) in ejemplos("recolector") {
        assert_eq!(leer(&nombre, &bytes), Ok(()), "{nombre}");
        assert!(cumple_esquema(&nombre, &bytes), "{nombre}");
    }
}

/// El informe de ejemplo lo produce `qhawak-lab`; su prueba comprueba que sigue siendo idéntico.
#[test]
fn el_informe_de_ejemplo_cumple_su_esquema() {
    let informe = std::fs::read(contratos().join("ejemplos/validos/informe.json")).unwrap();
    let informe: Value = serde_json::from_slice(&informe).unwrap();
    let esquema = esquema("informe-revision");
    let errores: Vec<_> = jsonschema::validator_for(&esquema)
        .unwrap()
        .iter_errors(&informe)
        .map(|e| format!("{}: {e}", e.instance_path()))
        .collect();
    assert_eq!(errores, Vec::<String>::new());
}

#[test]
fn rechaza_los_ejemplos_invalidos() {
    for (nombre, bytes) in ejemplos("invalidos") {
        assert!(leer(&nombre, &bytes).is_err(), "el motor aceptó {nombre}");
        assert_eq!(
            cumple_esquema(&nombre, &bytes),
            SOLO_MOTOR.contains(&nombre.as_str()),
            "{nombre}"
        );
    }
}

#[test]
fn el_error_de_version_es_explicito() {
    let ruta = contratos().join("ejemplos/invalidos/version-desconocida.json");
    assert_eq!(
        leer_observacion_app(&std::fs::read(ruta).unwrap()),
        Err(ErrorContrato::VersionDesconocida(2))
    );
    // Una versión futura puede traer campos nuevos: el error debe seguir siendo de versión.
    assert_eq!(
        leer_observacion_app(br#"{"contrato":9,"tipo":"observacion_app","nuevo":true}"#),
        Err(ErrorContrato::VersionDesconocida(9))
    );
}

#[test]
fn limita_el_tamano_antes_de_analizar() {
    let enorme = vec![b' '; limites::OBSERVACION_BYTES + 1];
    assert_eq!(
        leer_observacion_app(&enorme),
        Err(ErrorContrato::DemasiadoGrande(limites::OBSERVACION_BYTES))
    );
    let anidado = "[".repeat(limites::OBSERVACION_BYTES);
    assert!(leer_observacion_app(anidado.as_bytes()).is_err());
}

#[test]
fn rechaza_claves_repetidas() {
    let texto = String::from_utf8(
        std::fs::read(contratos().join("ejemplos/validos/app-incompleta.json")).unwrap(),
    )
    .unwrap();
    let repetido = texto.replacen(
        "\"paquete\"",
        "\"paquete\": \"pe.otro.paquete\", \"paquete\"",
        1,
    );
    assert!(matches!(
        leer_observacion_app(repetido.as_bytes()),
        Err(ErrorContrato::Estructura { .. })
    ));
}

#[test]
fn los_errores_no_repiten_contenido_privado() {
    let secreto = "pe.app.privada";
    let casos = [
        format!(r#"{{"contrato":1,"tipo":"observacion_app","{secreto}":1}}"#),
        format!(r#"{{"contrato":1,"tipo":"{secreto}"}}"#),
        format!(r#"{{"contrato":"{secreto}","tipo":"observacion_app"}}"#),
    ];
    let bases = [
        format!(r#"{{"contrato":1,"tipo":"linea_base","apps":[],"{secreto}":1}}"#),
        format!(r#"{{"contrato":1,"tipo":"linea_base","apps":["{secreto}"]}}"#),
    ];
    for caso in bases {
        let error = aplicacion::contrato::leer_linea_base(caso.as_bytes()).unwrap_err();
        assert!(!format!("{error} {error:?}").contains(secreto));
    }
    for caso in casos {
        let error = leer_observacion_app(caso.as_bytes()).unwrap_err();
        assert!(!format!("{error} {error:?}").contains(secreto));
    }
}

/// Las listas del esquema se escriben a mano: esta prueba impide que se separen del código.
#[test]
fn el_esquema_cubre_todo_el_catalogo() {
    let app = esquema("observacion-app");
    let dispositivo = esquema("observacion-dispositivo");
    let validador = |esquema: &Value| {
        jsonschema::validator_for(&esquema["properties"]["senales"]["items"]["properties"]["senal"])
            .unwrap()
    };
    let (de_app, de_dispositivo) = (validador(&app), validador(&dispositivo));
    for id in IdSenal::todas() {
        let nombre = Value::from(id.nombre());
        let es_de_app = id.ambito() == dominio::Ambito::App;
        assert_eq!(
            de_app.is_valid(&nombre),
            es_de_app && !id.es_derivada(),
            "{nombre}"
        );
        assert_eq!(de_dispositivo.is_valid(&nombre), !es_de_app, "{nombre}");
    }
    let externos: Vec<_> = Motivo::TODOS
        .iter()
        .filter(|m| !m.es_interno())
        .map(|m| Value::from(m.nombre()))
        .collect();
    for esquema in [&app, &dispositivo] {
        assert_eq!(
            esquema["$defs"]["motivo"]["enum"],
            Value::from(externos.clone())
        );
    }
}

#[test]
fn el_estado_del_paquete_cumple_el_esquema() {
    use aplicacion::{EstadoPaquete, InformeRevision, Procedencia, ReferenciaLineaBase, Vigencia};
    let fecha = |texto| dominio::Fecha::desde_texto(texto).unwrap();
    for (vigencia, version_perdida) in [
        (Vigencia::Vigente, None),
        (Vigencia::Vencido, Some(9)),
        (Vigencia::NoComprobable, None),
    ] {
        let informe = InformeRevision {
            fecha: fecha("2026-12-26"),
            instante: None,
            linea_base: ReferenciaLineaBase::NoCreada,
            linea_base_guardada: true,
            version_indicadores: 3,
            paquete: Some(EstadoPaquete {
                version: 3,
                procedencia: Procedencia::Firmado,
                vence: fecha("2027-03-26"),
                vigencia,
                guardado_descartado: false,
                marca_sin_comprobar: false,
                version_perdida,
            }),
            sin_activar: vec![],
            apps: vec![],
            dispositivo: None,
            correlacion: dominio::Correlacion::default(),
        };
        let bytes = aplicacion::contrato::escribir_informe(&informe).unwrap();
        let salida: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(salida["paquete"]["vigencia"], vigencia.nombre());
        let esquema = jsonschema::validator_for(&esquema("informe-revision")).unwrap();
        assert!(esquema.is_valid(&salida), "{salida}");
    }
}
