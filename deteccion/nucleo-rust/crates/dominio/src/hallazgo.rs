//! Resultado de evaluar reglas.

use std::fmt;

use crate::catalogo::enumeracion;
use crate::{DatoInvalido, IdSenal, Motivo};

enumeracion! {
    /// Daño posible si la señal corresponde a la amenaza. Ordenada de menor a mayor.
    Gravedad {
        Informativa => "informativa", "Informativa";
        Baja => "baja", "Baja";
        Media => "media", "Media";
        Alta => "alta", "Alta";
        Critica => "critica", "Crítica";
    }
}

enumeracion! {
    /// Cuánto respaldan las señales la clasificación. Ordenada de menor a mayor.
    Confianza {
        Baja => "baja", "Baja";
        Media => "media", "Media";
        Alta => "alta", "Alta";
    }
}

enumeracion! {
    /// Qué puede ser lo encontrado. Ninguna clasificación confirma malware.
    Clasificacion {
        SoftwareEspia => "software_espia", "Posible software espía";
        VigilanciaOControlRemoto => "vigilancia_o_control_remoto", "Posible app de vigilancia o control remoto";
        AppDeSupervision => "app_de_supervision", "App de supervisión";
        DobleUso => "doble_uso", "App de doble uso";
        TroyanoBancario => "troyano_bancario", "Posible troyano bancario";
        Suplantacion => "suplantacion", "Posible suplantación";
        Revisar => "revisar", "App por revisar";
        ConfiguracionDeRiesgo => "configuracion_de_riesgo", "Configuración de riesgo";
    }
}

enumeracion! {
    /// Primer paso recomendado.
    Guia {
        RevisarEnAjustes => "revisar_en_ajustes", "Comprobar en Ajustes si se reconoce y se autorizó";
        PedirAyudaAntesDeDesinstalar => "pedir_ayuda_antes_de_desinstalar", "Pedir ayuda a Seguridad desde otro teléfono antes de desinstalar: hacerlo puede alertar a quien la instaló";
        ConfirmarSiLaReconoces => "confirmar_si_la_reconoces", "Confirmar si la reconoces. Si no la instalaste, pedir ayuda a Seguridad desde otro teléfono antes de desinstalar";
        CortarConexionYLlamarAlBanco => "cortar_conexion_y_llamar_al_banco", "Cortar la conexión y llamar al banco desde otro teléfono";
        Prudente => "prudente", "No usar el banco en este teléfono, revisar las cuentas y pedir ayuda a Seguridad desde otro teléfono, y no desinstalar todavía";
    }
}

impl Clasificacion {
    /// Guías compatibles. Impide que una regla aconseje otra cosa ante un posible espionaje o troyano.
    pub const fn admite(self, guia: Guia) -> bool {
        match self {
            Self::SoftwareEspia | Self::AppDeSupervision => {
                matches!(guia, Guia::PedirAyudaAntesDeDesinstalar)
            }
            Self::DobleUso => matches!(guia, Guia::ConfirmarSiLaReconoces),
            Self::VigilanciaOControlRemoto => matches!(guia, Guia::Prudente),
            Self::TroyanoBancario => matches!(guia, Guia::CortarConexionYLlamarAlBanco),
            Self::Revisar => !matches!(
                guia,
                Guia::PedirAyudaAntesDeDesinstalar | Guia::CortarConexionYLlamarAlBanco
            ),
            // Quien instaló una copia de su banco cree que la reconoce: preguntárselo la dejaría puesta.
            Self::Suplantacion => matches!(guia, Guia::Prudente),
            Self::ConfiguracionDeRiesgo => matches!(guia, Guia::RevisarEnAjustes | Guia::Prudente),
        }
    }
}

enumeracion! {
    /// Paso que protege a la persona, en el orden en que se presenta.
    PasoGuia {
        AvisoDeVigilancia => "aviso_de_vigilancia", "Si alguien te vigila, podría notar los pasos siguientes. Hazlos cuando te sientas a salvo.";
        PedirAyuda => "pedir_ayuda", "Pide ayuda a Seguridad desde otro teléfono.";
        CortarConexion => "cortar_conexion", "Corta la conexión: activa el modo avión y apaga el wifi.";
        LlamarAlBanco => "llamar_al_banco", "Llama a tu banco desde otro teléfono.";
        NoUsarElBanco => "no_usar_el_banco", "No uses apps bancarias ni escribas claves en este teléfono.";
        RevisarCuentas => "revisar_cuentas", "Desde otro teléfono, revisa tus cuentas y llama al banco si ves algo raro.";
        NoDesinstalar => "no_desinstalar", "No desinstales la app todavía.";
    }
}

