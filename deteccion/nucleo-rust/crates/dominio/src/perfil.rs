//! Qué puede hacer una app, en ocho frases. Describe: no acusa ni cambia ninguna regla.

use std::collections::{BTreeMap, BTreeSet};

use crate::catalogo::enumeracion;
use crate::{
    AnalisisApk, Aparicion, Capacidad, CapacidadServicio, ConfiguracionServicio,
    DetalleAccesibilidad, DetalleNfc, EventoServicio, IdSenal, Lectura, Motivo, Nivel,
    ObservacionApp, Raiz, Rasgo, Referencia, ServicioAccesibilidad, Valor,
};

enumeracion! {
    /// Lo que una app puede hacer, dicho para una persona.
    CapacidadReal {
        LeerPantalla => "leer_pantalla", "Puede ver lo que muestran otras apps en la pantalla. Lo necesitan los lectores de pantalla y la asistencia remota.";
        TocarPorLaPersona => "tocar_por_la_persona", "Puede tocar la pantalla por ti. Lo necesitan las ayudas de accesibilidad y la asistencia remota.";
        InterceptarCodigos => "interceptar_codigos", "Puede ver mensajes o avisos donde llegan códigos del banco. Lo necesitan las apps de mensajes, los relojes y los lectores de pantalla.";
        CubrirOtrasApps => "cubrir_otras_apps", "Puede mostrarse encima de otras apps. Lo necesitan los globos de chat y los filtros de pantalla.";
        InstalarApps => "instalar_apps", "Puede pedir que se instalen otras apps. Lo necesitan las tiendas, los navegadores y los gestores de archivos.";
        ImpedirSuRetirada => "impedir_su_retirada", "Puede dificultar que la quites. También ocurre con las apps de empresa y las ayudas de accesibilidad.";
        Ocultarse => "ocultarse", "Puede pasar desapercibida, porque no muestra un icono. También ocurre con los complementos de otras apps y los teclados.";
        UsarNfc => "usar_nfc", "Puede usar NFC para hacer de tarjeta o para leer una. Lo necesitan las apps de pagos, de transporte y de acceso.";
    }
}

enumeracion! {
    /// Cuánto abarca una capacidad.
    Alcance {
        Parcial => "parcial", "Solo una parte";
        SinComprobar => "sin_comprobar", "Al menos una parte; no se sabe si más";
        Total => "total", "Completa";
    }
}

impl CapacidadReal {
    /// La frase que corresponde a lo comprobado: no afirma más de lo que abarca. Solo vale si [`EstadoReal::la_tiene`].
    pub fn frase(self, estado: &EstadoReal) -> &'static str {
        let alcance = [&estado.declarada, &estado.concedida, &estado.activa]
            .into_iter()
            .filter_map(|n| match n {
                NivelReal::Si { alcance, .. } => Some(*alcance),
                _ => None,
            })
            .max();
        match (self, alcance) {
            (Self::LeerPantalla, Some(Alcance::Parcial)) => {
                "Puede ver parte de lo que escribes o de lo que muestran otras apps. También lo hacen los teclados y las ayudas de accesibilidad."
            }
            (Self::LeerPantalla, Some(Alcance::SinComprobar)) => {
                "Puede ver al menos parte de lo que muestran otras apps. No se sabe si lo ve todo. También lo necesitan los lectores de pantalla."
            }
            (Self::TocarPorLaPersona, Some(Alcance::Parcial)) => {
                "Puede pulsar Atrás o Inicio por ti. Lo necesitan los botones flotantes y las ayudas de accesibilidad."
            }
            (Self::TocarPorLaPersona, Some(Alcance::SinComprobar)) => {
                "Puede pulsar Atrás o Inicio por ti. No se sabe si también puede tocar la pantalla. Lo necesitan las ayudas de accesibilidad."
            }
            (Self::InterceptarCodigos, Some(Alcance::Parcial | Alcance::SinComprobar)) => {
                "Puede ver parte de lo que muestran otras apps, y ahí podría aparecer un código del banco. Lo necesitan las ayudas de accesibilidad."
            }
            _ => self.descripcion(),
        }
    }
}

