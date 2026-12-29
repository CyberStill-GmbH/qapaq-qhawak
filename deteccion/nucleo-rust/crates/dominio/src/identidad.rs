//! Identificadores validados. Los errores no repiten el valor recibido, que puede ser privado.

use core::fmt;

/// Un valor no cumple el formato de su tipo. Solo nombra el tipo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DatoInvalido(pub &'static str);

impl fmt::Display for DatoInvalido {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} con formato inválido", self.0)
    }
}

impl std::error::Error for DatoInvalido {}

/// Nombre de paquete de Android.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Paquete(String);

impl Paquete {
    /// Longitud máxima admitida, en bytes.
    pub const LARGO_MAXIMO: usize = 255;

    /// Admite cualquier nombre que Android pueda instalar, aunque sea raro, como `.a` o `a..b`. Rechazarlo dejaría
    /// sin revisar a la app que lo usa.
    pub fn nuevo(texto: &str) -> Result<Self, DatoInvalido> {
        let valido = texto.len() <= Self::LARGO_MAXIMO
            && texto.bytes().any(|b| b.is_ascii_alphabetic())
            && texto
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.');
        if valido {
            Ok(Self(texto.to_owned()))
        } else {
            Err(DatoInvalido("paquete"))
        }
    }

    /// El instalador de Android, con el nombre que le dé cada fabricante, instala archivos descargados. No es una
    /// tienda. El nombre solo vale si se comprobó que venía con el teléfono.
    pub fn es_instalador_de_archivos(&self) -> bool {
        self.0.to_ascii_lowercase().contains("packageinstaller")
    }

    /// Para los nombres de un catálogo: exige la forma habitual, porque otra sería una errata. Segmentos separados
    /// por puntos que empiezan por letra, o `android`.
    pub fn de_catalogo(texto: &str) -> Result<Self, DatoInvalido> {
        let segmento_valido = |segmento: &str| {
            segmento.starts_with(|c: char| c.is_ascii_alphabetic())
                && segmento
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_')
        };
        let valido = texto.len() <= Self::LARGO_MAXIMO
            && (texto == "android" || texto.contains('.'))
            && texto.split('.').all(segmento_valido);
        if valido {
            Ok(Self(texto.to_owned()))
        } else {
            Err(DatoInvalido("paquete"))
        }
    }

    /// Texto del identificador.
    pub fn texto(&self) -> &str {
        &self.0
    }
}

/// Huella criptográfica de `N` bytes, en hexadecimal minúsculo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Huella<const N: usize>([u8; N]);

/// Huella propia del motor.
pub type HuellaSha256 = Huella<32>;
/// Solo para comparar con indicadores externos que publican SHA-1. No sirve para confiar en una app.
pub type HuellaSha1 = Huella<20>;

impl<const N: usize> Huella<N> {
    /// A partir de los bytes ya calculados.
    pub const fn desde_bytes(bytes: [u8; N]) -> Self {
        Self(bytes)
    }

    /// Bytes de la huella.
    pub const fn bytes(&self) -> &[u8; N] {
        &self.0
    }

    /// Lee exactamente `2 * N` dígitos hexadecimales en minúscula.
    pub fn desde_hex(texto: &str) -> Result<Self, DatoInvalido> {
        let digito = |b: u8| match b {
            b'0'..=b'9' => Ok(b - b'0'),
            b'a'..=b'f' => Ok(b - b'a' + 10),
            _ => Err(DatoInvalido("huella")),
        };
        if texto.len() != N * 2 {
            return Err(DatoInvalido("huella"));
        }
        let mut bytes = [0u8; N];
        let (pares, _) = texto.as_bytes().as_chunks::<2>();
        for (salida, [alto, bajo]) in bytes.iter_mut().zip(pares) {
            *salida = digito(*alto)? * 16 + digito(*bajo)?;
        }
        Ok(Self(bytes))
    }
}

impl<const N: usize> fmt::Display for Huella<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|b| write!(f, "{b:02x}"))
    }
}

/// Fecha del calendario gregoriano, `AAAA-MM-DD`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Fecha {
    anio: u16,
    mes: u8,
    dia: u8,
}

impl Fecha {
    /// Lee `AAAA-MM-DD` entre los años 2000 y 2999.
    pub fn desde_texto(texto: &str) -> Result<Self, DatoInvalido> {
        const ERROR: DatoInvalido = DatoInvalido("fecha");
        let forma = texto.len() == 10
            && texto.bytes().enumerate().all(|(i, b)| match i {
                4 | 7 => b == b'-',
                _ => b.is_ascii_digit(),
            });
        if !forma {
            return Err(ERROR);
        }
        let mut partes = texto.split('-').map(str::parse::<u16>);
        let (Some(Ok(anio)), Some(Ok(mes)), Some(Ok(dia))) =
            (partes.next(), partes.next(), partes.next())
        else {
            return Err(ERROR);
        };
        let bisiesto = anio % 4 == 0 && (anio % 100 != 0 || anio % 400 == 0);
        let dias = match mes {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if bisiesto => 29,
            2 => 28,
            _ => return Err(ERROR),
        };
        if !(2000..3000).contains(&anio) || !(1..=dias).contains(&dia) {
            return Err(ERROR);
        }
        let (Ok(mes), Ok(dia)) = (u8::try_from(mes), u8::try_from(dia)) else {
            return Err(ERROR);
        };
        Ok(Self { anio, mes, dia })
    }

