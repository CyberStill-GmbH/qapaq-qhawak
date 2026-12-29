//! Un ataque contado por etapas: qué se vio, qué no y qué no se puede saber. Explica hallazgos; no crea ninguno.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::catalogo::enumeracion;
use crate::{
    Capacidad, CapacidadReal, Clasificacion, Confianza, DatoInvalido, Fecha, Gravedad, Guia,
    Hipotesis, IdRegla, IdSenal, Motivo, Nivel, Orden, Paquete, PasoGuia, Rasgo, ReferenciaRegla,
};

enumeracion! {
    /// Parte de un ataque.
    Etapa {
        Entrada => "entrada", "Cómo llegó";
        Engano => "engano", "Cómo convencieron a la persona";
        InstalacionDeOtra => "instalacion_de_otra", "Instaló otra app";
        Accesos => "accesos", "Qué accesos consiguió";
        Control => "control", "Cuánto controla el teléfono";
        Ocultamiento => "ocultamiento", "Si se oculta";
        RoboDeCodigos => "robo_de_codigos", "Si puede leer códigos";
    }
}

/// Identificador de cadena: `CAD-` y dos o tres dígitos.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct IdCadena(IdRegla);

impl IdCadena {
    /// Valida el formato, por ejemplo `CAD-01`.
    pub fn nuevo(texto: &str) -> Result<Self, DatoInvalido> {
        IdRegla::nuevo(texto)
            .ok()
            .filter(|_| texto.starts_with("CAD-"))
            .map(Self)
            .ok_or(DatoInvalido("id de cadena"))
    }

    /// Texto del identificador.
    pub fn texto(&self) -> &str {
        self.0.texto()
    }
}

impl fmt::Display for IdCadena {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.texto())
    }
}

/// Lo que una cadena puede mirar. Todo sale de datos ya comprobados: aquí no se lee nada nuevo.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Pista {
    /// La app cumple esa regla, aunque otra más grave la sustituya.
    Regla(IdRegla),
    /// Un acceso o un rasgo de la app.
    Senal(IdSenal),
    /// Puede hacerlo ahora. Solo [`CapacidadReal::TocarPorLaPersona`], con alcance total, e
    /// [`CapacidadReal::InterceptarCodigos`].
    Puede(CapacidadReal),
    /// Vino de fuera de Google Play, hoy o en una revisión anterior.
    FueraDePlay,
    /// Quien la instaló vino de fuera de Google Play.
    InstaladorFueraDePlay,
    /// No muestra un icono, y no venía con el teléfono.
    SinIcono,
    /// Quien la instaló no muestra un icono, y no venía con el teléfono.
    InstaladorSinIcono,
    /// La trajo otra app que no es una tienda conocida ni venía con el teléfono.
    TraidaPorOtraApp,
    /// Consta cuándo se instaló.
    FechaDeInstalacion,
    /// Una revisión anterior, con las mismas reglas, no encontró nada en ella.
    SinAvisosAntes,
    /// Cambió de versión y tiene accesos que no tenía en la última revisión sin avisos.
    AccesoGanadoTrasActualizar,
}

const SUELTAS: [Pista; 8] = [
    Pista::FueraDePlay,
    Pista::InstaladorFueraDePlay,
    Pista::SinIcono,
    Pista::InstaladorSinIcono,
    Pista::TraidaPorOtraApp,
    Pista::FechaDeInstalacion,
    Pista::SinAvisosAntes,
    Pista::AccesoGanadoTrasActualizar,
];

impl Pista {
    /// Nombre estable.
    pub fn nombre(&self) -> String {
        match self {
            Self::Regla(id) => format!("regla.{id}"),
            Self::Senal(id) => id.nombre(),
            Self::Puede(c) => format!("puede.{}", c.nombre()),
            Self::FueraDePlay => "origen.fuera_de_play".to_owned(),
            Self::InstaladorFueraDePlay => "instalador.fuera_de_play".to_owned(),
            Self::SinIcono => "apariencia.sin_icono".to_owned(),
            Self::InstaladorSinIcono => "instalador.sin_icono".to_owned(),
            Self::TraidaPorOtraApp => "instalador.otra_app".to_owned(),
            Self::FechaDeInstalacion => "historia.fecha_de_instalacion".to_owned(),
            Self::SinAvisosAntes => "historia.sin_avisos_antes".to_owned(),
            Self::AccesoGanadoTrasActualizar => "historia.acceso_ganado_tras_actualizar".to_owned(),
        }
    }

