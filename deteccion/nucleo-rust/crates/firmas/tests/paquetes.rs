//! Paquetes firmados: firma, versiones, vencimiento, rotación, fuga de una clave y vuelta al último válido.
//!
//! Las claves salen de semillas fijas y públicas. Solo sirven para estas pruebas.
#![allow(missing_docs, clippy::unwrap_used, clippy::indexing_slicing)]

use aplicacion::contrato::{escribir_marca, leer_marca};
use aplicacion::*;
use dominio::*;
use ed25519_dalek::{Signer, SigningKey};
use firmas::*;

const VENCE: &str = "2027-03-26";

fn fecha(texto: &str) -> Fecha {
    Fecha::desde_texto(texto).unwrap()
}

fn hoy() -> Fecha {
    fecha("2026-12-26")
}

fn cuerpo(version: u64, reglas: &str) -> Vec<u8> {
    escribir_paquete(&PaqueteReglas {
        version,
        emitido: fecha("2026-12-20"),
        vence: fecha(VENCE),
        reglas: reglas.as_bytes().to_vec(),
        indicadores: vec![],
    })
    .unwrap()
}

fn clave(semilla: u8) -> SigningKey {
    SigningKey::from_bytes(&[semilla; 32])
}

fn publica(semilla: u8, hasta_version: Option<u64>) -> Clave {
    Clave {
        publica: clave(semilla).verifying_key().to_bytes(),
        hasta_version,
    }
}

fn firmado(semilla: u8, cuerpo: &[u8]) -> Vec<u8> {
    let clave = clave(semilla);
    let firma = clave.sign(&mensaje(cuerpo)).to_bytes();
    sellar(cuerpo, clave.verifying_key().to_bytes(), firma).unwrap()
}

fn verificador<'a>(incluido: &'a [u8], claves: &[Clave]) -> Verificador<'a> {
    Verificador {
        incluido,
        huella: huella(incluido),
        claves: ClavesDeConfianza::nuevas(claves).unwrap(),
    }
}

/// Acepta cualquier contenido menos «malo», y devuelve la versión para saber cuál se usa.
struct Lector;

#[derive(Debug)]
struct Vacio;

impl EvaluadorReglas for Vacio {
    fn evaluar(&self, _: Ambito, _: &Senales) -> ResultadoReglas {
        ResultadoReglas::default()
    }
    fn sin_activar(&self) -> &[DeteccionSinActivar] {
        &[]
    }
}

impl CatalogoIndicadores for Vacio {
    fn es_certificado_publico(&self, _: &dominio::HuellaSha256) -> bool {
        false
    }
    fn version(&self) -> u64 {
        1
    }
    fn comparar(&self, _: &ObservacionApp) -> Coincidencias {
        Coincidencias::no_comprobables(Motivo::NoInformada)
    }
}

impl LectorContenido for Lector {
    type Reglas = Vacio;
    type Indicadores = Vacio;
    fn leer(&self, paquete: &PaqueteReglas) -> Result<(Vacio, Vacio), ErrorPaquete> {
        if paquete.reglas == b"malo" {
            return Err(ErrorPaquete::Contenido);
        }
        Ok((Vacio, Vacio))
    }
}

#[derive(Default, Clone, PartialEq, Debug)]
struct Memoria {
    paquete: Option<Vec<u8>>,
    marca: Option<Vec<u8>>,
    falla_marca: bool,
    marca_ilegible: bool,
}

