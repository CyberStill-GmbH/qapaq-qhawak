/// Control remoto del catálogo local.
pub const MARCA_CONTROL_REMOTO: u8 = 1;
/// Accesibilidad conocida del catálogo local.
pub const MARCA_ACCESIBILIDAD_CONOCIDA: u8 = 2;

/// Coincidencia exacta de identificador. No autentica la firma.
pub fn clasificar(paquete: &[u8]) -> u8 {
    match paquete {
        b"com.anydesk.anydeskandroid"
        | b"com.teamviewer.teamviewer.market.mobile"
        | b"com.teamviewer.quicksupport.market"
        | b"com.teamviewer.host.market"
        | b"com.sand.airdroid"
        | b"com.sand.airdroidbiz"
        | b"com.carriez.flutter_hbb" => MARCA_CONTROL_REMOTO,
        b"com.google.android.marvin.talkback"
        | b"com.google.android.accessibility.switchaccess"
        | b"com.google.android.apps.accessibility.voiceaccess" => MARCA_ACCESIBILIDAD_CONOCIDA,
        _ => 0,
    }
}

/// Procesa un lote delimitado por bytes cero. No cruza JNI: UniFFI clasifica paquete a paquete.
pub fn clasificar_lote(entrada: &[u8]) -> Vec<u8> {
    entrada.split(|&byte| byte == 0).map(clasificar).collect()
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