    /// Busca por nombre exacto. Solo admite las señales y capacidades con texto propio.
    pub fn desde_nombre(nombre: &str) -> Option<Self> {
        if let Some(id) = nombre.strip_prefix("regla.") {
            return IdRegla::nuevo(id).ok().map(Self::Regla);
        }
        let pista = if let Some(c) = nombre.strip_prefix("puede.") {
            Self::Puede(CapacidadReal::desde_nombre(c)?)
        } else if let Some(suelta) = SUELTAS.into_iter().find(|p| p.nombre() == nombre) {
            suelta
        } else {
            Self::Senal(IdSenal::desde_nombre(nombre)?)
        };
        pista.textos().map(|_| pista)
    }

    /// Técnicas de MITRE ATT&CK Mobile que describen esta pista. Tabla cerrada: ver `specs/S04`. Significa «compatible
    /// con», no que haya ocurrido.
    pub const fn tecnicas(&self) -> &'static [&'static str] {
        match self {
            Self::FueraDePlay | Self::InstaladorFueraDePlay => &["T1476"],
            Self::Puede(CapacidadReal::TocarPorLaPersona) => &["T1516"],
            Self::SinIcono | Self::InstaladorSinIcono => &["T1628.001"],
            Self::AccesoGanadoTrasActualizar => &["T1661"],
            Self::Senal(IdSenal::Rasgo(Rasgo::EmulaTarjetaNfc)) => &["T1644"],
            Self::Senal(IdSenal::Capacidad(c, Nivel::Concedido | Nivel::Activo)) => match c {
                Capacidad::Accesibilidad => &["T1453"],
                Capacidad::Administrador => &["T1626.001", "T1629.001"],
                Capacidad::Notificaciones => &["T1517"],
                Capacidad::Sms => &["T1636.004"],
                Capacidad::Ubicacion => &["T1430"],
                Capacidad::Microfono => &["T1429"],
                Capacidad::Camara => &["T1512"],
                _ => &[],
            },
            _ => &[],
        }
    }

    /// Qué decir si se vio, si no y si no se sabe. `None` si una cadena no puede usarla.
    const fn textos(&self) -> Option<[&'static str; 3]> {
        Some(match self {
            Self::Regla(_) => [
                "Hay un aviso sobre esta app",
                "No hay un aviso de este tipo",
                "No se pudo comprobar si merece un aviso",
            ],
            Self::Puede(CapacidadReal::TocarPorLaPersona) => [
                "Puede tocar la pantalla por la persona",
                "No se vio que pueda tocar la pantalla",
                "No se pudo comprobar si puede tocar la pantalla",
            ],
            Self::Puede(CapacidadReal::InterceptarCodigos) => [
                "Puede ver mensajes, avisos o pantallas donde llegan códigos",
                "No se vio que pueda leer códigos",
                "No se pudo comprobar si puede leer códigos",
            ],
            Self::Senal(IdSenal::Rasgo(Rasgo::EmulaTarjetaNfc)) => [
                "Puede hacer de tarjeta por NFC",
                "No se vio que pueda hacer de tarjeta",
                "No se pudo comprobar si puede hacer de tarjeta",
            ],
            Self::Senal(IdSenal::Capacidad(c, Nivel::Concedido | Nivel::Activo)) => match c {
                Capacidad::Accesibilidad => [
                    "Usa un servicio de accesibilidad",
                    "No usa la accesibilidad",
                    "No se pudo comprobar si usa la accesibilidad",
                ],
                Capacidad::Administrador => [
                    "Es administradora del teléfono",
                    "No es administradora del teléfono",
                    "No se pudo comprobar si es administradora",
                ],
                Capacidad::Notificaciones => [
                    "Lee las notificaciones",
                    "No lee las notificaciones",
                    "No se pudo comprobar si lee las notificaciones",
                ],
                Capacidad::Sms => [
                    "Puede leer los SMS",
                    "No puede leer los SMS",
                    "No se pudo comprobar si puede leer los SMS",
                ],
                Capacidad::Ubicacion => [
                    "Tiene permiso de ubicación",
                    "No tiene permiso de ubicación",
                    "No se pudo comprobar si tiene permiso de ubicación",
                ],
                Capacidad::Microfono => [
                    "Tiene permiso de micrófono",
                    "No tiene permiso de micrófono",
                    "No se pudo comprobar si tiene permiso de micrófono",
                ],
                Capacidad::Camara => [
                    "Tiene permiso de cámara",
                    "No tiene permiso de cámara",
                    "No se pudo comprobar si tiene permiso de cámara",
                ],
                _ => return None,
            },
            Self::Senal(_) | Self::Puede(_) => return None,
            Self::FueraDePlay => [
                "No consta que venga de Google Play",
                "No consta que venga de fuera de Google Play",
                "No se sabe quién la instaló o actualizó",
            ],
            Self::InstaladorFueraDePlay => [
                "No consta que la app que la trajo venga de Google Play",
                "No consta que la app que la trajo venga de fuera de Google Play",
                "No se sabe de dónde salió la app que la trajo",
            ],
            Self::SinIcono => [
                "No muestra un icono",
                "Muestra un icono",
                "No se pudo comprobar si muestra un icono",
            ],
            Self::InstaladorSinIcono => [
                "La app que la trajo no muestra un icono",
                "La app que la trajo muestra un icono",
                "No se pudo comprobar si la app que la trajo muestra un icono",
            ],
            Self::TraidaPorOtraApp => [
                "La instaló o actualizó otra app",
                "No consta que la trajera otra app",
                "No se sabe quién la instaló o actualizó",
            ],
            Self::FechaDeInstalacion => [
                "Se sabe cuándo se instaló",
                "No se sabe cuándo se instaló",
                "No se sabe cuándo se instaló",
            ],
            Self::SinAvisosAntes => [
                "En una revisión anterior no tenía ningún aviso",
                "No hubo una revisión en la que no tuviera avisos",
                "No se sabe si antes tenía avisos",
            ],
            Self::AccesoGanadoTrasActualizar => [
                "Cambió de versión y tiene accesos que antes no tenía",
                "No se vio que ganara accesos al cambiar de versión",
                "No se sabe si ganó accesos al cambiar de versión",
            ],
        })
    }

    /// Frase si se vio.
    pub fn si(&self) -> &'static str {
        self.textos().map_or("", |[si, _, _]| si)
    }

    /// Frase si se comprobó que no.
    pub fn no(&self) -> &'static str {
        self.textos().map_or("", |[_, no, _]| no)
    }

    /// Frase si no se pudo comprobar.
    pub fn duda(&self) -> &'static str {
        self.textos().map_or("", |[_, _, duda]| duda)
    }
}

