//! Casos guardados: abrir, abandonar, retomar y borrar.
#![allow(missing_docs, clippy::unwrap_used, clippy::indexing_slicing)]

use aplicacion::contrato::{ErrorContrato, escribir_casos, leer_casos};
use aplicacion::*;
use dominio::*;

const SI: Valor = Lectura::Presente(());
const NO: Valor = Lectura::Ausente;

/// Guarda bytes, como el almacén real: cada lectura pasa por el formato.
#[derive(Default)]
struct Memoria {
    bytes: Option<Vec<u8>>,
    falla: bool,
}

impl AlmacenCasos for Memoria {
    fn leer(&self) -> Result<EstadoCasos, ErrorAlmacen> {
        Ok(match self.bytes.as_deref().map(leer_casos) {
            None => EstadoCasos::Ninguno,
            Some(Ok(casos)) => EstadoCasos::Disponibles(casos),
            Some(Err(_)) => EstadoCasos::Danados,
        })
    }
    fn guardar(&mut self, casos: &Casos) -> Result<(), ErrorAlmacen> {
        if self.falla {
            return Err(ErrorAlmacen::Escritura);
        }
        self.bytes = Some(escribir_casos(casos).unwrap());
        Ok(())
    }
    fn borrar(&mut self) -> Result<(), ErrorAlmacen> {
        self.bytes = None;
        Ok(())
    }
}

fn paquete(texto: &str) -> Paquete {
    Paquete::nuevo(texto).unwrap()
}

fn hoy() -> Fecha {
    Fecha::desde_texto("2026-12-26").unwrap()
}

fn hallazgo(guia: Guia) -> Hallazgo {
    Hallazgo {
        regla: ReferenciaRegla {
            id: IdRegla::nuevo("TRO-01").unwrap(),
            version: 2,
        },
        clasificacion: if guia == Guia::CortarConexionYLlamarAlBanco {
            Clasificacion::TroyanoBancario
        } else {
            Clasificacion::Revisar
        },
        gravedad: Gravedad::Alta,
        confianza: Confianza::Media,
        guia,
        titulo: String::new(),
        explicacion: String::new(),
        causas: vec![],
        sin_comprobar: vec![],
        falsos_positivos: vec![],
        tecnicas: vec![],
        sustituye: vec![],
        experimental: false,
        rebajado: false,
    }
}

fn perfil() -> Perfil {
    const DUDA: Motivo = Motivo::NoInformada;
    let app = ObservacionApp {
        paquete: paquete("pe.ejemplo.app"),
        version_codigo: Lectura::NoComprobable(DUDA),
        etiqueta: Lectura::NoComprobable(DUDA),
        instalador: Lectura::NoComprobable(DUDA),
        iniciador: Lectura::NoComprobable(DUDA),
        certificados_anteriores: Lectura::Ausente,
        iniciador_certificados_sha256: Lectura::NoComprobable(DUDA),
        certificados_sha256: Lectura::NoComprobable(DUDA),
        certificados_sha1: Lectura::NoComprobable(DUDA),
        senales: Senales::default(),
        detalle: DetalleAccesos::default(),
        instalacion: InstalacionApp::default(),
    };
    Perfil::nuevo(&app, None)
}

fn informe(apps: &[(&str, Option<Guia>)]) -> InformeRevision {
    InformeRevision {
        fecha: hoy(),
        instante: None,
        linea_base: ReferenciaLineaBase::Disponible,
        linea_base_guardada: true,
        version_indicadores: 1,
        paquete: None,
        sin_activar: vec![],
        dispositivo: None,
        correlacion: Correlacion::default(),
        apps: apps
            .iter()
            .map(|(nombre, guia)| InformeApp {
                analizado: None,
                paquete: paquete(nombre),
                origen: Origen::Otro,
                del_sistema: false,
                origen_anterior: None,
                cambios: CambiosApp::sin_referencia(Motivo::PrimeraRevision),
                comparada: false,
                visto: RegistroApp {
                    version_codigo: Some(7),
                    certificados: Some([Huella::desde_bytes([0xAB; 32])].into()),
                    instalador: Some(paquete("pe.ejemplo.tienda")),
                    origen: None,
                    iniciadores: None,
                    permisos: Default::default(),
                    ultima_revision: hoy(),
                    cronologia: Cronologia::default(),
                },
                resultado: ResultadoReglas {
                    hallazgos: guia.map(hallazgo).into_iter().collect(),
                    ..Default::default()
                },
                perfil: perfil(),
                analisis: None,
                respaldo: vec![],
                icono_retirado: None,
            })
            .collect(),
    }
}

const TROYANO: Option<Guia> = Some(Guia::CortarConexionYLlamarAlBanco);
const ESPIA: Option<Guia> = Some(Guia::PedirAyudaAntesDeDesinstalar);