/// Un nivel de una capacidad.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NivelReal {
    /// Se comprobó que sí.
    Si {
        /// Cuánto abarca.
        alcance: Alcance,
        /// Accesos que la sostienen. Nunca está vacío.
        raices: BTreeSet<Raiz>,
    },
    /// Se comprobó que no.
    No,
    /// No se pudo comprobar.
    NoComprobable(Motivo),
    /// Android no distingue este nivel. No es un «no».
    NoAplica,
}

/// Lo que se sabe de una capacidad.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstadoReal {
    /// Está en su manifiesto.
    pub declarada: NivelReal,
    /// Está autorizada.
    pub concedida: NivelReal,
    /// Está en funcionamiento.
    pub activa: NivelReal,
    /// Funciones de su código que la usan. Solo si ya la tiene: el código no crea capacidades.
    pub codigo: BTreeMap<Referencia, Aparicion>,
}

/// Lo que una app hace con NFC.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerfilNfc {
    /// Hacer de tarjeta.
    pub emular: EstadoReal,
    /// Leer una tarjeta. Es corriente en apps legítimas.
    pub leer: EstadoReal,
    /// Lo observado.
    pub detalle: DetalleNfc,
}

/// Qué puede hacer una app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Perfil {
    /// Siempre las ocho.
    pub capacidades: BTreeMap<CapacidadReal, EstadoReal>,
    /// Tiene a la vez accesibilidad y administración del dispositivo.
    pub control_amplio: Valor,
    /// Servicios de accesibilidad, en orden estable.
    pub accesibilidad: Lectura<DetalleAccesibilidad>,
    /// NFC.
    pub nfc: PerfilNfc,
}

impl NivelReal {
    /// Se comprobó que sí.
    pub const fn es_si(&self) -> bool {
        matches!(self, Self::Si { .. })
    }

    /// Se comprobó que sí y abarca todo.
    pub const fn es_total(&self) -> bool {
        matches!(
            self,
            Self::Si {
                alcance: Alcance::Total,
                ..
            }
        )
    }

    fn si(alcance: Alcance, raiz: Raiz) -> Self {
        Self::Si {
            alcance,
            raices: BTreeSet::from([raiz]),
        }
    }

    /// Lo que dice una señal.
    fn de(valor: Valor, raiz: Raiz) -> Self {
        match valor {
            Lectura::Presente(()) => Self::si(Alcance::Total, raiz),
            Lectura::Ausente => Self::No,
            Lectura::NoComprobable(motivo) => Self::NoComprobable(motivo),
        }
    }

    /// Basta con que una fuente diga que sí. Si no, una duda pesa más que un «no».
    fn unir(self, otra: Self) -> Self {
        match (self, otra) {
            (
                Self::Si { alcance, raices },
                Self::Si {
                    alcance: otro,
                    raices: otras,
                },
            ) => Self::Si {
                alcance: alcance.max(otro),
                raices: &raices | &otras,
            },
            (Self::Si { alcance, raices }, Self::NoComprobable(_))
            | (Self::NoComprobable(_), Self::Si { alcance, raices }) => Self::Si {
                alcance: alcance.max(Alcance::SinComprobar),
                raices,
            },
            (si @ Self::Si { .. }, _) | (_, si @ Self::Si { .. }) => si,
            // El motivo no puede depender del orden.
            (Self::NoComprobable(a), Self::NoComprobable(b)) => Self::NoComprobable(a.min(b)),
            (duda @ Self::NoComprobable(_), _) | (_, duda @ Self::NoComprobable(_)) => duda,
            (Self::NoAplica, otra) | (otra, Self::NoAplica) => otra,
            (Self::No, Self::No) => Self::No,
        }
    }
}

impl EstadoReal {
    fn nuevo(declarada: NivelReal, concedida: NivelReal, activa: NivelReal) -> Self {
        Self {
            declarada,
            concedida,
            activa,
            codigo: BTreeMap::new(),
        }
    }