impl Clasificacion {
    /// Puede haber alguien cerca que la instaló y note lo que haga la persona.
    pub const fn puede_haber_alguien(self) -> bool {
        matches!(
            self,
            Self::SoftwareEspia
                | Self::VigilanciaOControlRemoto
                | Self::AppDeSupervision
                | Self::DobleUso
        )
    }

    /// Detrás de «Posible».
    pub(crate) const fn en_titulo(self) -> &'static str {
        match self {
            Self::SoftwareEspia => "software espía",
            Self::VigilanciaOControlRemoto => "app de vigilancia o control remoto",
            Self::AppDeSupervision => "app de supervisión",
            Self::DobleUso => "app de doble uso",
            Self::TroyanoBancario => "troyano bancario",
            Self::Suplantacion => "suplantación",
            Self::Revisar => "app por revisar",
            Self::ConfiguracionDeRiesgo => "configuración de riesgo",
        }
    }
}

impl Guia {
    /// Pasos que protegen sea cual sea la respuesta de la persona. Reconocer o conservar la app no es uno: depende de cada
    /// app, y va junto a ella.
    pub const fn proteccion(self) -> &'static [PasoGuia] {
        use PasoGuia::{
            CortarConexion, LlamarAlBanco, NoDesinstalar, NoUsarElBanco, PedirAyuda, RevisarCuentas,
        };
        match self {
            Self::RevisarEnAjustes | Self::ConfirmarSiLaReconoces => &[],
            Self::PedirAyudaAntesDeDesinstalar => &[PedirAyuda, NoDesinstalar],
            Self::CortarConexionYLlamarAlBanco => &[CortarConexion, LlamarAlBanco, NoUsarElBanco],
            Self::Prudente => &[PedirAyuda, NoUsarElBanco, RevisarCuentas, NoDesinstalar],
        }
    }

    /// Guía que respeta a las dos. Ante un posible espionaje y un posible troyano a la vez, la prudente.
    #[must_use]
    pub fn combinar(self, otra: Self) -> Self {
        match (self, otra) {
            (a, b) if a == b => a,
            (Self::RevisarEnAjustes, guia) | (guia, Self::RevisarEnAjustes) => guia,
            (Self::ConfirmarSiLaReconoces, guia) | (guia, Self::ConfirmarSiLaReconoces) => guia,
            _ => Self::Prudente,
        }
    }

    /// Pasos para la persona, en el orden en que debe darlos.
    pub const fn pasos(self) -> &'static [&'static str] {
        match self {
            Self::RevisarEnAjustes => &["Comprueba en Ajustes si lo reconoces y si lo necesitas."],
            Self::PedirAyudaAntesDeDesinstalar => &[
                "No desinstales la app todavía: hacerlo puede avisar a quien la instaló.",
                "Pide ayuda a Seguridad desde otro teléfono.",
            ],
            Self::ConfirmarSiLaReconoces => &[
                "¿La reconoces? Si la instalaste tú y la necesitas, puedes conservarla.",
                "Si no la instalaste tú, no la desinstales todavía: hacerlo puede avisar a quien la instaló.",
                "En ese caso, pide ayuda a Seguridad desde otro teléfono.",
            ],
            Self::CortarConexionYLlamarAlBanco => &[
                "Corta la conexión: activa el modo avión y apaga el wifi.",
                "Llama a tu banco desde otro teléfono.",
                "No escribas claves en este teléfono.",
            ],
            Self::Prudente => &[
                "No uses apps bancarias ni escribas claves en este teléfono.",
                "Desde otro teléfono, revisa tus cuentas y llama al banco si ves algo raro.",
                "Pide ayuda a Seguridad desde otro teléfono.",
                "No desinstales la app todavía.",
            ],
        }
    }
}

/// Identificador de regla: tres mayúsculas, guion y dos o tres dígitos.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct IdRegla(String);

impl IdRegla {
    /// Valida el formato, por ejemplo `ESP-01`.
    pub fn nuevo(texto: &str) -> Result<Self, DatoInvalido> {
        let valido = texto.split_once('-').is_some_and(|(letras, numero)| {
            letras.len() == 3
                && letras.bytes().all(|b| b.is_ascii_uppercase())
                && (2..=3).contains(&numero.len())
                && numero.bytes().all(|b| b.is_ascii_digit())
        });
        if valido {
            Ok(Self(texto.to_owned()))
        } else {
            Err(DatoInvalido("id de regla"))
        }
    }