enumeracion! {
    /// Algo que ocurrió en un momento.
    Hecho {
        Instalacion => "instalacion", "se instaló";
        Actualizacion => "actualizacion", "cambió de versión";
        Accesos => "accesos", "tuvo sus accesos";
        AccesosGanados => "accesos_ganados", "ganó los accesos nuevos";
    }
}

/// Etapa de la definición de una cadena.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EtapaCadena {
    /// Cuál.
    pub etapa: Etapa,
    /// Sin ella no hay cadena.
    pub obligatoria: bool,
    /// Hace falta al menos una pista de cada grupo. Vacío solo en el engaño, que no se puede ver.
    pub exige: Vec<Vec<Pista>>,
    /// Pistas que, si se ven, añaden una técnica. No deciden la etapa.
    pub citas: Vec<(Pista, String)>,
}

/// Definición de una cadena. No tiene gravedad, clasificación ni guía: las ponen las reglas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cadena {
    /// Identificador.
    pub id: IdCadena,
    /// Versión.
    pub version: u32,
    /// Aún no se ha medido con apps reales.
    pub experimental: bool,
    /// Etapas, en el orden de [`Etapa`].
    pub etapas: Vec<EtapaCadena>,
    /// Qué hecho va antes que cuál. Si se sabe que fue al revés, no hay cadena.
    pub orden: Vec<(Hecho, Hecho)>,
}

/// Lo que se supo de una etapa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EstadoEtapa {
    /// Se vio. Con las pistas presentes y sus técnicas.
    Observada {
        /// Pistas presentes.
        pistas: BTreeSet<Pista>,
        /// Técnicas compatibles.
        tecnicas: BTreeSet<String>,
    },
    /// Se comprobó que falta esto.
    NoVista(Pista),
    /// No se pudo comprobar esto.
    NoComprobable(BTreeSet<(Pista, Motivo)>),
    /// Android no deja verla nunca.
    NoObservable,
}

