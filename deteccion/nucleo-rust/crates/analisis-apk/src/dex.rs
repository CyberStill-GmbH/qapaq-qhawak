//! Tablas de nombres de un DEX. No se lee ninguna instrucción: que un nombre figure no prueba que se use.

use std::collections::{BTreeMap, BTreeSet};

use dominio::{Aparicion, MotivoParcial, Referencia};

use crate::binario::{fila, u16_en, u32_en};

/// Qué se busca. Una llamada heredada figura con la clase de la app: por eso algunas filas no piden clase, sino que
/// el código conozca la de Android y que el método tenga la misma forma.
struct Vigilada {
    clase: &'static str,
    metodo: Option<&'static str>,
    heredada: Option<&'static str>,
    referencia: Referencia,
}

const fn de(clase: &'static str, metodo: Option<&'static str>, referencia: Referencia) -> Vigilada {
    Vigilada {
        clase,
        metodo,
        heredada: None,
        referencia,
    }
}

const fn heredable(
    clase: &'static str,
    metodo: &'static str,
    forma: &'static str,
    referencia: Referencia,
) -> Vigilada {
    Vigilada {
        clase,
        metodo: Some(metodo),
        heredada: Some(forma),
        referencia,
    }
}

const SERVICIO: &str = "Landroid/accessibilityservice/AccessibilityService;";

const VIGILADAS: [Vigilada; 21] = {
    use Referencia::{
        CapturaDePantalla, CargaDinamica, Gestos, Instalacion, OcultarIcono, Reflexion, Sms,
    };
    const NUEVO: Option<&str> = Some("<init>");
    [
        de("Ldalvik/system/DexClassLoader;", NUEVO, CargaDinamica),
        de(
            "Ldalvik/system/InMemoryDexClassLoader;",
            NUEVO,
            CargaDinamica,
        ),
        de(
            "Ldalvik/system/DelegateLastClassLoader;",
            NUEVO,
            CargaDinamica,
        ),
        de("Ldalvik/system/BaseDexClassLoader;", NUEVO, CargaDinamica),
        de("Ldalvik/system/PathClassLoader;", NUEVO, CargaDinamica),
        de("Ldalvik/system/DexFile;", NUEVO, CargaDinamica),
        de("Ldalvik/system/DexFile;", Some("loadDex"), CargaDinamica),
        heredable(
            "Landroid/app/AppComponentFactory;",
            "instantiateClassLoader",
            "LLL",
            CargaDinamica,
        ),
        de("Ljava/lang/reflect/Method;", Some("invoke"), Reflexion),
        de("Ljava/lang/Class;", Some("forName"), Reflexion),
        de(
            "Landroid/media/projection/MediaProjection;",
            None,
            CapturaDePantalla,
        ),
        heredable(SERVICIO, "takeScreenshot", "VILL", CapturaDePantalla),
        heredable(SERVICIO, "dispatchGesture", "ZLLL", Gestos),
        heredable(SERVICIO, "performGlobalAction", "ZI", Gestos),
        de("Landroid/telephony/SmsManager;", None, Sms),
        de("Landroid/provider/Telephony$Sms;", None, Sms),
        de("Landroid/provider/Telephony$Sms$Intents;", None, Sms),
        de(
            "Landroid/content/pm/PackageInstaller;",
            Some("createSession"),
            Instalacion,
        ),
        de(
            "Landroid/content/pm/PackageInstaller;",
            Some("openSession"),
            Instalacion,
        ),
        de(
            "Landroid/content/pm/PackageInstaller$Session;",
            None,
            Instalacion,
        ),
        de(
            "Landroid/content/pm/PackageManager;",
            Some("setComponentEnabledSetting"),
            OcultarIcono,
        ),
    ]
};

/// Clases cuyo nombre como texto ya dice algo. Las demás están en casi todas las apps.
const EN_TEXTO: [(&str, Referencia); 9] = [
    ("dalvik/system/DexClassLoader", Referencia::CargaDinamica),
    (
        "dalvik/system/InMemoryDexClassLoader",
        Referencia::CargaDinamica,
    ),
    (
        "dalvik/system/DelegateLastClassLoader",
        Referencia::CargaDinamica,
    ),
    ("dalvik/system/DexFile", Referencia::CargaDinamica),
    (
        "android/media/projection/MediaProjection",
        Referencia::CapturaDePantalla,
    ),
    ("android/telephony/SmsManager", Referencia::Sms),
    ("android/provider/Telephony$Sms", Referencia::Sms),
    (
        "android/content/pm/PackageInstaller$Session",
        Referencia::Instalacion,
    ),
    ("dispatchGesture", Referencia::Gestos),
];

/// Lo que se va juntando de todos los DEX de la app.
pub(crate) struct Buscador {
    textos: BTreeMap<Vec<u8>, Referencia>,
    pub(crate) vistas: BTreeMap<Referencia, Aparicion>,
}

/// Rarezas de un archivo.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Rarezas {
    pub(crate) malformado: bool,
    /// Mide más de lo que declara.
    pub(crate) sobra: bool,
}

impl Buscador {
    pub(crate) fn nuevo() -> Self {
        let mut textos = BTreeMap::new();
        for (nombre, referencia) in EN_TEXTO {
            textos.insert(nombre.as_bytes().to_vec(), referencia);
            textos.insert(nombre.replace('/', ".").into_bytes(), referencia);
            textos.insert(format!("L{nombre};").into_bytes(), referencia);
        }
        Self {
            textos,
            vistas: BTreeMap::new(),
        }
    }

