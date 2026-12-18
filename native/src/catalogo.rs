//! Catálogo de identificadores de paquete.
//!
//! La tabla se declara una sola vez con la macro `catalogo!`, que genera dos cosas:
//!
//! - [`CATALOGO`], los datos de cada entrada con el producto y la fuente pública que documenta el
//!   identificador, como pide la guía de contribución.
//! - [`marca`], un `match` sobre patrones literales de bytes. El compilador lo optimiza como un árbol de
//!   decisión por longitud y contenido, sin recorrer la tabla. Es la ruta que usa la clasificación.
//! - [`buscar`], que devuelve la entrada completa para pruebas y documentación.
//!
//! Las pruebas comprueban el orden, la unicidad, la gramática de cada identificador, la fuente y que el
//! `match` y la tabla coinciden.

use crate::{ACCESIBILIDAD, CONTROL_REMOTO};

/// Una entrada del catálogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entrada {
    /// Identificador de paquete exacto, sensible a mayúsculas.
    pub paquete: &'static str,
    /// Marca que se devuelve al coincidir.
    pub marca: u8,
    /// Nombre del producto, para la documentación y las pruebas.
    pub producto: &'static str,
    /// Página pública que asocia el identificador con el producto.
    pub fuente: &'static str,
}

/// Convierte el literal de bytes del patrón en el texto de la entrada al compilar.
const fn texto(bytes: &'static [u8]) -> &'static str {
    match core::str::from_utf8(bytes) {
        Ok(texto) => texto,
        Err(_) => panic!("Un identificador del catálogo no es UTF-8"),
    }
}

macro_rules! catalogo {
    ($($paquete:literal => $marca:expr, $producto:literal, $fuente:literal;)+) => {
        /// Catálogo ordenado por los bytes de `paquete`.
        pub static CATALOGO: &[Entrada] = &[
            $(Entrada { paquete: texto($paquete), marca: $marca, producto: $producto, fuente: $fuente },)+
        ];

        /// Busca un identificador exacto.
        pub fn buscar(paquete: &[u8]) -> Option<&'static Entrada> {
            let mut _indice = 0usize;
            $(
                if paquete == $paquete {
                    return Some(&CATALOGO[_indice]);
                }
                _indice += 1;
            )+
            None
        }

        /// Marca del identificador exacto, o `NINGUNA`. Es la ruta rápida que usa la clasificación.
        pub fn marca(paquete: &[u8]) -> u8 {
            match paquete {
                $($paquete => $marca,)+
                _ => crate::NINGUNA,
            }
        }
    };
}

catalogo! {
    b"com.anydesk.adcontrol.ad1" => CONTROL_REMOTO, "AnyDesk plugin ad1",
        "https://play.google.com/store/apps/details?id=com.anydesk.adcontrol.ad1";
    b"com.anydesk.anydeskandroid" => CONTROL_REMOTO, "AnyDesk",
        "https://play.google.com/store/apps/details?id=com.anydesk.anydeskandroid";
    b"com.carriez.flutter_hbb" => CONTROL_REMOTO, "RustDesk",
        "https://github.com/rustdesk/rustdesk/blob/master/flutter/android/app/build.gradle";
    b"com.google.android.accessibility.switchaccess" => ACCESIBILIDAD, "Accesibilidad con interruptores",
        "https://play.google.com/store/apps/details?id=com.google.android.accessibility.switchaccess";
    b"com.google.android.apps.accessibility.voiceaccess" => ACCESIBILIDAD, "Voice Access",
        "https://play.google.com/store/apps/details?id=com.google.android.apps.accessibility.voiceaccess";
    b"com.google.android.marvin.talkback" => ACCESIBILIDAD, "TalkBack (Android Accessibility Suite)",
        "https://play.google.com/store/apps/details?id=com.google.android.marvin.talkback";
    b"com.logmein.rescuemobile" => CONTROL_REMOTO, "LogMeIn Rescue Customer",
        "https://play.google.com/store/apps/details?id=com.logmein.rescuemobile";
    b"com.sand.airdroid" => CONTROL_REMOTO, "AirDroid",
        "https://play.google.com/store/apps/details?id=com.sand.airdroid";
    b"com.sand.airdroidbiz" => CONTROL_REMOTO, "AirDroid Business",
        "https://play.google.com/store/apps/details?id=com.sand.airdroidbiz";
    b"com.splashtop.sos" => CONTROL_REMOTO, "Splashtop SOS",
        "https://play.google.com/store/apps/details?id=com.splashtop.sos";
    b"com.splashtop.streamer.addon.knox" => CONTROL_REMOTO, "Splashtop Add-on: Samsung",
        "https://play.google.com/store/apps/details?id=com.splashtop.streamer.addon.knox";
    b"com.teamviewer.host.market" => CONTROL_REMOTO, "TeamViewer Host",
        "https://play.google.com/store/apps/details?id=com.teamviewer.host.market";
    b"com.teamviewer.quicksupport.market" => CONTROL_REMOTO, "TeamViewer QuickSupport",
        "https://play.google.com/store/apps/details?id=com.teamviewer.quicksupport.market";
    b"com.teamviewer.teamviewer.market.mobile" => CONTROL_REMOTO, "TeamViewer Remote Control",
        "https://play.google.com/store/apps/details?id=com.teamviewer.teamviewer.market.mobile";
    b"com.zoho.assist.agent" => CONTROL_REMOTO, "Zoho Assist (aplicación del cliente)",
        "https://play.google.com/store/apps/details?id=com.zoho.assist.agent";
}

