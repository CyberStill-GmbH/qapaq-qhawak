//! Clasificador de identificadores de paquete de Qapaq Qhawak.
//!
//! Kotlin entrega un lote de identificadores separados por un byte cero y recibe una marca por
//! identificador, en el mismo orden. El contrato de marcas está descrito en
//! `docs/adr/0005-contrato-de-marcas.md` y el endurecimiento de la frontera JNI en
//! `docs/adr/0007-endurecimiento-del-motor.md`.

pub mod catalogo;

/// Sin coincidencia en el catálogo.
pub const NINGUNA: u8 = 0;
/// Herramienta de control remoto. Debe coincidir con `Marca.CONTROL_REMOTO` en Reglas.kt.
pub const CONTROL_REMOTO: u8 = 1;
/// Servicio de accesibilidad conocido. Debe coincidir con `Marca.ACCESIBILIDAD` en Reglas.kt.
pub const ACCESIBILIDAD: u8 = 2;

/// Separador del lote JNI. Un identificador de paquete Android válido nunca lo contiene.
pub const SEPARADOR: u8 = 0;

/// Devuelve la marca del catálogo para un identificador de paquete exacto.
///
/// La comparación es byte a byte y distingue mayúsculas. Una coincidencia identifica un nombre de
/// paquete, no la firma del editor.
pub fn clasificar(paquete: &[u8]) -> u8 {
    catalogo::marca(paquete)
}

/// Procesa el lote JNI. Kotlin separa los identificadores con un byte cero y omite la llamada sin paquetes.
/// Un lote de cero bytes representa un único identificador vacío. Devuelve una marca por identificador, en
/// el mismo orden.
pub fn clasificar_lote(entrada: &[u8]) -> Vec<u8> {
    let mut marcas = Vec::with_capacity(entrada.iter().filter(|&&b| b == SEPARADOR).count() + 1);
    marcas.extend(entrada.split(|&byte| byte == SEPARADOR).map(clasificar));
    marcas
}

/// Motivo por el que la frontera nativa no pudo devolver marcas.
#[derive(Debug, PartialEq, Eq)]
pub enum Fallo<E> {
    /// La operación devolvió un error, por ejemplo de la máquina virtual de Java.
    Error(E),
    /// La operación entró en pánico. El pánico se contiene antes de cruzar la frontera.
    Panico,
}

/// Ejecuta `operacion` y convierte un pánico en [`Fallo::Panico`].
///
/// Desde Rust 1.81 un pánico que sale de una función `extern "system"` aborta el proceso. La aplicación
/// prefiere degradar la revisión a «Sin verificar» antes que cerrarse, por lo que toda entrada JNI pasa por
/// aquí. Requiere `panic = "unwind"` en el perfil de compilación.
pub fn proteger<T, E>(operacion: impl FnOnce() -> Result<T, E>) -> Result<T, Fallo<E>> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(operacion)) {
        Ok(resultado) => resultado.map_err(Fallo::Error),
        Err(carga) => {
            // Soltar la carga del pánico ejecuta su Drop, que también podría entrar en pánico
            // (mismo criterio que uniffi-rs, `rustcalls.rs`).
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || drop(carga)));
            Err(Fallo::Panico)
        }
    }
}

#[cfg(target_os = "android")]
mod android {
    use super::{Fallo, clasificar_lote, proteger};
    use jni::JNIEnv;
    use jni::objects::{JByteArray, JObject};
    use jni::sys::jbyteArray;
    use std::ptr;