impl AlmacenPaquetes for Memoria {
    fn leer_paquete(&self) -> Result<Option<Vec<u8>>, ErrorAlmacen> {
        Ok(self.paquete.clone())
    }
    fn guardar_paquete(&mut self, bytes: &[u8]) -> Result<(), ErrorAlmacen> {
        self.paquete = Some(bytes.to_vec());
        Ok(())
    }
    fn leer_marca(&self) -> Result<EstadoMarca, ErrorAlmacen> {
        if self.marca_ilegible {
            return Err(ErrorAlmacen::Lectura);
        }
        Ok(match self.marca.as_deref().map(leer_marca) {
            None => EstadoMarca::Ninguna,
            Some(Ok(marca)) => EstadoMarca::Disponible(marca),
            Some(Err(_)) => EstadoMarca::Danada,
        })
    }
    fn guardar_marca(&mut self, marca: Marca) -> Result<(), ErrorAlmacen> {
        if self.falla_marca {
            return Err(ErrorAlmacen::Escritura);
        }
        self.marca = Some(escribir_marca(&marca).unwrap());
        Ok(())
    }
}

fn abrir(v: &Verificador<'_>, almacen: &mut Memoria, dia: Fecha) -> EstadoPaquete {
    abrir_paquete(v, &Lector, almacen, dia).unwrap().estado
}

fn instalar(
    v: &Verificador<'_>,
    almacen: &mut Memoria,
    bytes: &[u8],
) -> Result<u64, ErrorInstalar> {
    let antes = almacen.clone();
    let resultado = instalar_paquete(v, &Lector, almacen, bytes, hoy());
    if resultado.is_err() && !almacen.falla_marca {
        assert_eq!(*almacen, antes, "un fallo no cambia nada");
    }
    resultado
}

#[test]
fn sin_claves_de_produccion_no_se_acepta_ninguno_de_fuera() {
    assert!(CLAVES_DE_PRODUCCION.is_empty());
    let incluido = cuerpo(1, "");
    let v = verificador(&incluido, CLAVES_DE_PRODUCCION);
    let mut almacen = Memoria::default();
    let desconocida = Err(ErrorInstalar::Paquete(ErrorPaquete::ClaveDesconocida));
    assert_eq!(
        instalar(&v, &mut almacen, &firmado(1, &cuerpo(2, ""))),
        desconocida
    );
    // Tampoco sin firma, ni puesto a mano en el almacén.
    let sin_firma = Err(ErrorInstalar::Paquete(ErrorPaquete::Estructura));
    assert_eq!(instalar(&v, &mut almacen, &cuerpo(2, "")), sin_firma);
    almacen.paquete = Some(firmado(1, &cuerpo(2, "")));
    let estado = abrir(&v, &mut almacen, hoy());
    assert_eq!(
        (estado.version, estado.procedencia),
        (1, Procedencia::Incluido)
    );
    assert!(estado.guardado_descartado);
}

#[test]
fn cualquier_byte_cambiado_invalida_el_paquete() {
    let incluido = cuerpo(1, "");
    let v = verificador(&incluido, &[publica(1, None)]);
    let bueno = firmado(1, &cuerpo(2, "reglas"));
    assert_eq!(v.abrir_firmado(&bueno).unwrap().paquete.version, 2);
    for i in 0..bueno.len() {
        for mascara in [1, 0x80] {
            let mut malo = bueno.clone();
            malo[i] ^= mascara;
            assert!(v.abrir_firmado(&malo).is_err(), "byte {i}");
        }
        assert!(v.abrir_firmado(&bueno[..i]).is_err());
    }
    assert!(v.abrir_firmado(&[&bueno[..], b"\n"].concat()).is_err());
}

#[test]
fn la_firma_es_de_este_uso_y_de_esta_clave() {
    let cuerpo = cuerpo(2, "");
    let clave_1 = clave(1);
    let id = clave_1.verifying_key().to_bytes();
    // Firma del paquete sin el prefijo propio.
    let sin_contexto = clave_1.sign(&cuerpo).to_bytes();
    assert_eq!(
        sellar(&cuerpo, id, sin_contexto),
        Err(ErrorPaquete::FirmaInvalida)
    );
    // Firma de otra clave.
    let ajena = clave(2).sign(&mensaje(&cuerpo)).to_bytes();
    assert_eq!(sellar(&cuerpo, id, ajena), Err(ErrorPaquete::FirmaInvalida));
}