    /// Texto del identificador.
    pub fn texto(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for IdRegla {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Regla y versión que produjeron un resultado.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ReferenciaRegla {
    /// Identificador.
    pub id: IdRegla,
    /// Versión de la regla.
    pub version: u32,
}

/// Señal que no pudo comprobarse y por qué.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SenalSinComprobar {
    /// Señal.
    pub senal: IdSenal,
    /// Motivo.
    pub motivo: Motivo,
}

/// Regla cuya condición se cumple con señales presentes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hallazgo {
    /// Regla de origen.
    pub regla: ReferenciaRegla,
    /// Clasificación.
    pub clasificacion: Clasificacion,
    /// Gravedad.
    pub gravedad: Gravedad,
    /// Confianza.
    pub confianza: Confianza,
    /// Primer paso.
    pub guia: Guia,
    /// Técnicas de MITRE ATT&CK Mobile.
    pub tecnicas: Vec<String>,
    /// Título.
    pub titulo: String,
    /// Explicación en español.
    pub explicacion: String,
    /// Causas legítimas conocidas.
    pub falsos_positivos: Vec<String>,
    /// Señales presentes que causaron el hallazgo.
    pub causas: Vec<IdSenal>,
    /// Señales de la regla, incluidas sus exclusiones, que no se pudieron comprobar.
    pub sin_comprobar: Vec<SenalSinComprobar>,
    /// Reglas cumplidas que este hallazgo oculta, directa o indirectamente.
    pub sustituye: Vec<IdRegla>,
    /// La regla aún no se ha medido con apps reales.
    pub experimental: bool,
    /// Se rebajó porque la app viene de una tienda verificada.
    pub rebajado: bool,
}

/// Regla que podría cumplirse, pero depende de señales no comprobables. No es un resultado limpio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReglaSinComprobar {
    /// Regla.
    pub regla: ReferenciaRegla,
    /// Clasificación que tendría. No abre P11: solo la abre un hallazgo.
    pub clasificacion: Clasificacion,
    /// Guía que tendría.
    pub guia: Guia,
    /// Gravedad que tendría. No se rebaja por falta de datos.
    pub gravedad: Gravedad,
    /// Señales presentes a favor.
    pub presentes: Vec<IdSenal>,
    /// Señales que faltan.
    pub faltan: Vec<SenalSinComprobar>,
    /// La regla aún no se ha medido con apps reales.
    pub experimental: bool,
    /// Se rebajó porque la app viene de una tienda verificada.
    pub rebajado: bool,
}

/// Regla que se cumple o podría cumplirse, descartada por una exclusión comprobada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReglaExcluida {
    /// Regla.
    pub regla: ReferenciaRegla,
    /// Exclusiones presentes.
    pub por: Vec<IdSenal>,
}

/// Detección que existe, pero que esta versión todavía no aplica. Se declara para que su silencio no parezca un
/// resultado limpio.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct DeteccionSinActivar {
    /// Regla.
    pub regla: ReferenciaRegla,
    /// Qué buscaría.
    pub titulo: String,
}

/// Resumen. No existe un valor «seguro»: el motor no puede garantizarlo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Veredicto {
    /// Hay al menos un hallazgo.
    ConHallazgos,
    /// Sin hallazgos, pero hubo reglas que no pudieron comprobarse.
    Incompleto,
    /// Alguna regla se cumple o podría cumplirse, pero una exclusión comprobada la descarta.
    ConExclusiones,
    /// No hay reglas para este ámbito: no se comprobó nada.
    SinReglas,
    /// Ninguna regla coincide con lo comprobado. No equivale a una app segura.
    SinCoincidencias,
}

impl Veredicto {
    /// Nombre estable.
    pub const fn nombre(self) -> &'static str {
        match self {
            Self::ConHallazgos => "con_hallazgos",
            Self::Incompleto => "incompleto",
            Self::ConExclusiones => "con_exclusiones",
            Self::SinReglas => "sin_reglas",
            Self::SinCoincidencias => "sin_coincidencias",
        }
    }
}

