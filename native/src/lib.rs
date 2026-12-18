/// Sin coincidencia en el catálogo.
pub const NINGUNA: u8 = 0;
/// Herramienta de control remoto. Debe coincidir con `Marca.CONTROL_REMOTO` en Reglas.kt.
pub const CONTROL_REMOTO: u8 = 1;
/// Servicio de accesibilidad conocido. Debe coincidir con `Marca.ACCESIBILIDAD` en Reglas.kt.
pub const ACCESIBILIDAD: u8 = 2;

/// Devuelve la marca del catálogo para un identificador de paquete exacto.
///
/// La comparación es byte a byte y distingue mayúsculas. Una coincidencia identifica un nombre de
/// paquete, no la firma del editor.
pub fn clasificar(paquete: &[u8]) -> u8 {
    match paquete {
        b"com.anydesk.anydeskandroid"
        | b"com.teamviewer.teamviewer.market.mobile"
        | b"com.teamviewer.quicksupport.market"
        | b"com.teamviewer.host.market"
        | b"com.sand.airdroid"
        | b"com.sand.airdroidbiz"
        | b"com.carriez.flutter_hbb" => CONTROL_REMOTO,
        b"com.google.android.marvin.talkback"
        | b"com.google.android.accessibility.switchaccess"
        | b"com.google.android.apps.accessibility.voiceaccess" => ACCESIBILIDAD,
        _ => NINGUNA,
    }
}

/// Procesa el lote JNI. Kotlin separa los identificadores con un byte cero y omite la llamada sin paquetes.
/// Un lote de cero bytes representa un único identificador vacío.
/// Devuelve una marca por identificador, en el mismo orden.
pub fn clasificar_lote(entrada: &[u8]) -> Vec<u8> {
    entrada.split(|&byte| byte == 0).map(clasificar).collect()
}

#[cfg(target_os = "android")]
mod android {
    use jni::objects::{JByteArray, JObject};
    use jni::sys::jbyteArray;
    use jni::JNIEnv;
    use std::ptr;

    #[no_mangle]
    pub extern "system" fn Java_pe_qapaq_qhawak_Motor_procesar(
        mut env: JNIEnv,
        _motor: JObject,
        entrada: JByteArray,
    ) -> jbyteArray {
        let resultado = env.convert_byte_array(&entrada).and_then(|bytes| {
            let marcas = super::clasificar_lote(&bytes);
            env.byte_array_from_slice(&marcas)
        });
        match resultado {
            Ok(array) => array.into_raw(),
            Err(_) => {
                if matches!(env.exception_check(), Ok(false)) {
                    let _ =
                        env.throw_new("java/lang/IllegalStateException", "Error al leer el lote");
                }
                ptr::null_mut()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{clasificar, clasificar_lote, ACCESIBILIDAD, CONTROL_REMOTO, NINGUNA};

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
}