#[test]
fn las_claves_debiles_o_repetidas_no_se_admiten() {
    assert!(ClavesDeConfianza::nuevas(&[publica(1, None), publica(1, Some(3))]).is_none());
    // El punto neutro: con él, una firma vale para cualquier mensaje.
    let mut neutro = [0; 32];
    neutro[0] = 1;
    let debil = Clave {
        publica: neutro,
        hasta_version: None,
    };
    assert!(ClavesDeConfianza::nuevas(&[debil]).is_none());
}

#[test]
fn la_version_solo_crece() {
    let incluido = cuerpo(5, "");
    let v = verificador(&incluido, &[publica(1, None)]);
    let mut almacen = Memoria::default();
    let anterior = Err(ErrorInstalar::VersionAnterior);
    assert_eq!(
        instalar(&v, &mut almacen, &firmado(1, &cuerpo(4, ""))),
        anterior
    );
    assert_eq!(
        instalar(&v, &mut almacen, &firmado(1, &cuerpo(5, ""))),
        anterior
    );
    let siete = firmado(1, &cuerpo(7, ""));
    assert_eq!(instalar(&v, &mut almacen, &siete), Ok(7));
    assert_eq!(
        instalar(&v, &mut almacen, &firmado(1, &cuerpo(6, ""))),
        anterior
    );
    assert_eq!(
        instalar(&v, &mut almacen, &firmado(1, &cuerpo(7, "otro"))),
        anterior
    );
    // El mismo, por si se dañó el archivo.
    almacen.paquete = Some(b"roto".to_vec());
    assert_eq!(
        instalar(&v, &mut almacen, &firmado(1, &cuerpo(6, ""))),
        anterior
    );
    assert_eq!(instalar(&v, &mut almacen, &siete), Ok(7));
    let estado = abrir(&v, &mut almacen, hoy());
    assert_eq!(
        (estado.version, estado.procedencia),
        (7, Procedencia::Firmado)
    );
    assert!(!estado.guardado_descartado && estado.version_perdida.is_none());
}

#[test]
fn cambiar_el_archivo_por_uno_anterior_no_sirve() {
    let incluido = cuerpo(1, "");
    let v = verificador(&incluido, &[publica(1, None)]);
    let mut almacen = Memoria::default();
    instalar(&v, &mut almacen, &firmado(1, &cuerpo(7, ""))).unwrap();
    for otro in [firmado(1, &cuerpo(6, "")), firmado(1, &cuerpo(7, "otro"))] {
        almacen.paquete = Some(otro);
        let estado = abrir(&v, &mut almacen, hoy());
        assert_eq!(estado.version, 1);
        assert!(estado.guardado_descartado);
        assert_eq!(estado.version_perdida, Some(7));
    }
    almacen.paquete = None;
    assert_eq!(abrir(&v, &mut almacen, hoy()).version_perdida, Some(7));
}

#[test]
fn si_falla_sigue_el_ultimo_valido() {
    let incluido = cuerpo(1, "");
    let v = verificador(&incluido, &[publica(1, None)]);
    let mut almacen = Memoria::default();
    instalar(&v, &mut almacen, &firmado(1, &cuerpo(2, ""))).unwrap();
    let malo = instalar(&v, &mut almacen, &firmado(1, &cuerpo(3, "malo")));
    assert_eq!(malo, Err(ErrorInstalar::Paquete(ErrorPaquete::Contenido)));
    assert_eq!(abrir(&v, &mut almacen, hoy()).version, 2);
    almacen.paquete = Some(b"roto".to_vec());
    assert_eq!(abrir(&v, &mut almacen, hoy()).version, 1);

    // Al revés: si el incluido estuviera dañado, sirve el guardado. Sin ninguno, es un error.
    instalar(&v, &mut almacen, &firmado(1, &cuerpo(2, ""))).unwrap();
    let otro = cuerpo(9, "");
    let danado = Verificador {
        incluido: &otro,
        ..verificador(&incluido, &[publica(1, None)])
    };
    assert_eq!(abrir(&danado, &mut almacen, hoy()).version, 2);
    let ninguno = abrir_paquete(&danado, &Lector, &mut Memoria::default(), hoy());
    assert_eq!(ninguno.unwrap_err(), ErrorPaquete::NoEsElIncluido);
}