/// Resultado de evaluar un conjunto de reglas sobre un sujeto.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ResultadoReglas {
    /// Versión del conjunto de reglas.
    pub version_reglas: u64,
    /// Reglas del ámbito que se evaluaron.
    pub reglas_evaluadas: usize,
    /// De mayor a menor gravedad y confianza, y después por identificador.
    pub hallazgos: Vec<Hallazgo>,
    /// Ordenadas por identificador.
    pub sin_comprobar: Vec<ReglaSinComprobar>,
    /// Ordenadas por identificador.
    pub excluidas: Vec<ReglaExcluida>,
}

impl ResultadoReglas {
    /// Alguna regla quedó sin comprobar, haya o no hallazgos.
    pub fn incompleto(&self) -> bool {
        !self.sin_comprobar.is_empty()
    }

    /// Resumen del resultado.
    pub fn veredicto(&self) -> Veredicto {
        if !self.hallazgos.is_empty() {
            Veredicto::ConHallazgos
        } else if !self.sin_comprobar.is_empty() {
            Veredicto::Incompleto
        } else if !self.excluidas.is_empty() {
            Veredicto::ConExclusiones
        } else if self.reglas_evaluadas == 0 {
            Veredicto::SinReglas
        } else {
            Veredicto::SinCoincidencias
        }
    }

    /// Mayor gravedad entre los hallazgos.
    pub fn gravedad(&self) -> Option<Gravedad> {
        self.hallazgos.iter().map(|h| h.gravedad).max()
    }

    /// Mayor gravedad entre lo que no pudo comprobarse.
    pub fn gravedad_sin_comprobar(&self) -> Option<Gravedad> {
        self.sin_comprobar.iter().map(|r| r.gravedad).max()
    }

    /// Guía única para el sujeto. Incluye las reglas sin comprobar: un dato que falta no puede llevar a un
    /// consejo menos prudente.
    pub fn guia(&self) -> Option<Guia> {
        let hallazgos = self.hallazgos.iter().map(|h| h.guia);
        let pendientes = self.sin_comprobar.iter().map(|r| r.guia);
        hallazgos.chain(pendientes).reduce(Guia::combinar)
    }
}

#[cfg(test)]
mod tests {
    use super::{Clasificacion, Guia, IdRegla};

    #[test]
    fn combinar_guias_nunca_rebaja_la_prudencia() {
        use Guia::{CortarConexionYLlamarAlBanco, PedirAyudaAntesDeDesinstalar, Prudente};
        assert_eq!(
            PedirAyudaAntesDeDesinstalar.combinar(CortarConexionYLlamarAlBanco),
            Prudente
        );
        for &a in Guia::TODOS {
            assert_eq!(a.combinar(Prudente), Prudente);
            assert_eq!(a.combinar(Guia::RevisarEnAjustes), a);
            for &b in Guia::TODOS {
                assert_eq!(a.combinar(b), b.combinar(a));
                assert_eq!(a.combinar(b).combinar(a), a.combinar(b));
            }
        }
    }

    #[test]
    fn la_guia_prudente_sigue_el_orden_aprobado() {
        let claves = ["claves", "otro teléfono", "Seguridad", "desinstales"];
        let pasos = Guia::Prudente.pasos();
        assert_eq!(pasos.len(), claves.len());
        for (paso, clave) in pasos.iter().zip(claves) {
            assert!(paso.contains(clave), "{paso}");
        }
    }

    #[test]
    fn toda_ayuda_se_pide_desde_otro_telefono() {
        for guia in Guia::TODOS {
            for paso in guia.pasos().iter().filter(|p| p.contains("ide ayuda")) {
                assert!(paso.contains("a Seguridad desde otro teléfono"), "{paso}");
            }
        }
    }

    #[test]
    fn valida_identificadores_de_regla() {
        for bueno in ["ESP-01", "TRO-123"] {
            assert!(IdRegla::nuevo(bueno).is_ok());
        }
        for malo in [
            "", "ESP", "esp-01", "ESPI-01", "ESP-1", "ESP-1234", "ESP-0a", "ESP-01-2",
        ] {
            assert!(IdRegla::nuevo(malo).is_err(), "{malo}");
        }
    }

    #[test]
    fn el_espionaje_y_la_supervision_solo_admiten_pedir_ayuda() {
        for clase in [
            Clasificacion::SoftwareEspia,
            Clasificacion::AppDeSupervision,
        ] {
            for &guia in Guia::TODOS {
                assert_eq!(
                    clase.admite(guia),
                    guia == Guia::PedirAyudaAntesDeDesinstalar
                );
            }
        }
    }
}