    /// Se comprobó en algún nivel.
    pub const fn la_tiene(&self) -> bool {
        self.declarada.es_si() || self.concedida.es_si() || self.activa.es_si()
    }
}

impl Referencia {
    /// Capacidad que usaría esa función.
    pub const fn capacidad_real(self) -> Option<CapacidadReal> {
        match self {
            Self::CapturaDePantalla => Some(CapacidadReal::LeerPantalla),
            Self::Gestos => Some(CapacidadReal::TocarPorLaPersona),
            Self::Sms => Some(CapacidadReal::InterceptarCodigos),
            Self::Instalacion => Some(CapacidadReal::InstalarApps),
            Self::OcultarIcono => Some(CapacidadReal::Ocultarse),
            Self::CargaDinamica | Self::Reflexion => None,
        }
    }
}

/// Lo que se sabe de un servicio en un nivel: qué puede hacer y qué avisos recibe.
struct Visto<'a> {
    capacidades: Result<&'a BTreeSet<CapacidadServicio>, Motivo>,
    eventos: Result<&'a BTreeSet<EventoServicio>, Motivo>,
}

impl Visto<'_> {
    const fn nada(motivo: Motivo) -> Self {
        Self {
            capacidades: Err(motivo),
            eventos: Err(motivo),
        }
    }

    /// Lo que aporta a una capacidad. Un servicio sin ninguna también cuenta: recibe avisos y puede pulsar «Atrás».
    fn aporta(&self, capacidad: CapacidadReal) -> NivelReal {
        use CapacidadServicio::{Captura, Gestos, LeerVentana};
        use EventoServicio::{Escritura, Notificacion, Otros, Texto, Ventana};
        const RAIZ: Raiz = Raiz::Acceso(Capacidad::Accesibilidad);
        let puede = |cuales: &[CapacidadServicio], alcance| match self.capacidades {
            Ok(c) if cuales.iter().any(|x| c.contains(x)) => NivelReal::si(alcance, RAIZ),
            Ok(_) => NivelReal::No,
            Err(motivo) => NivelReal::NoComprobable(motivo),
        };
        let recibe = |cuales: &[EventoServicio], alcance| match self.eventos {
            Ok(e) if cuales.iter().any(|x| e.contains(x)) => NivelReal::si(alcance, RAIZ),
            Ok(_) => NivelReal::No,
            Err(motivo) => NivelReal::NoComprobable(motivo),
        };
        match capacidad {
            CapacidadReal::LeerPantalla => puede(&[LeerVentana, Captura], Alcance::Total)
                // Casi todos los avisos traen el texto de lo que se abre, se pulsa o se enfoca.
                .unir(recibe(
                    &[Texto, Escritura, Notificacion, Ventana, Otros],
                    Alcance::Parcial,
                )),
            CapacidadReal::TocarPorLaPersona => puede(&[LeerVentana, Gestos], Alcance::Total)
                .unir(NivelReal::si(Alcance::Parcial, RAIZ)),
            CapacidadReal::InterceptarCodigos => puede(&[LeerVentana, Captura], Alcance::Total)
                .unir(recibe(&[Texto, Escritura, Notificacion], Alcance::Total))
                .unir(recibe(&[Ventana, Otros], Alcance::Parcial)),
            CapacidadReal::CubrirOtrasApps | CapacidadReal::ImpedirSuRetirada => {
                NivelReal::si(Alcance::Total, RAIZ)
            }
            CapacidadReal::InstalarApps | CapacidadReal::Ocultarse | CapacidadReal::UsarNfc => {
                NivelReal::No
            }
        }
    }
}