#[test]
fn cortarse_entre_el_paquete_y_su_marca_no_pierde_nada() {
    let incluido = cuerpo(1, "");
    let v = verificador(&incluido, &[publica(1, None)]);
    let mut almacen = Memoria {
        falla_marca: true,
        ..Memoria::default()
    };
    let tres = firmado(1, &cuerpo(3, ""));
    let fallo = Err(ErrorInstalar::Almacen(ErrorAlmacen::Escritura));
    assert_eq!(instalar(&v, &mut almacen, &tres), fallo);
    almacen.falla_marca = false;
    // Al abrirlo se completa la marca: volver al anterior ya se nota.
    assert_eq!(abrir(&v, &mut almacen, hoy()).version, 3);
    let completo = almacen.clone();
    almacen.paquete = Some(firmado(1, &cuerpo(2, "")));
    let estado = abrir(&v, &mut almacen, hoy());
    assert_eq!((estado.version, estado.version_perdida), (1, Some(3)));
    almacen = completo;
    let anterior = Err(ErrorInstalar::VersionAnterior);
    assert_eq!(
        instalar(&v, &mut almacen, &firmado(1, &cuerpo(2, ""))),
        anterior
    );
    assert_eq!(instalar(&v, &mut almacen, &tres), Ok(3));
}

#[test]
fn al_vencer_se_avisa_y_se_sigue() {
    let incluido = cuerpo(1, "");
    let v = verificador(&incluido, &[publica(1, None)]);
    let mut almacen = Memoria::default();
    for (dia, vigencia) in [
        ("2026-12-19", Vigencia::NoComprobable),
        ("2026-12-20", Vigencia::Vigente),
        (VENCE, Vigencia::Vigente),
        ("2027-03-27", Vigencia::Vencido),
    ] {
        let estado = abrir(&v, &mut almacen, fecha(dia));
        assert_eq!((estado.vigencia, estado.version), (vigencia, 1), "{dia}");
    }
    let vencido = instalar_paquete(
        &v,
        &Lector,
        &mut Memoria::default(),
        &firmado(1, &cuerpo(2, "")),
        fecha("2027-03-27"),
    );
    assert_eq!(vencido, Err(ErrorInstalar::Vencido));
    // Reparar el que ya se tenía es mejor que volver a uno más antiguo.
    let dos = firmado(1, &cuerpo(2, ""));
    instalar(&v, &mut almacen, &dos).unwrap();
    almacen.paquete = Some(b"roto".to_vec());
    let reparado = instalar_paquete(&v, &Lector, &mut almacen, &dos, fecha("2027-03-27"));
    assert_eq!(reparado, Ok(2));
}

#[test]
fn rotacion_y_clave_filtrada() {
    let incluido = cuerpo(1, "");
    let mut almacen = Memoria::default();
    let antes = verificador(&incluido, &[publica(1, None)]);
    instalar(&antes, &mut almacen, &firmado(1, &cuerpo(3, ""))).unwrap();

    // Una actualización de la app trae la clave nueva y limita la vieja a lo ya publicado.
    let rotada = verificador(&incluido, &[publica(2, None), publica(1, Some(3))]);
    assert_eq!(abrir(&rotada, &mut almacen, hoy()).version, 3);
    let retirada = Err(ErrorInstalar::Paquete(ErrorPaquete::ClaveRetirada));
    assert_eq!(
        instalar(&rotada, &mut almacen, &firmado(1, &cuerpo(4, ""))),
        retirada
    );
    assert_eq!(
        instalar(&rotada, &mut almacen, &firmado(2, &cuerpo(4, ""))),
        Ok(4)
    );

    // Quien robó la clave 1 publicó una versión enorme para bloquear las siguientes. Al quitar la clave, no cuenta.
    let mut atacado = Memoria::default();
    instalar(&antes, &mut atacado, &firmado(1, &cuerpo(u64::MAX, ""))).unwrap();
    let nueva = verificador(&incluido, &[publica(2, None)]);
    let estado = abrir(&nueva, &mut atacado, hoy());
    assert_eq!((estado.version, estado.version_perdida), (1, None));
    assert_eq!(
        instalar(&nueva, &mut atacado, &firmado(2, &cuerpo(4, ""))),
        Ok(4)
    );
    assert_eq!(abrir(&nueva, &mut atacado, hoy()).version, 4);
}