#[test]
fn la_ruta_mira_todo_el_telefono() {
    let solo = informe(&[("a.troyano", TROYANO), ("b.normal", None)]);
    assert_eq!(
        clasificar(&solo, &Casos::new(), &paquete("a.troyano")),
        Some(Ruta::Troyano.into())
    );
    assert_eq!(clasificar(&solo, &Casos::new(), &paquete("b.normal")), None);
    assert_eq!(clasificar(&solo, &Casos::new(), &paquete("no.esta")), None);
    let con_espia = informe(&[("a.troyano", TROYANO), ("b.espia", ESPIA)]);
    assert_eq!(
        clasificar(&con_espia, &Casos::new(), &paquete("a.troyano")),
        Some(Camino::nuevo(Ruta::PedirAyuda, true))
    );
}

#[test]
fn guarda_la_evidencia_minima_al_abrir() {
    let mut almacen = Memoria::default();
    let app = paquete("a.troyano");
    let caso = abrir_caso(&mut almacen, &informe(&[("a.troyano", TROYANO)]), &app).unwrap();
    assert_eq!(caso.evidencia().version_codigo, Some(7));
    assert_eq!(caso.evidencia().reglas.len(), 1);
    let texto = String::from_utf8(almacen.bytes.clone().unwrap()).unwrap();
    let esperado = format!(
        r#"{{"contrato":1,"tipo":"casos_respuesta","casos":[{{"paquete":"a.troyano","abierto":"2026-12-26","actualizado":"2026-12-26","ruta":"troyano","troyano":true,"hechos":[],"cierre":null,"retirada":false,"accesos_sin_comprobar":false,"intentos":0,"evidencia":{{"fecha":"2026-12-26","version_codigo":7,"certificados_sha256":["{0}"],"instalador":"pe.ejemplo.tienda","origen":"otro","declarados":{{"si":[],"no":[]}},"concedidos":{{"si":[],"no":[]}},"reglas":[{{"id":"TRO-01","version":2}}]}},"visto":{{"version_codigo":7,"certificados_sha256":["{0}"],"declarados":{{"si":[],"no":[]}},"concedidos":{{"si":[],"no":[]}},"reglas":[{{"id":"TRO-01","version":2}}],"detras":[]}}}}]}}"#,
        "ab".repeat(32)
    );
    assert_eq!(texto.trim_end(), esperado);
}

#[test]
fn abandonar_y_retomar_vuelve_a_mirar_el_telefono() {
    let mut almacen = Memoria::default();
    let app = paquete("a.troyano");
    let informe = informe(&[("a.troyano", TROYANO)]);
    abrir_caso(&mut almacen, &informe, &app).unwrap();
    let sin_accesos = Evento::AccesosObservados {
        accesibilidad: NO,
        administrador: NO,
        segun_la_persona: false,
    };
    for evento in [
        Evento::ConexionCortada,
        Evento::BancoAvisado,
        Evento::EvidenciaEntregada,
        sin_accesos,
    ] {
        avanzar_caso(&mut almacen, &app, evento, hoy()).unwrap();
    }
    // Volver a abrirlo no lo reinicia.
    let caso = abrir_caso(&mut almacen, &informe, &app).unwrap();
    assert_eq!(caso.paso(), Paso::Desinstalar);
    // Mientras tanto recuperó la accesibilidad.
    let caso = retomar_caso(&mut almacen, &app, SI, (SI, NO), hoy()).unwrap();
    assert_eq!(caso.paso(), Paso::QuitarAccesos);
    // O la quitó por su cuenta: queda recuperar las cuentas.
    let caso = retomar_caso(&mut almacen, &app, NO, (NO, NO), hoy()).unwrap();
    assert_eq!(caso.paso(), Paso::RecuperarCuentas);
}

#[test]
fn retomar_no_gasta_intentos_ni_reabre_lo_cerrado() {
    let mut almacen = Memoria::default();
    let app = paquete("a.troyano");
    abrir_caso(&mut almacen, &informe(&[("a.troyano", TROYANO)]), &app).unwrap();
    let sin_accesos = Evento::AccesosObservados {
        accesibilidad: NO,
        administrador: NO,
        segun_la_persona: false,
    };
    for evento in [
        Evento::ConexionCortada,
        Evento::BancoAvisado,
        Evento::EvidenciaEntregada,
        sin_accesos,
        Evento::DialogoCerrado,
    ] {
        avanzar_caso(&mut almacen, &app, evento, hoy()).unwrap();
    }
    for _ in 0..5 {
        let caso = retomar_caso(&mut almacen, &app, SI, (NO, NO), hoy()).unwrap();
        assert_eq!(
            (caso.paso(), caso.progreso().intentos),
            (Paso::Comprobar, 0)
        );
    }
    for evento in [Evento::PresenciaObservada(NO), Evento::CuentasRevisadas] {
        avanzar_caso(&mut almacen, &app, evento, hoy()).unwrap();
    }
    let cerrado = retomar_caso(&mut almacen, &app, SI, (SI, SI), hoy()).unwrap();
    assert_eq!(cerrado.progreso().cierre, Some(Cierre::Retirada));
    // Si una revisión la vuelve a señalar, empieza otro caso.
    let otro = abrir_caso(&mut almacen, &informe(&[("a.troyano", TROYANO)]), &app).unwrap();
    assert_eq!(otro.paso(), Paso::CortarConexion);
}

