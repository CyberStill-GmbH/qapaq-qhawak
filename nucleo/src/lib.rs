/// Devuelve la marca del catálogo para un identificador de paquete exacto.
pub fn clasificar(paquete: &[u8]) -> u8 {
    match paquete {
        b"com.anydesk.anydeskandroid"
        | b"com.teamviewer.teamviewer.market.mobile"
        | b"com.teamviewer.quicksupport.market"
        | b"com.teamviewer.host.market"
        | b"com.sand.airdroid"
        | b"com.sand.airdroidbiz"
        | b"com.carriez.flutter_hbb" => 1,
        b"com.google.android.marvin.talkback"
        | b"com.google.android.accessibility.switchaccess"
        | b"com.google.android.apps.accessibility.voiceaccess" => 2,
        _ => 0,
    }
}

/// Procesa el lote JNI. Kotlin separa los identificadores con un byte cero.
#[cfg(any(target_os = "android", test))]
fn clasificar_lote(entrada: &[u8]) -> Vec<u8> {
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
    use super::{clasificar, clasificar_lote};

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
            assert_eq!(clasificar(paquete.as_bytes()), 1, "{paquete}");
        }
    }

    #[test]
    fn reconoce_los_identificadores_de_accesibilidad_catalogados() {
        for paquete in [
            "com.google.android.marvin.talkback",
            "com.google.android.accessibility.switchaccess",
            "com.google.android.apps.accessibility.voiceaccess",
        ] {
            assert_eq!(clasificar(paquete.as_bytes()), 2, "{paquete}");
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
            assert_eq!(clasificar(paquete.as_bytes()), 0, "{paquete}");
        }
    }

    #[test]
    fn conserva_posiciones_duplicados_y_desconocidos_en_el_lote_jni() {
        let entrada = b"pe.ejemplo\0com.sand.airdroid\0com.google.android.marvin.talkback\0com.sand.airdroid\0org.otro";
        assert_eq!(clasificar_lote(entrada), [0, 1, 2, 1, 0]);
    }
}