#[test]
fn sin_poder_leer_la_marca_se_sigue_y_se_avisa() {
    let incluido = cuerpo(1, "");
    let v = verificador(&incluido, &[publica(1, None)]);
    let mut cambiado = Memoria::default();
    instalar(&v, &mut cambiado, &firmado(1, &cuerpo(7, ""))).unwrap();
    // Alguien puso uno anterior, y la marca no permite saberlo.
    cambiado.paquete = Some(firmado(1, &cuerpo(3, "")));
    for danada in [false, true] {
        let mut almacen = cambiado.clone();
        almacen.marca_ilegible = !danada;
        if danada {
            almacen.marca = Some(b"rota".to_vec());
        }
        // Avisa siempre, no solo la primera vez.
        for _ in 0..2 {
            let estado = abrir(&v, &mut almacen, hoy());
            assert!(estado.marca_sin_comprobar);
            assert_eq!((estado.version, estado.version_perdida), (3, None));
        }
        let ocho = instalar(&v, &mut almacen, &firmado(1, &cuerpo(8, "")));
        if danada {
            assert_eq!(ocho, Ok(8));
            assert!(!abrir(&v, &mut almacen, hoy()).marca_sin_comprobar);
        } else {
            assert_eq!(ocho, Err(ErrorInstalar::Almacen(ErrorAlmacen::Lectura)));
        }
    }
}

fn aprobar(semilla: u8, anterior: &[u8], cuerpo: &[u8]) -> Aprobacion {
    let clave = clave(semilla);
    Aprobacion {
        publica: clave.verifying_key().to_bytes(),
        firma: clave.sign(&mensaje_de_salto(anterior, cuerpo)).to_bytes(),
    }
}

#[test]
fn quien_firma_no_puede_saltarse_versiones() {
    let sin_nadie = |anterior: &[u8], nuevo: &[u8]| {
        comprobar_salto(anterior, nuevo, &[], APROBADORES_DE_SALTOS)
    };
    let tres = cuerpo(3, "");
    // Sirve el incluido en la app, sin firma, o el último firmado con cualquier clave.
    for anterior in [tres.clone(), firmado(1, &tres), firmado(2, &tres)] {
        assert_eq!(sin_nadie(&anterior, &cuerpo(4, "")), Ok(()));
        for repetida in [1, 2, 3] {
            let r = sin_nadie(&anterior, &cuerpo(repetida, "otro"));
            assert_eq!(r, Err(ErrorSalto::NoEsPosterior));
        }
        for nueva in [5, 30, u64::MAX] {
            let r = sin_nadie(&anterior, &cuerpo(nueva, ""));
            assert_eq!(r, Err(ErrorSalto::SinAprobar { anterior: 3, nueva }));
        }
    }
    let ultima = cuerpo(u64::MAX, "");
    assert_eq!(sin_nadie(&ultima, &ultima), Err(ErrorSalto::NoEsPosterior));
    let roto = Err(ErrorSalto::Paquete(ErrorPaquete::Estructura));
    assert_eq!(sin_nadie(b"QHAWAKP1corto", &tres), roto);
}