    fn anotar(&mut self, referencia: Referencia, aparicion: Aparicion) {
        let actual = self.vistas.entry(referencia).or_insert(aparicion);
        // `Metodo` va antes que `Texto`: la aparición más concreta gana.
        *actual = (*actual).min(aparicion);
    }

    /// Lee todos los archivos lógicos. `filas` limita la suma de sus tablas, para que muchas cabeceras no repitan la
    /// misma tabla sin fin.
    pub(crate) fn leer(&mut self, bytes: &[u8], filas: u32) -> Result<Rarezas, MotivoParcial> {
        let mut rarezas = Rarezas::default();
        let mut quedan = filas;
        let mut en = 0;
        while let Some(resto) = bytes.get(en..).filter(|r| !r.is_empty()) {
            let version = resto
                .get(4..7)
                .filter(|_| resto.starts_with(b"dex\n"))
                .and_then(|v| std::str::from_utf8(v).ok())
                .and_then(|v| v.parse::<u16>().ok());
            let (Some(version), Some(largo)) = (version, u32_en(resto, 32)) else {
                rarezas.malformado = true;
                break;
            };
            rarezas.malformado |= !self.archivo_logico(bytes, resto, &mut quedan)?;
            let largo = largo as usize;
            if version < 41 {
                rarezas.malformado |= largo > resto.len();
                rarezas.sobra |= largo < resto.len();
                break;
            }
            if largo < 0x78 {
                rarezas.malformado = true;
                break;
            }
            en = en.saturating_add(largo);
        }
        Ok(rarezas)
    }

    /// Devuelve `false` si una tabla no cabe o usa índices imposibles. Lo demás se lee igual.
    fn archivo_logico(
        &mut self,
        bytes: &[u8],
        cabecera: &[u8],
        quedan: &mut u32,
    ) -> Result<bool, MotivoParcial> {
        let tabla = |en| u32_en(cabecera, en).zip(u32_en(cabecera, en + 4));
        let (Some(textos), Some(tipos), Some(formas), Some(metodos)) =
            (tabla(0x38), tabla(0x40), tabla(0x48), tabla(0x58))
        else {
            return Ok(false);
        };
        let total = u64::from(textos.0) + u64::from(tipos.0) + u64::from(metodos.0);
        *quedan = u32::try_from(total)
            .ok()
            .and_then(|t| quedan.checked_sub(t))
            .ok_or(MotivoParcial::Tablas)?;
        let texto = |i: u32| {
            (i < textos.0)
                .then(|| fila(bytes, textos.1, i, 4))
                .flatten()
                .and_then(|f| u32_en(f, 0))
                .and_then(|en| cadena(bytes, en as usize))
        };
        let mut bien = true;
        for i in 0..textos.0 {
            match texto(i) {
                Some(t) => {
                    if let Some(&referencia) = self.textos.get(t) {
                        self.anotar(referencia, Aparicion::Texto);
                    }
                }
                None => {
                    bien = false;
                    break;
                }
            }
        }
        let mut clases = Vec::new();
        for i in 0..tipos.0 {
            let descriptor = fila(bytes, tipos.1, i, 4)
                .and_then(|f| u32_en(f, 0))
                .and_then(texto);
            let Some(descriptor) = descriptor else {
                bien = false;
                break;
            };
            clases.push(descriptor);
        }
        let conocidas: BTreeSet<&[u8]> = clases
            .iter()
            .copied()
            .filter(|c| VIGILADAS.iter().any(|v| v.clase.as_bytes() == *c))
            .collect();
        for i in 0..metodos.0 {
            let metodo = fila(bytes, metodos.1, i, 8).and_then(|f| {
                let clase = clases.get(usize::from(u16_en(f, 0)?))?;
                Some((*clase, u16_en(f, 2)?, texto(u32_en(f, 4)?)?))
            });
            let Some((clase, forma, nombre)) = metodo else {
                bien = false;
                break;
            };
            let propio = !conocidas.contains(clase);
            for v in &VIGILADAS {
                let mismo_nombre = v.metodo.is_none_or(|m| m.as_bytes() == nombre);
                let coincide = if propio {
                    mismo_nombre
                        && conocidas.contains(v.clase.as_bytes())
                        && v.heredada.is_some_and(|esperada| {
                            u32::from(forma) < formas.0
                                && fila(bytes, formas.1, u32::from(forma), 12)
                                    .and_then(|f| u32_en(f, 0))
                                    .and_then(texto)
                                    == Some(esperada.as_bytes())
                        })
                } else {
                    mismo_nombre && v.clase.as_bytes() == clase
                };
                if coincide {
                    self.anotar(v.referencia, Aparicion::Metodo);
                }
            }
        }
        Ok(bien)
    }
}

/// Texto terminado en cero, después de su largo. No se decodifica: solo se compara.
fn cadena(bytes: &[u8], en: usize) -> Option<&[u8]> {
    let resto = bytes.get(en..)?;
    let largo = resto.iter().take(5).position(|b| b & 0x80 == 0)? + 1;
    let texto = resto.get(largo..)?;
    // Ningún nombre vigilado se acerca a este largo: basta con saber que es otro.
    let visible = texto.get(..256.min(texto.len()))?;
    let fin = visible.iter().position(|b| *b == 0);
    match fin {
        Some(fin) => visible.get(..fin),
        None if texto.len() > 256 => Some(visible),
        None => None,
    }
}