/// Une lo que aportan los servicios de accesibilidad a una capacidad en un nivel.
fn por_accesibilidad(app: &ObservacionApp, capacidad: CapacidadReal, nivel: Nivel) -> NivelReal {
    let (servicios, omitidos, motivo) = match &app.detalle.accesibilidad {
        Lectura::Presente(d) => (d.servicios.as_slice(), d.omitidos, Motivo::ErrorLectura),
        Lectura::Ausente => (&[][..], 0, Motivo::ErrorLectura),
        Lectura::NoComprobable(motivo) => (&[][..], 0, *motivo),
    };
    let mut resultado = NivelReal::No;
    let mut alguno = false;
    for servicio in servicios {
        let (cuenta, visto) = match nivel {
            Nivel::Declarado => (Lectura::Presente(()), servicio.declarado()),
            Nivel::Concedido | Nivel::Activo => (servicio.en_uso(), servicio.usado()),
        };
        match cuenta {
            Lectura::Presente(()) => {
                alguno = true;
                resultado = resultado.unir(visto.aporta(capacidad));
            }
            Lectura::Ausente => {}
            // No se sabe si cuenta: lo que aportaría queda en duda.
            Lectura::NoComprobable(m) => {
                if visto.aporta(capacidad) != NivelReal::No {
                    resultado = resultado.unir(NivelReal::NoComprobable(m));
                }
            }
        }
    }
    if omitidos > 0 && nivel == Nivel::Declarado {
        resultado = resultado.unir(NivelReal::NoComprobable(Motivo::ErrorLectura));
    }
    let senal = IdSenal::Capacidad(Capacidad::Accesibilidad, nivel);
    match app.senales.valor(senal) {
        // Se sabe que tiene el acceso y no con qué servicio.
        Lectura::Presente(()) if !alguno => resultado.unir(Visto::nada(motivo).aporta(capacidad)),
        Lectura::NoComprobable(m) if !alguno => resultado.unir(NivelReal::NoComprobable(m)),
        _ => resultado,
    }
}

impl ServicioAccesibilidad {
    /// Autorizarlo lo pone en marcha. Verlo en marcha también prueba que está autorizado.
    fn en_uso(&self) -> Valor {
        match self.enlazada {
            Lectura::Presente(_) => Lectura::Presente(()),
            _ => self.autorizado,
        }
    }

    fn declarado(&self) -> Visto<'_> {
        match (&self.manifiesto, &self.enlazada) {
            (Lectura::Presente(c), _) | (_, Lectura::Presente(c)) => Visto::todo(c),
            (Lectura::NoComprobable(motivo), _) => Visto::nada(*motivo),
            (Lectura::Ausente, _) => Visto::nada(Motivo::ErrorLectura),
        }
    }

    /// La app no puede cambiar en marcha lo que puede hacer, pero sí los avisos que recibe. Sin ver la configuración en
    /// uso, los del manifiesto no valen.
    fn usado(&self) -> Visto<'_> {
        let motivo = match &self.enlazada {
            Lectura::Presente(c) => return Visto::todo(c),
            Lectura::NoComprobable(motivo) => *motivo,
            Lectura::Ausente => Motivo::RestringidoPorSistema,
        };
        Visto {
            eventos: Err(motivo),
            ..self.declarado()
        }
    }
}

impl<'a> Visto<'a> {
    const fn todo(c: &'a ConfiguracionServicio) -> Self {
        Self {
            capacidades: Ok(&c.capacidades),
            eventos: Ok(&c.eventos),
        }
    }
}

impl Perfil {
    /// Describe la app. El análisis de su archivo, si lo hay, solo añade detalle.
    pub fn nuevo(app: &ObservacionApp, analisis: Option<&AnalisisApk>) -> Self {
        let nfc = nfc(app);
        let mut capacidades: BTreeMap<_, _> = CapacidadReal::TODOS
            .iter()
            .map(|&c| (c, estado(app, c, &nfc)))
            .collect();
        for (&referencia, &aparicion) in analisis.iter().flat_map(|a| &a.vistas) {
            let estado = referencia
                .capacidad_real()
                .and_then(|c| capacidades.get_mut(&c));
            if let Some(estado) = estado.filter(|e| e.la_tiene()) {
                estado.codigo.insert(referencia, aparicion);
            }
        }
        let activo = |c| app.senales.valor(IdSenal::Capacidad(c, Nivel::Activo));
        let control_amplio = match (
            activo(Capacidad::Accesibilidad),
            activo(Capacidad::Administrador),
        ) {
            (Lectura::Ausente, _) | (_, Lectura::Ausente) => Lectura::Ausente,
            (Lectura::NoComprobable(m), _) | (_, Lectura::NoComprobable(m)) => {
                Lectura::NoComprobable(m)
            }
            (Lectura::Presente(()), Lectura::Presente(())) => Lectura::Presente(()),
        };
        let mut accesibilidad = app.detalle.accesibilidad.clone();
        if let Lectura::Presente(detalle) = &mut accesibilidad {
            detalle.servicios.sort();
        }
        Self {
            capacidades,
            control_amplio,
            accesibilidad,
            nfc,
        }
    }
}