    /// `Motor.procesar(ByteArray): ByteArray`. Devuelve null con una excepción Java pendiente si falla.
    // El símbolo exportado es la única forma de enlazar con `external fun`. #[no_mangle] lo exporta
    // desde la biblioteca aunque el módulo sea privado.
    #[allow(unsafe_code, unreachable_pub)]
    #[unsafe(no_mangle)]
    pub extern "system" fn Java_pe_qapaq_qhawak_Motor_procesar<'local>(
        mut env: JNIEnv<'local>,
        _motor: JObject<'local>,
        entrada: JByteArray<'local>,
    ) -> jbyteArray {
        let resultado = proteger(|| {
            let bytes = env.convert_byte_array(&entrada)?;
            env.byte_array_from_slice(&clasificar_lote(&bytes))
        });
        match resultado {
            Ok(array) => array.into_raw(),
            Err(fallo) => {
                let mensaje = match fallo {
                    Fallo::Error(_) => "Error al leer el lote",
                    Fallo::Panico => "El clasificador nativo se detuvo de forma inesperada",
                };
                // Si la JVM ya tiene una excepción pendiente se conserva, porque describe la causa original.
                if matches!(env.exception_check(), Ok(false)) {
                    let _ = env.throw_new("java/lang/IllegalStateException", mensaje);
                }
                ptr::null_mut()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ACCESIBILIDAD, CONTROL_REMOTO, Fallo, NINGUNA, SEPARADOR, catalogo::CATALOGO, clasificar,
        clasificar_lote, proteger,
    };

    #[test]
    fn identifica_todos_los_paquetes_de_control_remoto() {
        for paquete in [
            "com.anydesk.anydeskandroid",
            "com.teamviewer.teamviewer.market.mobile",
            "com.teamviewer.quicksupport.market",
            "com.teamviewer.host.market",
            "com.sand.airdroid",
            "com.sand.airdroidbiz",
            "com.carriez.flutter_hbb",
            "com.anydesk.adcontrol.ad1",
            "com.logmein.rescuemobile",
            "com.splashtop.sos",
            "com.splashtop.streamer.addon.knox",
            "com.zoho.assist.agent",
        ] {
            assert_eq!(clasificar(paquete.as_bytes()), CONTROL_REMOTO, "{paquete}");
        }
    }

    #[test]
    fn reconoce_los_identificadores_de_accesibilidad_catalogados() {
        for paquete in [
            "com.google.android.marvin.talkback",
            "com.google.android.accessibility.switchaccess",
            "com.google.android.apps.accessibility.voiceaccess",
        ] {
            assert_eq!(clasificar(paquete.as_bytes()), ACCESIBILIDAD, "{paquete}");
        }
    }

    #[test]
    fn exige_coincidencia_completa_y_respeta_mayusculas() {
        for paquete in [
            "",
            "com.google.android.marvin.talkback.extra",
            "net.com.sand.airdroid",
            "com.sand.AirDroid",
            "com.anydesk",
        ] {
            assert_eq!(clasificar(paquete.as_bytes()), NINGUNA, "{paquete}");
        }
    }

    #[test]
    fn conserva_posiciones_duplicados_y_desconocidos_en_el_lote_jni() {
        let entrada = b"pe.ejemplo\0com.sand.airdroid\0com.google.android.marvin.talkback\0com.sand.airdroid\0org.otro";
        assert_eq!(clasificar_lote(entrada), [0, 1, 2, 1, 0]);
    }

    #[test]
    fn las_marcas_son_bits_disjuntos() {
        assert_eq!(NINGUNA, 0);
        assert_eq!(CONTROL_REMOTO & ACCESIBILIDAD, 0);
        assert!(CONTROL_REMOTO.is_power_of_two() && ACCESIBILIDAD.is_power_of_two());
    }

    #[test]
    fn un_lote_de_un_elemento_devuelve_una_marca() {
        assert_eq!(
            clasificar_lote(b"com.teamviewer.host.market"),
            [CONTROL_REMOTO]
        );
    }

    #[test]
    fn un_separador_final_produce_una_entrada_vacia_sin_coincidencia() {
        assert_eq!(
            clasificar_lote(b"com.sand.airdroid\0"),
            [CONTROL_REMOTO, NINGUNA]
        );
    }

    #[test]
    fn acepta_bytes_no_ascii_sin_coincidir() {
        assert_eq!(
            clasificar_lote("com.sand.airdröid\0ñ".as_bytes()),
            [NINGUNA, NINGUNA]
        );
    }

    #[test]
    fn un_panico_se_contiene_y_un_error_se_conserva() {
        let panico: Result<(), Fallo<()>> = proteger(|| panic!("prueba"));
        assert_eq!(panico, Err(Fallo::Panico));
        assert_eq!(proteger(|| Err::<(), _>("jvm")), Err(Fallo::Error("jvm")));
        assert_eq!(proteger(|| Ok::<_, ()>(7)), Ok(7));
    }

    /// Generador congruencial determinista: las pruebas de propiedades son reproducibles sin dependencias.
    struct Semilla(u64);

    impl Semilla {
        fn siguiente(&mut self) -> u64 {
            // Constantes de PCG / Knuth MMIX.
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            self.0 >> 33
        }

        fn indice(&mut self, limite: usize) -> usize {
            (self.siguiente() % limite as u64) as usize
        }
    }

    /// Variantes cercanas a una entrada real: cambio de un byte, recorte, extensión y cambio de caja.
    fn variante(semilla: &mut Semilla, base: &[u8]) -> Vec<u8> {
        let mut v = base.to_vec();
        match semilla.indice(4) {
            0 => {
                let i = semilla.indice(v.len());
                v[i] = v[i].wrapping_add(1 + semilla.indice(200) as u8);
            }
            1 => v.truncate(semilla.indice(v.len())),
            2 => v.extend_from_slice(b".x"),
            _ => {
                let i = semilla.indice(v.len());
                v[i] = v[i].to_ascii_uppercase();
            }
        }
        v
    }

    #[test]
    fn propiedad_solo_coincide_un_identificador_identico() {
        let mut semilla = Semilla(0x5eed);
        for _ in 0..20_000 {
            let base = CATALOGO[semilla.indice(CATALOGO.len())];
            let candidato = variante(&mut semilla, base.paquete.as_bytes());
            let esperado = CATALOGO
                .iter()
                .find(|e| e.paquete.as_bytes() == candidato.as_slice())
                .map_or(NINGUNA, |e| e.marca);
            assert_eq!(clasificar(&candidato), esperado, "{candidato:?}");
        }
    }

    #[test]
    fn propiedad_el_lote_equivale_a_clasificar_cada_elemento() {
        let mut semilla = Semilla(42);
        for _ in 0..2_000 {
            let elementos: Vec<Vec<u8>> = (0..1 + semilla.indice(40))
                .map(|_| {
                    let base = CATALOGO[semilla.indice(CATALOGO.len())].paquete.as_bytes();
                    if semilla.indice(2) == 0 {
                        base.to_vec()
                    } else {
                        variante(&mut semilla, base)
                            .into_iter()
                            .filter(|&b| b != SEPARADOR)
                            .collect()
                    }
                })
                .collect();
            let lote = elementos.join(&SEPARADOR);
            let esperado: Vec<u8> = elementos.iter().map(|e| clasificar(e)).collect();
            assert_eq!(clasificar_lote(&lote), esperado);
        }
    }
}