#[test]
fn un_salto_exige_dos_personas_y_vale_solo_para_ese_paquete() {
    assert!(APROBADORES_DE_SALTOS.is_empty());
    let (tres, nueve) = (firmado(1, &cuerpo(3, "")), cuerpo(9, ""));
    let aprobadores = [7, 8].map(|s| clave(s).verifying_key().to_bytes());
    let (ana, luz) = (aprobar(7, &tres, &nueve), aprobar(8, &tres, &nueve));
    let ajena = aprobar(9, &tres, &nueve);
    let probar = |cuerpo: &[u8], quienes: &[Aprobacion]| {
        comprobar_salto(&tres, cuerpo, quienes, &aprobadores)
    };
    assert_eq!(probar(&nueve, &[ana, luz]), Ok(()));
    for insuficiente in [vec![], vec![ana], vec![ana, ana], vec![ana, ajena]] {
        assert!(probar(&nueve, &insuficiente).is_err());
    }
    // Con otro contenido u otra versión no valen, y nunca permiten volver atrás.
    assert!(probar(&cuerpo(9, "otro"), &[ana, luz]).is_err());
    assert!(probar(&cuerpo(10, ""), &[ana, luz]).is_err());
    let dos = cuerpo(2, "");
    let atras = [aprobar(7, &tres, &dos), aprobar(8, &tres, &dos)];
    assert_eq!(probar(&dos, &atras), Err(ErrorSalto::NoEsPosterior));
    // La firma de un paquete no sirve como aprobación.
    let firma = clave(8).sign(&mensaje(&nueve)).to_bytes();
    assert!(probar(&nueve, &[ana, Aprobacion { firma, ..luz }]).is_err());
}

/// Se firmó por error la 900 y los teléfonos ya la tienen: la 4 no entra.
#[test]
fn se_sale_de_una_version_demasiado_alta() {
    let incluido = cuerpo(3, "");
    let antes = verificador(&incluido, &[publica(1, None)]);
    let mut bloqueado = Memoria::default();
    instalar(&antes, &mut bloqueado, &firmado(1, &cuerpo(900, ""))).unwrap();
    let cuatro = firmado(1, &cuerpo(4, ""));
    let anterior = Err(ErrorInstalar::VersionAnterior);
    assert_eq!(instalar(&antes, &mut bloqueado, &cuatro), anterior);

    // Una actualización de la app con un paquete incluido aún mayor. La numeración sigue desde ahí.
    let mut almacen = bloqueado.clone();
    let mayor = cuerpo(901, "");
    let app = verificador(&mayor, &[publica(1, None)]);
    let estado = abrir(&app, &mut almacen, hoy());
    assert_eq!(
        (estado.version, estado.procedencia, estado.version_perdida),
        (901, Procedencia::Incluido, None)
    );
    let siguiente = firmado(1, &cuerpo(902, ""));
    assert_eq!(instalar(&app, &mut almacen, &siguiente), Ok(902));

    // O una rotación que limita la clave a la última versión buena. La numeración vuelve a su sitio, incluso desde la
    // última posible, de la que no se podría salir por arriba.
    let mut al_limite = Memoria::default();
    instalar(&antes, &mut al_limite, &firmado(1, &cuerpo(u64::MAX, ""))).unwrap();
    for mut almacen in [bloqueado, al_limite] {
        let app = verificador(&incluido, &[publica(2, None), publica(1, Some(3))]);
        let estado = abrir(&app, &mut almacen, hoy());
        assert_eq!((estado.version, estado.version_perdida), (3, None));
        assert!(estado.guardado_descartado);
        let cuatro = firmado(2, &cuerpo(4, ""));
        assert_eq!(instalar(&app, &mut almacen, &cuatro), Ok(4));
        let estado = abrir(&app, &mut almacen, hoy());
        assert_eq!((estado.version, estado.guardado_descartado), (4, false));
    }
}