impl EstadoEtapa {
    /// Nombre estable.
    pub const fn nombre(&self) -> &'static str {
        match self {
            Self::Observada { .. } => "observada",
            Self::NoVista(_) => "no_vista",
            Self::NoComprobable(_) => "no_comprobable",
            Self::NoObservable => "no_observable",
        }
    }

    /// Frases para la persona, sin repetir.
    pub fn frases(&self) -> Vec<&'static str> {
        let mut frases: Vec<_> = match self {
            Self::Observada { pistas, .. } => {
                // «Hay un aviso» solo se dice si no hay nada más concreto.
                let concretas: Vec<_> = (pistas.iter())
                    .filter(|p| !matches!(p, Pista::Regla(_)))
                    .map(Pista::si)
                    .collect();
                if concretas.is_empty() {
                    pistas.iter().map(Pista::si).collect()
                } else {
                    concretas
                }
            }
            Self::NoVista(pista) => vec![pista.no()],
            Self::NoComprobable(pistas) => pistas.iter().map(|(p, _)| p.duda()).collect(),
            Self::NoObservable => vec!["Android no permite saberlo"],
        };
        let mut vistas = BTreeSet::new();
        frases.retain(|f| vistas.insert(*f));
        frases
    }
}

enumeracion! {
    /// Si se vio la cadena entera.
    EstadoCadena {
        Completa => "completa", "Se vio cada parte que se puede ver";
        Incompleta => "incompleta", "Falta alguna parte";
    }
}

/// Quién trajo la app señalada.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Portadora {
    /// Su nombre.
    pub paquete: Paquete,
    /// Primer día en que se vio.
    pub visto: Fecha,
    /// Sigue instalada. `None` si no se pudo confirmar.
    pub presente: Option<bool>,
    /// Consta que la instaló, y no solo que la actualizó.
    pub la_instalo: bool,
}

impl Portadora {
    /// Lo que se sabe de ella. No dice quién la quitó ni que sea mala.
    pub fn frase(&self) -> String {
        let hizo = if self.la_instalo {
            "La instaló"
        } else {
            "La instaló o actualizó"
        };
        let visto = self.visto;
        match self.presente {
            Some(true) => format!("{hizo} otra app. Se vio el {visto}"),
            Some(false) => format!("{hizo} una app que ya no está. Se vio el {visto}"),
            None => format!("{hizo} otra app, y no se sabe si sigue instalada. Se vio el {visto}"),
        }
    }
}

/// Cadena que se cumple en una app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CadenaReconocida {
    /// Identificador.
    pub id: IdCadena,
    /// Versión.
    pub version: u32,
    /// Sin medir con apps reales.
    pub experimental: bool,
    /// App señalada.
    pub paquete: Paquete,
    /// Quién la trajo, si la cadena trata de eso.
    pub portadora: Option<Portadora>,
    /// Completa o no.
    pub estado: EstadoCadena,
    /// Etapas, en orden.
    pub etapas: BTreeMap<Etapa, EstadoEtapa>,
    /// Qué fue antes.
    pub orden: Vec<(Hecho, Hecho, Orden)>,
    /// Después de cambiar de versión hubo una revisión sin avisos.
    pub limpia_entre_medias: bool,
    /// Datos del teléfono que tienen que ver con ella. No completan etapas ni cambian su gravedad.
    pub contexto: Vec<ContextoDeCadena>,
}

enumeracion! {
    /// Dato del teléfono que guarda relación con una cadena. Dice cómo está hoy, no qué pasó.
    ContextoDeCadena {
        DepuracionActivada => "depuracion_activada", "La depuración está activada, y esta app consta instalada por esa vía";
        SinBloqueo => "sin_bloqueo", "Hoy el teléfono no tiene bloqueo de pantalla";
    }
}

/// Hallazgo que forma parte de un grupo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Miembro {
    /// App.
    pub paquete: Paquete,
    /// Regla.
    pub regla: ReferenciaRegla,
    /// Clasificación. Pertenecer al grupo no la cambia.
    pub clasificacion: Clasificacion,
    /// Gravedad.
    pub gravedad: Gravedad,
    /// Guía.
    pub guia: Guia,
    /// Reglas que se cumplen y esta oculta.
    pub sustituye: Vec<IdRegla>,
}