#[test]
fn un_fallo_no_cambia_lo_guardado() {
    let mut almacen = Memoria::default();
    let app = paquete("a.espia");
    let sin_caso = avanzar_caso(&mut almacen, &app, Evento::AyudaRecibida, hoy());
    assert_eq!(sin_caso, Err(ErrorCaso::SinCaso));
    let normal = abrir_caso(&mut almacen, &informe(&[("a.espia", None)]), &app);
    assert_eq!(normal, Err(ErrorCaso::SinHallazgos));
    abrir_caso(&mut almacen, &informe(&[("a.espia", ESPIA)]), &app).unwrap();
    let antes = almacen.bytes.clone();
    let salto = avanzar_caso(&mut almacen, &app, Evento::DialogoCerrado, hoy());
    assert_eq!(salto, Err(ErrorCaso::FueraDeLugar));
    almacen.falla = true;
    let sin_guardar = avanzar_caso(&mut almacen, &app, Evento::AyudaRecibida, hoy());
    assert_eq!(
        sin_guardar,
        Err(ErrorCaso::Almacen(ErrorAlmacen::Escritura))
    );
    assert_eq!(almacen.bytes, antes);

    almacen.falla = false;
    almacen.bytes = Some(b"{".to_vec());
    let danados = avanzar_caso(&mut almacen, &app, Evento::AyudaRecibida, hoy());
    assert_eq!(danados, Err(ErrorCaso::Danados));
    // Tampoco se tapan abriendo otro: antes hay que decirlo y borrarlos.
    let informe = informe(&[("a.espia", ESPIA)]);
    let encima = abrir_caso(&mut almacen, &informe, &app);
    assert_eq!(encima, Err(ErrorCaso::Danados));
    assert_eq!(
        actualizar_casos(&mut almacen, &informe, Caducidad::PROPUESTA),
        Err(ErrorCaso::Danados)
    );
    assert_eq!(almacen.bytes, Some(b"{".to_vec()));
    borrar_caso(&mut almacen, &app).unwrap();
    abrir_caso(&mut almacen, &informe, &app).unwrap();
}

#[test]
fn borrar_no_deja_rastro_de_esa_app() {
    let mut almacen = Memoria::default();
    let informe = informe(&[("a.espia", ESPIA), ("b.espia", ESPIA)]);
    for app in ["a.espia", "b.espia"] {
        abrir_caso(&mut almacen, &informe, &paquete(app)).unwrap();
    }
    borrar_caso(&mut almacen, &paquete("a.espia")).unwrap();
    let texto = String::from_utf8(almacen.bytes.clone().unwrap()).unwrap();
    assert!(!texto.contains("a.espia") && texto.contains("b.espia"));
    borrar_caso(&mut almacen, &paquete("b.espia")).unwrap();
    assert_eq!(almacen.bytes, None);
}

#[test]
fn lleno_solo_olvida_los_cerrados() {
    let mut almacen = Memoria::default();
    let nombres: Vec<_> = (0..=MAXIMO_CASOS).map(|i| format!("app.n{i}")).collect();
    let apps: Vec<_> = nombres.iter().map(|n| (n.as_str(), ESPIA)).collect();
    let informe = informe(&apps);
    for nombre in &nombres[..MAXIMO_CASOS] {
        abrir_caso(&mut almacen, &informe, &paquete(nombre)).unwrap();
    }
    let ultimo = paquete(&nombres[MAXIMO_CASOS]);
    assert_eq!(
        abrir_caso(&mut almacen, &informe, &ultimo),
        Err(ErrorCaso::Lleno)
    );
    let cerrado = paquete("app.n7");
    for evento in [Evento::AyudaRecibida, Evento::Conservar] {
        avanzar_caso(&mut almacen, &cerrado, evento, hoy()).unwrap();
    }
    abrir_caso(&mut almacen, &informe, &ultimo).unwrap();
    let otra_vez = avanzar_caso(&mut almacen, &cerrado, Evento::AyudaRecibida, hoy());
    assert_eq!(otra_vez, Err(ErrorCaso::SinCaso));
}