    /// Días desde otra fecha. Negativo si es posterior.
    pub fn dias_desde(self, otra: Self) -> i64 {
        self.ordinal() - otra.ordinal()
    }

    /// Días desde el 1 de enero de 1970.
    pub(crate) fn dias_desde_1970(self) -> i64 {
        const ENERO_DE_1970: Fecha = Fecha {
            anio: 1970,
            mes: 1,
            dia: 1,
        };
        self.dias_desde(ENERO_DE_1970)
    }

    /// Días del calendario gregoriano desde una fecha fija. El año empieza en marzo para que el día bisiesto sea el último.
    fn ordinal(self) -> i64 {
        let (mes, dia) = (i64::from(self.mes), i64::from(self.dia));
        let anio = i64::from(self.anio) - i64::from(mes <= 2);
        let desde_marzo = (mes + 9) % 12;
        365 * anio + anio / 4 - anio / 100 + anio / 400 + (153 * desde_marzo + 2) / 5 + dia
    }
}

impl fmt::Display for Fecha {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.anio, self.mes, self.dia)
    }
}

#[cfg(test)]
mod tests {
    use super::{Fecha, HuellaSha1, Paquete};

    #[test]
    fn valida_paquetes() {
        for bueno in [
            "android",
            "pe.qapaq.qhawak",
            "a1.b_2",
            "com.carriez.flutter_hbb",
        ] {
            assert_eq!(Paquete::nuevo(bueno).unwrap().texto(), bueno);
            assert!(Paquete::de_catalogo(bueno).is_ok(), "{bueno}");
        }
        // Android los instala: hay que revisarlos, pero en un catálogo serían una errata.
        for raro in ["com", ".a.b", "a.b.", "a..b", "1a.b", "a._b"] {
            assert!(Paquete::nuevo(raro).is_ok(), "{raro}");
            assert!(Paquete::de_catalogo(raro).is_err(), "{raro}");
        }
        let largo = format!("a.{}", "b".repeat(254));
        for malo in ["", "..", "1.2", "a.ñ", "a.b-c", "a/b", "a.b\0", &largo] {
            assert!(Paquete::nuevo(malo).is_err(), "{malo}");
            assert!(Paquete::de_catalogo(malo).is_err(), "{malo}");
        }
    }

    #[test]
    fn valida_huellas() {
        let texto = "0123456789abcdef0123456789abcdef01234567";
        assert_eq!(HuellaSha1::desde_hex(texto).unwrap().to_string(), texto);
        for malo in [
            "",
            "0",
            &texto.to_uppercase(),
            &texto[1..],
            &format!("{texto}00"),
            &"ñ".repeat(20),
        ] {
            assert!(HuellaSha1::desde_hex(malo).is_err(), "{malo}");
        }
    }

    #[test]
    fn cuenta_los_dias_entre_fechas() {
        let dias = |a, b| {
            Fecha::desde_texto(a)
                .unwrap()
                .dias_desde(Fecha::desde_texto(b).unwrap())
        };
        for (despues, antes, esperado) in [
            ("2026-12-26", "2026-12-26", 0),
            ("2027-01-01", "2026-12-31", 1),
            ("2024-03-01", "2024-02-28", 2),
            ("2100-03-01", "2100-02-28", 1),
            ("2000-03-01", "2000-02-28", 2),
            ("2027-03-26", "2026-12-26", 90),
            ("2400-01-01", "2000-01-01", 146_097),
        ] {
            assert_eq!(dias(despues, antes), esperado, "{despues} {antes}");
            assert_eq!(dias(antes, despues), -esperado);
        }
    }

    #[test]
    fn valida_fechas() {
        for buena in ["2024-02-29", "2000-02-29", "2026-12-31"] {
            assert_eq!(Fecha::desde_texto(buena).unwrap().to_string(), buena);
        }
        for mala in [
            "2026-02-29",
            "2100-02-29",
            "2026-13-01",
            "2026-00-10",
            "2026-04-31",
            "2026-1-01",
            "1999-01-01",
            "2026-01-00",
            "+026-01-01",
            "2026-01-01 ",
            "",
        ] {
            assert!(Fecha::desde_texto(mala).is_err(), "{mala}");
        }
    }
}