/// App del grupo sin ningún hallazgo propio.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Acompanante {
    /// App.
    pub paquete: Paquete,
    /// `true` si se revisó y no quedó ninguna regla sin comprobar.
    pub revisada: bool,
}

impl Acompanante {
    /// Lo que se puede decir de ella, y nada más.
    pub const fn frase(&self) -> &'static str {
        if self.revisada {
            "No se encontró nada en ella por sí misma. Que instalara o actualizara otra app no significa que sea mala"
        } else {
            "No se pudo comprobar del todo. Que instalara o actualizara otra app no significa que sea mala"
        }
    }
}

/// Varios hallazgos que cuentan lo mismo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grupo {
    /// Título, sin acusar a quien instaló.
    pub titulo: String,
    /// Todos, de mayor a menor gravedad.
    pub miembros: Vec<Miembro>,
    /// Apps relacionadas sin hallazgos.
    pub acompanantes: Vec<Acompanante>,
    /// Cadenas que los unen.
    pub cadenas: Vec<CadenaReconocida>,
    /// La mayor de sus miembros.
    pub gravedad: Gravedad,
    /// Explicación de la que trata el título, si la hay.
    pub hipotesis: Option<Hipotesis>,
    /// Confianza en esa explicación.
    pub confianza: Confianza,
    /// Guía que respeta a todos.
    pub guia: Guia,
    /// Pasos de protección de todos, sin repetir y en orden.
    pub pasos: Vec<PasoGuia>,
}

impl Grupo {
    /// Qué miembros enseñar primero: los `tope` más graves y, siempre, uno de cada clasificación, de cada guía y
    /// de quien instaló a las demás. Solo es presentación: el resto sigue en la lista y hay que decir cuántos son.
    pub fn visibles(&self, tope: usize) -> Vec<bool> {
        let mut clases = BTreeSet::new();
        let mut guias = BTreeSet::new();
        let mut portadoras: BTreeSet<_> = (self.cadenas.iter())
            .filter_map(|c| c.portadora.as_ref().map(|p| &p.paquete))
            .collect();
        (self.miembros.iter().enumerate())
            .map(|(i, m)| {
                let nueva = clases.insert(m.clasificacion);
                let trajo = portadoras.remove(&m.paquete);
                guias.insert(m.guia) || nueva || trajo || i < tope
            })
            .collect()
    }

    /// Título del grupo. Habla de la app señalada; nunca de la que instaló.
    pub fn titular(miembros: &[Miembro], portadora: Option<&Portadora>) -> String {
        let neutra = |c| matches!(c, Clasificacion::Revisar | Clasificacion::DobleUso);
        if miembros.iter().all(|m| neutra(m.clasificacion)) {
            return match portadora {
                Some(p) if p.la_instalo => "Una app instaló otra que conviene revisar",
                Some(_) => "Una app instaló o actualizó otra que conviene revisar",
                None => "Una app que conviene revisar",
            }
            .to_owned();
        }
        let mayor = miembros.iter().map(|m| m.gravedad).max();
        let mut clases: BTreeSet<_> = (miembros.iter())
            .filter(|m| Some(m.gravedad) == mayor)
            .map(|m| m.clasificacion)
            .collect();
        if clases.len() > 1 {
            clases.remove(&Clasificacion::Revisar);
        }
        let nombres: Vec<_> = clases.into_iter().map(Clasificacion::en_titulo).collect();
        let texto = match nombres.split_last() {
            Some((ultima, otras)) if !otras.is_empty() => {
                format!("{} y {ultima}", otras.join(", "))
            }
            _ => nombres.concat(),
        };
        format!("Posible {texto}")
    }
}

/// Lo que impidió saber si varios hallazgos cuentan lo mismo.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Nota {
    /// App con hallazgos.
    pub paquete: Paquete,
    /// Qué no se pudo comprobar.
    pub faltan: BTreeSet<Pista>,
}

/// Hallazgos agrupados de una revisión.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Historias {
    /// Grupos, de mayor a menor gravedad.
    pub grupos: Vec<Grupo>,
    /// Lo que no se pudo comprobar.
    pub notas: Vec<Nota>,
    /// Alguna hora no tiene sentido: el reloj del teléfono cambió.
    pub reloj_no_fiable: bool,
}
