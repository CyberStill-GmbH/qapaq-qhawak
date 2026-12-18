/// Cada posición del resultado corresponde al paquete en la misma posición de entrada.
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
            let marcas: Vec<_> = bytes.split(|&b| b == 0).map(super::clasificar).collect();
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
    use super::clasificar;

    #[test]
    fn identifica_familias_por_id_exacto() {
        for paquete in [
            "com.anydesk.anydeskandroid",
            "com.teamviewer.host.market",
            "com.sand.airdroid",
            "com.carriez.flutter_hbb",
        ] {
            assert_eq!(clasificar(paquete.as_bytes()), 1);
        }
        assert_eq!(clasificar(b"com.google.android.marvin.talkback"), 2);
        assert_eq!(clasificar(b"com.google.android.marvin.talkback.extra"), 0);
        assert_eq!(clasificar(b""), 0);
    }
}