/// Gramática de `applicationId` de Android: dos o más segmentos separados por puntos. Cada segmento empieza
/// por una letra ASCII y continúa con letras, dígitos o `_`.
pub fn es_identificador_valido(paquete: &str) -> bool {
    let mut segmentos = 0;
    for segmento in paquete.split('.') {
        let mut caracteres = segmento.chars();
        let valido = caracteres.next().is_some_and(|c| c.is_ascii_alphabetic())
            && caracteres.all(|c| c.is_ascii_alphanumeric() || c == '_');
        if !valido {
            return false;
        }
        segmentos += 1;
    }
    segmentos >= 2
}

#[cfg(test)]
mod tests {
    use super::{CATALOGO, buscar, es_identificador_valido, marca};
    use crate::{ACCESIBILIDAD, CONTROL_REMOTO, NINGUNA};

    #[test]
    fn esta_ordenado_por_bytes_y_sin_duplicados() {
        for par in CATALOGO.windows(2) {
            assert!(
                par[0].paquete.as_bytes() < par[1].paquete.as_bytes(),
                "{} debe ir antes que {}",
                par[0].paquete,
                par[1].paquete
            );
        }
    }

    #[test]
    fn cada_entrada_es_valida_y_documenta_su_fuente() {
        for e in CATALOGO {
            assert!(es_identificador_valido(e.paquete), "{}", e.paquete);
            assert!(
                e.marca == CONTROL_REMOTO || e.marca == ACCESIBILIDAD,
                "{}",
                e.paquete
            );
            assert!(!e.producto.trim().is_empty(), "{}", e.paquete);
            assert!(e.fuente.starts_with("https://"), "{}", e.paquete);
            if e.fuente.starts_with("https://play.google.com/") {
                assert!(
                    e.fuente.ends_with(&format!("?id={}", e.paquete)),
                    "{}",
                    e.paquete
                );
            }
        }
    }

    #[test]
    fn la_busqueda_y_el_match_coinciden_con_la_tabla() {
        for e in CATALOGO {
            assert_eq!(buscar(e.paquete.as_bytes()), Some(e));
            assert_eq!(marca(e.paquete.as_bytes()), e.marca);
        }
        for ajeno in [&b""[..], b"zzz.final", b"aaa.inicio", &[b'a'; 300]] {
            assert_eq!(buscar(ajeno), None);
            assert_eq!(marca(ajeno), NINGUNA);
        }
    }

    #[test]
    fn aplica_la_gramatica_de_identificadores_android() {
        for valido in [
            "com.a",
            "pe.qapaq.qhawak",
            "com.carriez.flutter_hbb",
            "a1.b_2",
        ] {
            assert!(es_identificador_valido(valido), "{valido}");
        }
        for invalido in [
            "", "com", ".com.a", "com.a.", "com..a", "1com.a", "com._a", "com.a-b", "com.ñ",
        ] {
            assert!(!es_identificador_valido(invalido), "{invalido}");
        }
    }
}