fn estado(app: &ObservacionApp, capacidad: CapacidadReal, nfc: &PerfilNfc) -> EstadoReal {
    use NivelReal::NoAplica;
    let accesos: &[Capacidad] = match capacidad {
        CapacidadReal::LeerPantalla | CapacidadReal::TocarPorLaPersona => &[],
        CapacidadReal::InterceptarCodigos => &[Capacidad::Sms, Capacidad::Notificaciones],
        CapacidadReal::CubrirOtrasApps => &[Capacidad::Superposicion],
        CapacidadReal::InstalarApps => &[Capacidad::InstalarApps],
        CapacidadReal::ImpedirSuRetirada => &[Capacidad::Administrador],
        CapacidadReal::Ocultarse => {
            return EstadoReal::nuevo(NoAplica, NoAplica, oculta(app));
        }
        CapacidadReal::UsarNfc => {
            let unir = |de: fn(&EstadoReal) -> &NivelReal| {
                de(&nfc.emular).clone().unir(de(&nfc.leer).clone())
            };
            return EstadoReal::nuevo(unir(|e| &e.declarada), NoAplica, unir(|e| &e.activa));
        }
    };
    let nivel = |nivel| {
        accesos
            .iter()
            .map(|&c| {
                NivelReal::de(
                    app.senales.valor(IdSenal::Capacidad(c, nivel)),
                    Raiz::Acceso(c),
                )
            })
            .fold(por_accesibilidad(app, capacidad, nivel), NivelReal::unir)
    };
    EstadoReal::nuevo(
        nivel(Nivel::Declarado),
        nivel(Nivel::Concedido),
        nivel(Nivel::Activo),
    )
}

/// Las apps del sistema sin icono son corrientes: no se dice que se oculten, ni que no.
fn oculta(app: &ObservacionApp) -> NivelReal {
    let valor = |rasgo| app.senales.valor(IdSenal::Rasgo(rasgo));
    match (valor(Rasgo::SinIconoVisible), valor(Rasgo::AppDelSistema)) {
        (Lectura::Ausente, _) => NivelReal::No,
        (_, Lectura::Presente(())) => NivelReal::NoAplica,
        (Lectura::NoComprobable(m), _) | (_, Lectura::NoComprobable(m)) => {
            NivelReal::NoComprobable(m)
        }
        (Lectura::Presente(()), Lectura::Ausente) => {
            NivelReal::si(Alcance::Total, Raiz::Apariencia)
        }
    }
}

fn nfc(app: &ObservacionApp) -> PerfilNfc {
    // Android no pide permiso a la persona ni dice si se está usando.
    let estado = |declarado: Valor| {
        let activa = match declarado {
            Lectura::Presente(()) => NivelReal::NoComprobable(Motivo::RestringidoPorSistema),
            otro => NivelReal::de(otro, Raiz::Nfc),
        };
        let declarada = NivelReal::de(declarado, Raiz::Nfc);
        EstadoReal::nuevo(declarada, NivelReal::NoAplica, activa)
    };
    PerfilNfc {
        emular: estado(app.senales.valor(IdSenal::Rasgo(Rasgo::EmulaTarjetaNfc))),
        leer: estado(app.detalle.nfc.permiso),
        detalle: app.detalle.nfc.clone(),
    }
}