#[test]
fn un_caso_incoherente_se_rechaza() {
    let mut almacen = Memoria::default();
    abrir_caso(
        &mut almacen,
        &informe(&[("a.espia", ESPIA)]),
        &paquete("a.espia"),
    )
    .unwrap();
    let texto = String::from_utf8(almacen.bytes.unwrap()).unwrap();
    for (antes, despues) in [
        // Tocar la app sin lo anterior, un paso que solo se comprueba, y cierres que no cuadran.
        (r#""hechos":[]"#, r#""hechos":["quitar_accesos"]"#),
        (
            r#""hechos":[]"#,
            r#""hechos":["pedir_ayuda","desinstalar"]"#,
        ),
        (r#""hechos":[]"#, r#""hechos":["comprobar"]"#),
        (r#""hechos":[]"#, r#""hechos":["cerrado"]"#),
        (r#""cierre":null"#, r#""cierre":"retirada""#),
        (r#""cierre":null"#, r#""cierre":"derivada""#),
        // Un camino que la máquina no escribiría así.
        (r#""ruta":"pedir_ayuda""#, r#""ruta":"troyano""#),
        (r#""intentos":0"#, r#""intentos":4"#),
        (r#""ruta":"pedir_ayuda""#, r#""ruta":"otra""#),
        (
            r#""reglas":[{"id":"TRO-01","version":2}]"#,
            r#""reglas":[]"#,
        ),
        (r#""intentos":0"#, r#""intentos":0,"extra":1"#),
        (r#""intentos":0"#, r#""intentos": 0"#),
    ] {
        assert!(texto.contains(antes));
        assert!(
            leer_casos(texto.replacen(antes, despues, 1).as_bytes()).is_err(),
            "{despues}"
        );
    }
    let otra = texto.replacen(r#""contrato":1"#, r#""contrato":2"#, 1);
    assert_eq!(
        leer_casos(otra.as_bytes()),
        Err(ErrorContrato::VersionDesconocida(2))
    );
}

#[test]
fn oculta_y_troyano_a_la_vez_pide_ayuda_y_banco() {
    let mut mixto = informe(&[("a.mixta", TROYANO)]);
    mixto.apps[0]
        .resultado
        .hallazgos
        .push(hallazgo(Guia::Prudente));
    let camino = clasificar(&mixto, &Casos::new(), &paquete("a.mixta"));
    assert_eq!(camino, Some(Camino::nuevo(Ruta::PedirAyuda, true)));
}

#[test]
fn los_casos_abiertos_cuentan_aunque_la_revision_no_traiga_su_app() {
    let (troyano, espia) = (paquete("a.troyano"), paquete("b.espia"));
    let (solo_troyano, solo_espia) = (
        informe(&[("a.troyano", TROYANO)]),
        informe(&[("b.espia", ESPIA)]),
    );
    // El espía primero.
    let mut almacen = Memoria::default();
    abrir_caso(&mut almacen, &solo_espia, &espia).unwrap();
    let caso = abrir_caso(&mut almacen, &solo_troyano, &troyano).unwrap();
    assert_eq!(caso.paso(), Paso::PedirAyuda);

    // El troyano primero, ya a punto de quitarle los accesos. Basta con recibir el informe.
    for abrir in [false, true] {
        let mut almacen = Memoria::default();
        abrir_caso(&mut almacen, &solo_troyano, &troyano).unwrap();
        for evento in [
            Evento::ConexionCortada,
            Evento::BancoAvisado,
            Evento::EvidenciaEntregada,
        ] {
            avanzar_caso(&mut almacen, &troyano, evento, hoy()).unwrap();
        }
        if abrir {
            abrir_caso(&mut almacen, &solo_espia, &espia).unwrap();
        } else {
            actualizar_casos(&mut almacen, &solo_espia, Caducidad::PROPUESTA).unwrap();
        }
        let caso = avanzar_caso(&mut almacen, &troyano, Evento::AyudaRecibida, hoy()).unwrap();
        assert_eq!(caso.paso(), Paso::UsarOtroTelefono);
    }
}

#[test]
fn un_caso_que_empeora_guarda_tambien_la_regla_nueva() {
    let mut almacen = Memoria::default();
    let app = paquete("a.app");
    let dudosa = Some(Guia::ConfirmarSiLaReconoces);
    abrir_caso(&mut almacen, &informe(&[("a.app", dudosa)]), &app).unwrap();
    let mut peor = informe(&[("a.app", ESPIA)]);
    peor.apps[0].resultado.hallazgos[0].regla.id = IdRegla::nuevo("ESP-01").unwrap();
    actualizar_casos(&mut almacen, &peor, Caducidad::PROPUESTA).unwrap();
    let caso = abrir_caso(&mut almacen, &peor, &app).unwrap();
    assert_eq!(caso.paso(), Paso::PedirAyuda);
    let reglas: Vec<_> = caso
        .evidencia()
        .reglas
        .iter()
        .map(|r| r.id.texto())
        .collect();
    assert_eq!(reglas, ["ESP-01", "TRO-01"]);

    // Cerrado y vuelto a abrir por una duda: recuerda que pedía ayuda.
    for evento in [Evento::AyudaRecibida, Evento::Conservar] {
        avanzar_caso(&mut almacen, &app, evento, hoy()).unwrap();
    }
    let otro = abrir_caso(&mut almacen, &informe(&[("a.app", dudosa)]), &app).unwrap();
    assert_eq!(otro.paso(), Paso::PedirAyuda);
}

#[test]
fn lo_que_no_se_pudo_comprobar_no_ahorra_la_llamada_al_banco() {
    // Instalada por ADB en Android 11 a 13: avisa ACC-02 y TRO-01 queda pendiente.
    let app = paquete("a.adb");
    let mut dudoso = informe(&[("a.adb", Some(Guia::Prudente))]);
    let sin_dudas = clasificar(&dudoso, &Casos::new(), &app).unwrap();
    assert!(!sin_dudas.troyano());
    let modelo = hallazgo(Guia::CortarConexionYLlamarAlBanco);
    dudoso.apps[0].resultado.sin_comprobar = vec![ReglaSinComprobar {
        regla: modelo.regla,
        clasificacion: modelo.clasificacion,
        guia: modelo.guia,
        gravedad: Gravedad::Critica,
        presentes: vec![],
        faltan: vec![],
        experimental: false,
        rebajado: false,
    }];
    let esperado = Camino::nuevo(Ruta::PedirAyuda, true);
    assert_eq!(clasificar(&dudoso, &Casos::new(), &app), Some(esperado));
    // TRO-02 lee los códigos aunque no se clasifique como troyano.
    let mut remota = informe(&[("a.adb", Some(Guia::Prudente))]);
    remota.apps[0].resultado.hallazgos[0].clasificacion = Clasificacion::VigilanciaOControlRemoto;
    assert_eq!(clasificar(&remota, &Casos::new(), &app), Some(esperado));
}

#[test]
fn un_espia_que_sigue_instalado_cuenta_aunque_su_caso_este_cerrado() {
    for cierre in [Evento::Conservar, Evento::SeguridadSeEncarga] {
        let mut almacen = Memoria::default();
        let espia = paquete("b.espia");
        abrir_caso(&mut almacen, &informe(&[("b.espia", ESPIA)]), &espia).unwrap();
        for evento in [Evento::AyudaRecibida, cierre] {
            avanzar_caso(&mut almacen, &espia, evento, hoy()).unwrap();
        }
        let troyano = paquete("a.troyano");
        let caso = abrir_caso(&mut almacen, &informe(&[("a.troyano", TROYANO)]), &troyano).unwrap();
        assert_eq!(caso.paso(), Paso::PedirAyuda);
    }
}

#[test]
fn lo_descubierto_despues_llega_a_seguridad() {
    let mut almacen = Memoria::default();
    let app = paquete("a.app");
    let dudosa = informe(&[("a.app", Some(Guia::ConfirmarSiLaReconoces))]);
    abrir_caso(&mut almacen, &dudosa, &app).unwrap();
    for evento in [
        Evento::NoLaReconoce,
        Evento::AyudaRecibida,
        Evento::OtroTelefonoListo,
        Evento::EvidenciaEntregada,
    ] {
        avanzar_caso(&mut almacen, &app, evento, hoy()).unwrap();
    }
    let mut peor = informe(&[("a.app", ESPIA)]);
    peor.apps[0].resultado.hallazgos[0].regla.id = IdRegla::nuevo("ESP-01").unwrap();
    let caso = abrir_caso(&mut almacen, &peor, &app).unwrap();
    assert_eq!(caso.paso(), Paso::PedirAyuda);
    let caso = avanzar_caso(&mut almacen, &app, Evento::AyudaRecibida, hoy()).unwrap();
    assert_eq!(caso.paso(), Paso::GuardarEvidencia);
    // El siguiente caso recuerda por qué se abrió este.
    avanzar_caso(&mut almacen, &app, Evento::Conservar, hoy()).unwrap();
    let otro = abrir_caso(&mut almacen, &dudosa, &app).unwrap();
    assert_eq!(otro.evidencia().reglas.len(), 2);
}

fn dia(texto: &str) -> Fecha {
    Fecha::desde_texto(texto).unwrap()
}

fn guardado(almacen: &Memoria, app: &Paquete) -> Option<Caso> {
    match almacen.leer().unwrap() {
        EstadoCasos::Disponibles(casos) => casos.get(app).cloned(),
        _ => None,
    }
}

const DUDA: Option<Guia> = Some(Guia::ConfirmarSiLaReconoces);

/// Un informe con una app de la que se leyeron los accesos.
fn con_accesos(guia: Option<Guia>) -> InformeRevision {
    let mut informe = informe(&[("a.dudosa", guia)]);
    informe.apps[0].visto.permisos = Capacidad::TODOS
        .iter()
        .map(|&c| {
            let no = PermisoGuardado {
                declarado: Some(false),
                concedido: Some(false),
            };
            (c, no)
        })
        .collect();
    informe
}

fn conservada() -> (Memoria, Paquete) {
    let mut almacen = Memoria::default();
    let app = paquete("a.dudosa");
    abrir_caso(&mut almacen, &con_accesos(DUDA), &app).unwrap();
    let caso = avanzar_caso(&mut almacen, &app, Evento::LaReconoce, hoy()).unwrap();
    assert_eq!(caso.progreso().cierre, Some(Cierre::Conservada));
    (almacen, app)
}

#[test]
fn un_caso_cerrado_caduca_en_su_plazo() {
    let (original, app) = conservada();
    for (plazo, fecha, sigue) in [
        (Caducidad::PROPUESTA, "2026-12-26", true),
        (Caducidad::PROPUESTA, "2027-03-25", true),
        (Caducidad::PROPUESTA, "2027-03-26", false),
        // El reloj se atrasó.
        (Caducidad::PROPUESTA, "2020-01-01", true),
        (Caducidad(Some(10)), "2027-01-05", false),
        (Caducidad(Some(10)), "2027-01-04", true),
        (Caducidad(None), "2999-12-31", true),
    ] {
        // Da igual que la app siga señalada, que ya no lo esté o que no viniera en la revisión.
        for apps in [con_accesos(DUDA), con_accesos(None), informe(&[])] {
            let mut almacen = Memoria {
                bytes: original.bytes.clone(),
                falla: false,
            };
            let informe = InformeRevision {
                fecha: dia(fecha),
                ..apps
            };
            actualizar_casos(&mut almacen, &informe, plazo).unwrap();
            assert_eq!(guardado(&almacen, &app).is_some(), sigue, "{fecha}");
        }
    }
    // Uno abierto no caduca nunca.
    let mut almacen = Memoria::default();
    abrir_caso(&mut almacen, &con_accesos(DUDA), &app).unwrap();
    let mucho_despues = InformeRevision {
        fecha: dia("2030-01-01"),
        ..informe(&[])
    };
    actualizar_casos(&mut almacen, &mucho_despues, Caducidad(Some(1))).unwrap();
    assert!(guardado(&almacen, &app).is_some());
}

#[test]
fn un_caso_cerrado_se_reabre_si_algo_cambia() {
    type Cambio = fn(&mut InformeApp);
    let cambios: [(&str, Cambio, bool); 9] = [
        ("nada", |_| {}, false),
        ("versión", |a| a.visto.version_codigo = Some(8), true),
        (
            "certificado",
            |a| a.visto.certificados = Some([Huella::desde_bytes([1; 32])].into()),
            true,
        ),
        (
            "acceso nuevo",
            |a| {
                a.visto
                    .permisos
                    .entry(Capacidad::Sms)
                    .or_default()
                    .concedido = Some(true)
            },
            true,
        ),
        (
            "regla nueva",
            |a| a.resultado.hallazgos[0].regla.id = IdRegla::nuevo("ESP-09").unwrap(),
            true,
        ),
        (
            "versión de la regla",
            |a| a.resultado.hallazgos[0].regla.version = 3,
            true,
        ),
        // No saberlo no demuestra un cambio.
        ("versión ilegible", |a| a.visto.version_codigo = None, false),
        (
            "certificado ilegible",
            |a| a.visto.certificados = None,
            false,
        ),
        ("accesos ilegibles", |a| a.visto.permisos.clear(), false),
    ];
    for (nombre, cambio, reabre) in cambios {
        let (mut almacen, app) = conservada();
        // El último día de plazo: el cambio manda.
        let mut informe = InformeRevision {
            fecha: dia("2027-03-26"),
            ..con_accesos(DUDA)
        };
        cambio(&mut informe.apps[0]);
        actualizar_casos(&mut almacen, &informe, Caducidad::PROPUESTA).unwrap();
        let caso = guardado(&almacen, &app);
        assert_eq!(caso.is_some(), reabre, "{nombre}");
        if let Some(caso) = caso {
            assert_eq!(caso.paso(), Paso::Reconocer, "{nombre}");
            assert_eq!(caso.abierto, dia("2027-03-26"));
            // Cerrado otra vez con lo mismo delante, no vuelve a abrirse.
            avanzar_caso(&mut almacen, &app, Evento::LaReconoce, informe.fecha).unwrap();
            actualizar_casos(&mut almacen, &informe, Caducidad::PROPUESTA).unwrap();
            assert_eq!(
                guardado(&almacen, &app).unwrap().paso(),
                Paso::Cerrado,
                "{nombre}"
            );
        }
    }
}

#[test]
fn una_app_retirada_que_vuelve_reabre_su_caso() {
    let mut almacen = Memoria::default();
    let app = paquete("a.troyano");
    let informe_1 = informe(&[("a.troyano", TROYANO)]);
    abrir_caso(&mut almacen, &informe_1, &app).unwrap();
    for evento in [
        Evento::PresenciaObservada(NO),
        Evento::ConexionCortada,
        Evento::BancoAvisado,
        Evento::EvidenciaEntregada,
        Evento::CuentasRevisadas,
    ] {
        avanzar_caso(&mut almacen, &app, evento, hoy()).unwrap();
    }
    assert_eq!(guardado(&almacen, &app).unwrap().paso(), Paso::Cerrado);
    actualizar_casos(&mut almacen, &informe(&[]), Caducidad::PROPUESTA).unwrap();
    assert_eq!(guardado(&almacen, &app).unwrap().paso(), Paso::Cerrado);
    actualizar_casos(&mut almacen, &informe_1, Caducidad::PROPUESTA).unwrap();
    let caso = guardado(&almacen, &app).unwrap();
    assert_eq!(caso.paso(), Paso::CortarConexion);
    assert!(!caso.progreso().retirada);
}

fn revisar(almacen: &mut Memoria, informe: &InformeRevision, app: &Paquete) -> Caso {
    actualizar_casos(almacen, informe, Caducidad::PROPUESTA).unwrap();
    guardado(almacen, app).unwrap()
}

fn conceder(informe: &mut InformeRevision, capacidad: Capacidad, valor: Option<bool>) {
    let permisos = &mut informe.apps[0].visto.permisos;
    permisos.entry(capacidad).or_default().concedido = valor;
}

#[test]
fn un_caso_cerrado_se_reabre_si_la_misma_regla_se_agrava() {
    // Una tienda verificada la rebajaba, o su nombre pasó a ser el de una app de espionaje. Regla y versión no cambian.
    for (guia, paso, troyano) in [
        (TROYANO, Paso::CortarConexion, true),
        (Some(Guia::Prudente), Paso::PedirAyuda, false),
    ] {
        let (mut almacen, app) = conservada();
        let caso = revisar(&mut almacen, &con_accesos(guia), &app);
        assert_eq!(
            (caso.paso(), caso.progreso().camino.troyano()),
            (paso, troyano)
        );
    }
    // Que otra app sea de espionaje, o que una regla quede sin comprobar, no cambia lo que se decidió sobre esta.
    let (mut almacen, app) = conservada();
    let mut informe = con_accesos(DUDA);
    informe
        .apps
        .extend(self::informe(&[("b.espia", ESPIA)]).apps);
    let modelo = hallazgo(Guia::CortarConexionYLlamarAlBanco);
    informe.apps[0].resultado.sin_comprobar = vec![ReglaSinComprobar {
        regla: modelo.regla,
        clasificacion: modelo.clasificacion,
        guia: modelo.guia,
        gravedad: Gravedad::Critica,
        presentes: vec![],
        faltan: vec![],
        experimental: false,
        rebajado: false,
    }];
    assert_eq!(revisar(&mut almacen, &informe, &app).paso(), Paso::Cerrado);
}

#[test]
fn seguir_los_pasos_no_reabre_el_caso() {
    for cierre in [Evento::Conservar, Evento::SeguridadSeEncarga] {
        let mut almacen = Memoria::default();
        let app = paquete("a.dudosa");
        let mut antes = con_accesos(ESPIA);
        for capacidad in [
            Capacidad::Accesibilidad,
            Capacidad::Administrador,
            Capacidad::Sms,
        ] {
            conceder(&mut antes, capacidad, Some(true));
        }
        abrir_caso(&mut almacen, &antes, &app).unwrap();
        // Se actualiza con el caso abierto: la persona ya decide con la versión nueva delante.
        antes.apps[0].visto.version_codigo = Some(8);
        revisar(&mut almacen, &antes, &app);
        let sin_accesos = Evento::AccesosObservados {
            accesibilidad: NO,
            administrador: NO,
            segun_la_persona: false,
        };
        for evento in [
            Evento::AyudaRecibida,
            Evento::OtroTelefonoListo,
            Evento::EvidenciaEntregada,
            sin_accesos,
            cierre,
        ] {
            avanzar_caso(&mut almacen, &app, evento, hoy()).unwrap();
        }
        let cerrado = almacen.bytes.clone();
        // La evidencia sigue siendo la del primer día.
        let evidencia = guardado(&almacen, &app).unwrap().evidencia().clone();
        assert_eq!(evidencia.version_codigo, Some(7));
        assert_eq!(
            evidencia.permisos[&Capacidad::Accesibilidad].concedido,
            Some(true)
        );

        let mut ahora = antes.clone();
        conceder(&mut ahora, Capacidad::Accesibilidad, Some(false));
        conceder(&mut ahora, Capacidad::Administrador, Some(false));
        assert_eq!(revisar(&mut almacen, &ahora, &app).paso(), Paso::Cerrado);
        // Tampoco si Seguridad le quita otro después. Pero recuperarlo sí cuenta.
        conceder(&mut ahora, Capacidad::Sms, Some(false));
        assert_eq!(revisar(&mut almacen, &ahora, &app).paso(), Paso::Cerrado);
        conceder(&mut ahora, Capacidad::Sms, Some(true));
        assert_eq!(revisar(&mut almacen, &ahora, &app).paso(), Paso::PedirAyuda);

        // Y también si recupera la accesibilidad antes de la primera revisión.
        almacen.bytes = cerrado;
        assert_eq!(revisar(&mut almacen, &antes, &app).paso(), Paso::PedirAyuda);
    }
}

#[test]
fn recuperar_un_acceso_cuenta_aunque_entretanto_nada_la_senalara() {
    let (_, app) = conservada();
    let mut almacen = Memoria::default();
    let mut con = con_accesos(DUDA);
    conceder(&mut con, Capacidad::Accesibilidad, Some(true));
    abrir_caso(&mut almacen, &con, &app).unwrap();
    avanzar_caso(&mut almacen, &app, Evento::LaReconoce, hoy()).unwrap();
    assert_eq!(
        revisar(&mut almacen, &con_accesos(None), &app).paso(),
        Paso::Cerrado
    );
    assert_eq!(revisar(&mut almacen, &con, &app).paso(), Paso::Reconocer);
}

#[test]
fn una_regla_que_estaba_detras_de_otra_no_es_nueva() {
    let regla = |texto: &str| IdRegla::nuevo(texto).unwrap();
    let mut almacen = Memoria::default();
    let app = paquete("a.dudosa");
    let mut informe = con_accesos(DUDA);
    informe.apps[0].resultado.hallazgos[0].sustituye = vec![regla("TRO-02")];
    abrir_caso(&mut almacen, &informe, &app).unwrap();
    avanzar_caso(&mut almacen, &app, Evento::LaReconoce, hoy()).unwrap();
    // Una lectura fallida deja de ocultarla.
    let mut otra = hallazgo(Guia::ConfirmarSiLaReconoces);
    otra.regla.id = regla("TRO-02");
    informe.apps[0].resultado.hallazgos[0].sustituye.clear();
    informe.apps[0].resultado.hallazgos.push(otra);
    assert_eq!(revisar(&mut almacen, &informe, &app).paso(), Paso::Cerrado);
}

#[test]
fn un_reloj_adelantado_al_cerrar_no_alarga_el_plazo() {
    let mut almacen = Memoria::default();
    let app = paquete("a.dudosa");
    abrir_caso(&mut almacen, &con_accesos(DUDA), &app).unwrap();
    avanzar_caso(&mut almacen, &app, Evento::LaReconoce, dia("2090-01-01")).unwrap();
    let revision = |fecha| InformeRevision {
        fecha: dia(fecha),
        ..con_accesos(DUDA)
    };
    let caso = revisar(&mut almacen, &revision("2026-12-27"), &app);
    assert_eq!(caso.actualizado, dia("2026-12-27"));
    actualizar_casos(&mut almacen, &revision("2027-03-27"), Caducidad::PROPUESTA).unwrap();
    assert_eq!(guardado(&almacen, &app), None);
}

#[test]
fn un_reloj_atrasado_un_dia_no_olvida_los_cerrados() {
    let (mut almacen, app) = conservada();
    for fecha in ["2020-01-01", "2026-12-27"] {
        let informe = InformeRevision {
            fecha: dia(fecha),
            ..con_accesos(DUDA)
        };
        assert_eq!(revisar(&mut almacen, &informe, &app).actualizado, hoy());
    }
}

#[test]
fn si_dijo_haber_quitado_los_accesos_y_siguen_se_reabre() {
    const NO_SE: Valor = Lectura::NoComprobable(Motivo::ErrorLectura);
    let mut almacen = Memoria::default();
    let app = paquete("a.dudosa");
    let mut informe = con_accesos(ESPIA);
    conceder(&mut informe, Capacidad::Accesibilidad, Some(true));
    abrir_caso(&mut almacen, &informe, &app).unwrap();
    let segun_la_persona = Evento::AccesosObservados {
        accesibilidad: NO_SE,
        administrador: NO_SE,
        segun_la_persona: true,
    };
    for evento in [
        Evento::AyudaRecibida,
        Evento::OtroTelefonoListo,
        Evento::EvidenciaEntregada,
        segun_la_persona,
        Evento::SeguridadSeEncarga,
    ] {
        avanzar_caso(&mut almacen, &app, evento, hoy()).unwrap();
    }
    let mut sin_leer = informe.clone();
    conceder(&mut sin_leer, Capacidad::Accesibilidad, None);
    assert_eq!(revisar(&mut almacen, &sin_leer, &app).paso(), Paso::Cerrado);
    assert_eq!(
        revisar(&mut almacen, &informe, &app).paso(),
        Paso::PedirAyuda
    );
}

#[test]
fn un_acceso_perdido_con_el_caso_abierto_y_recuperado_despues_lo_reabre() {
    let mut almacen = Memoria::default();
    let app = paquete("a.dudosa");
    let mut con = con_accesos(DUDA);
    conceder(&mut con, Capacidad::Accesibilidad, Some(true));
    abrir_caso(&mut almacen, &con, &app).unwrap();
    // Sin el acceso, ninguna regla la señala. La persona cierra el caso.
    assert_eq!(
        revisar(&mut almacen, &con_accesos(None), &app).paso(),
        Paso::Reconocer
    );
    avanzar_caso(&mut almacen, &app, Evento::LaReconoce, hoy()).unwrap();
    assert_eq!(revisar(&mut almacen, &con, &app).paso(), Paso::Reconocer);
}
