//! Cuánto pesa cada evidencia y cuánta confianza dan juntas. Dos tablas cerradas, sin porcentajes.

use std::collections::{BTreeMap, BTreeSet};

use crate::catalogo::enumeracion;
use crate::{
    AnalisisApk, Aparicion, Capacidad, CapacidadReal, Clasificacion, Confianza,
    DetalleAccesibilidad, Hallazgo, IdSenal, Identidad, Lectura, Motivo, Nivel, NivelReal, Perfil,
    Rasgo, Referencia, ResultadoReglas, Senales,
};

enumeracion! {
    /// Peso de una evidencia. No es una probabilidad.
    Fuerza {
        Contexto => "contexto", "Ayuda a entender, pero no demuestra nada";
        Apoyo => "apoyo", "Encaja, y también aparece en apps legítimas";
        Fuerte => "fuerte", "Es difícil de explicar en una app corriente";
        Determinante => "determinante", "Identifica a la app";
    }
}

/// Origen común de varias evidencias. Las que comparten raíz cuentan una sola vez.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Raiz {
    /// Coincidencia con un indicador conocido.
    Identidad,
    /// Un acceso, en cualquiera de sus niveles.
    Acceso(Capacidad),
    /// Cómo se muestra la app.
    Apariencia,
    /// Emular o leer tarjetas.
    Nfc,
    /// Certificado que la firma.
    Certificado,
    /// Lo que también deja un protector comercial.
    ContenidoOculto,
    /// Quién la instaló.
    Origen,
    /// Una señal suelta, que solo ayuda a entender.
    Senal(IdSenal),
}

impl Raiz {
    /// Nombre estable.
    pub fn nombre(self) -> String {
        match self {
            Self::Identidad => "identidad".to_owned(),
            Self::Acceso(c) => c.nombre().to_owned(),
            Self::Apariencia => "apariencia".to_owned(),
            Self::Nfc => "nfc".to_owned(),
            Self::Certificado => "certificado".to_owned(),
            Self::ContenidoOculto => "contenido_oculto".to_owned(),
            Self::Origen => "origen".to_owned(),
            Self::Senal(s) => s.nombre(),
        }
    }

    /// Descripción en español.
    pub fn descripcion(self) -> String {
        match self {
            Self::Identidad => "Identidad de la app".to_owned(),
            Self::Acceso(c) => c.descripcion().to_owned(),
            Self::Apariencia => "Apariencia de la app".to_owned(),
            Self::Nfc => "Uso de NFC".to_owned(),
            Self::Certificado => "Certificado que la firma".to_owned(),
            Self::ContenidoOculto => "Partes poco corrientes de su archivo".to_owned(),
            Self::Origen => "Quién la instaló".to_owned(),
            Self::Senal(s) => s.descripcion(),
        }
    }
}

enumeracion! {
    /// Qué explicación apoya una evidencia.
    Hipotesis {
        Espionaje => "espionaje", "Podría usarse para vigilar a la persona. No está demostrado que alguien lo haga";
        Supervision => "supervision", "Podría ser una app de supervisión, como las de control parental";
        DobleUso => "doble_uso", "Podría ser una app con un uso normal que también permite vigilar, como las de ubicación o acceso remoto";
        Troyano => "troyano", "Tiene lo que suelen usar las apps que roban cuentas bancarias. No demuestra que sea una";
        ReleNfc => "rele_nfc", "Podría reenviar los datos de una tarjeta. Las apps de pagos usan el mismo acceso";
        ControlAmplio => "control_amplio", "Tiene mucho control sobre el teléfono. También lo necesitan las apps de empresa y las ayudas de accesibilidad";
    }
}

impl Hipotesis {
    /// Explicaciones de las que trata un hallazgo. Una regla que solo pide revisar toma la de la identidad que la causó.
    pub fn de_hallazgo(hallazgo: &Hallazgo) -> BTreeSet<Self> {
        let una = |h| BTreeSet::from([h]);
        match hallazgo.clasificacion {
            Clasificacion::SoftwareEspia | Clasificacion::VigilanciaOControlRemoto => {
                una(Self::Espionaje)
            }
            Clasificacion::AppDeSupervision => una(Self::Supervision),
            Clasificacion::DobleUso => una(Self::DobleUso),
            Clasificacion::TroyanoBancario => una(Self::Troyano),
            Clasificacion::Suplantacion | Clasificacion::ConfiguracionDeRiesgo => BTreeSet::new(),
            Clasificacion::Revisar => {
                let identidad: BTreeSet<_> = hallazgo
                    .causas
                    .iter()
                    .filter(|id| matches!(id, IdSenal::Identidad(_)))
                    .filter_map(|&id| peso(id))
                    .flat_map(|p| p.sostiene.iter().copied())
                    .collect();
                if !identidad.is_empty() {
                    identidad
                } else if hallazgo
                    .causas
                    .contains(&IdSenal::Rasgo(Rasgo::EmulaTarjetaNfc))
                {
                    una(Self::ReleNfc)
                } else {
                    una(Self::ControlAmplio)
                }
            }
        }
    }
}

/// Fila de la tabla de fuerzas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Peso {
    /// Con qué otras evidencias cuenta como una sola.
    pub raiz: Raiz,
    /// Cuánto pesa.
    pub fuerza: Fuerza,
    /// Qué explicaciones apoya.
    pub sostiene: &'static [Hipotesis],
}

/// Peso de una señal presente. `None` si no es evidencia. Sin caso general: una señal nueva no compila hasta decidir
/// su fila. La accesibilidad vale más si se sabe que lee la pantalla y toca: lo decide [`Evidencias::nuevas`].
pub const fn peso(id: IdSenal) -> Option<Peso> {
    use Fuerza::{Apoyo, Contexto, Determinante, Fuerte};
    use Hipotesis::{DobleUso, Espionaje, ReleNfc, Supervision};
    const TODAS: &[Hipotesis] = Hipotesis::TODOS;
    let (raiz, fuerza, sostiene): (_, _, &'static [Hipotesis]) = match id {
        IdSenal::Capacidad(c, Nivel::Declarado) => (Raiz::Acceso(c), Contexto, TODAS),
        IdSenal::Capacidad(c, Nivel::Concedido | Nivel::Activo) => match c {
            Capacidad::Accesibilidad
            | Capacidad::Administrador
            | Capacidad::Notificaciones
            | Capacidad::Sms
            | Capacidad::Superposicion
            | Capacidad::InstalarApps => (Raiz::Acceso(c), Apoyo, TODAS),
            Capacidad::Ubicacion
            | Capacidad::Microfono
            | Capacidad::Camara
            | Capacidad::Llamadas
            | Capacidad::Contactos => (Raiz::Acceso(c), Apoyo, &[Espionaje]),
            Capacidad::UsoDeApps | Capacidad::Vpn => (Raiz::Acceso(c), Contexto, TODAS),
        },
        IdSenal::Rasgo(r) => match r {
            Rasgo::AppDelSistema | Rasgo::GestionadaPorMdm => return None,
            Rasgo::SinIconoVisible => (Raiz::Apariencia, Apoyo, TODAS),
            Rasgo::EmulaTarjetaNfc => (Raiz::Nfc, Apoyo, &[ReleNfc]),
            Rasgo::CambioCertificado => (Raiz::Certificado, Apoyo, TODAS),
            // Ser la elegida para pagar es otra cara de emular una tarjeta: la misma raíz, no una evidencia más.
            Rasgo::PagoPredeterminado => (Raiz::Nfc, Apoyo, &[ReleNfc]),
            Rasgo::InstaladorFueraDePlay
            | Rasgo::OrigenPlay
            | Rasgo::OrigenSinConfirmar
            | Rasgo::TiendaVerificada
            | Rasgo::IniciadorDelSistema => (Raiz::Origen, Contexto, TODAS),
            Rasgo::ArranqueAutomatico
            | Rasgo::ExentaDeBateria
            | Rasgo::ServicioEnPrimerPlano
            | Rasgo::CambioPermisosDeclarados
            | Rasgo::CambioPermisosConcedidos
            | Rasgo::NombreParecido
            | Rasgo::IconoParecido
            | Rasgo::PaqueteDeProtegida => (Raiz::Senal(id), Contexto, TODAS),
        },
        IdSenal::Identidad(i) => match i {
            Identidad::EspionajeConfirmado => (Raiz::Identidad, Determinante, &[Espionaje]),
            Identidad::SupervisionConfirmada => (Raiz::Identidad, Determinante, &[Supervision]),
            Identidad::DobleUsoConfirmado => (Raiz::Identidad, Determinante, &[DobleUso]),
            Identidad::SoloCertificado => (Raiz::Identidad, Fuerte, &[Espionaje]),
            Identidad::SoloPaquete => (Raiz::Identidad, Apoyo, &[Espionaje]),
            Identidad::SoloCertificadoDobleUso => (Raiz::Identidad, Fuerte, &[DobleUso]),
            Identidad::FirmaDistintaNoEspia | Identidad::SoloPaqueteNoEspia => {
                (Raiz::Identidad, Apoyo, &[Supervision, DobleUso])
            }
        },
        IdSenal::Dispositivo(_) => (Raiz::Senal(id), Contexto, TODAS),
    };
    Some(Peso {
        raiz,
        fuerza,
        sostiene,
    })
}

/// De dónde sale una evidencia.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FuenteIndicio {
    /// Una señal.
    Senal(IdSenal),
    /// Una función en el código de la app.
    Codigo(Referencia),
    /// La construcción del archivo de la app.
    Archivo,
    /// Un servicio de accesibilidad pidió en marcha algo distinto de lo que declara.
    CambioEnMarcha,
}

impl FuenteIndicio {
    /// Nombre estable.
    pub fn nombre(self) -> String {
        match self {
            Self::Senal(id) => id.nombre(),
            Self::Codigo(r) => format!("codigo.{}", r.nombre()),
            Self::Archivo => "archivo.contenido_oculto".to_owned(),
            Self::CambioEnMarcha => "accesibilidad.cambio_en_marcha".to_owned(),
        }
    }

    /// Descripción en español.
    pub fn descripcion(self) -> String {
        match self {
            Self::Senal(id) => id.descripcion(),
            Self::Codigo(r) => r.descripcion().to_owned(),
            Self::Archivo => "El archivo de la app tiene partes que no se pudieron revisar o que no son corrientes. También ocurre en apps legítimas".to_owned(),
            Self::CambioEnMarcha => "Su servicio de accesibilidad usa ahora una configuración distinta de la que declara. También lo hacen apps legítimas".to_owned(),
        }
    }
}

/// Evidencia con su peso. En el código no se llama así porque `Evidencia` es lo que se entrega a Seguridad.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Indicio {
    /// Con qué otras cuenta como una sola.
    pub raiz: Raiz,
    /// Cuánto pesa.
    pub fuerza: Fuerza,
    /// De dónde sale.
    pub fuente: FuenteIndicio,
    /// Qué explicaciones apoya.
    pub sostiene: &'static [Hipotesis],
}

/// Evidencias de una app: las comprobadas y las que faltan.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Evidencias {
    /// Comprobadas.
    pub comprobadas: BTreeSet<Indicio>,
    /// Lo que valdría cada una si se comprobara. No suman.
    pub en_duda: BTreeMap<Indicio, Motivo>,
}

impl Evidencias {
    /// Clasifica lo observado. `senales` incluye las que calcula el motor.
    pub fn nuevas(senales: &Senales, perfil: &Perfil, analisis: Option<&AnalisisApk>) -> Self {
        let mut evidencias = Self::default();
        let (control, control_en_duda) = control_por_accesibilidad(perfil);
        for (id, valor) in senales.iter() {
            let Some(peso) = peso(id) else {
                continue;
            };
            let acceso = Raiz::Acceso(Capacidad::Accesibilidad);
            let en_uso = matches!(id, IdSenal::Capacidad(_, Nivel::Concedido | Nivel::Activo));
            let indicio = |fuerza| Indicio {
                raiz: peso.raiz,
                fuerza,
                fuente: FuenteIndicio::Senal(id),
                sostiene: peso.sostiene,
            };
            let de_accesibilidad = peso.raiz == acceso && en_uso;
            match valor {
                Lectura::Presente(()) => {
                    let fuerza = if de_accesibilidad && control {
                        Fuerza::Fuerte
                    } else {
                        peso.fuerza
                    };
                    evidencias.comprobadas.insert(indicio(fuerza));
                    if let Some(motivo) = control_en_duda.filter(|_| de_accesibilidad) {
                        evidencias.en_duda.insert(indicio(Fuerza::Fuerte), motivo);
                    }
                }
                // Sin una revisión anterior no hay nada que comprobar: ese pasado no se sabrá nunca.
                Lectura::NoComprobable(Motivo::PrimeraRevision | Motivo::RegistroAusente)
                    if peso.raiz == Raiz::Certificado => {}
                Lectura::NoComprobable(motivo) if peso.fuerza > Fuerza::Contexto => {
                    let fuerza = if de_accesibilidad {
                        Fuerza::Fuerte
                    } else {
                        peso.fuerza
                    };
                    evidencias.en_duda.insert(indicio(fuerza), motivo);
                }
                Lectura::Ausente | Lectura::NoComprobable(_) => {}
            }
        }
        let cambio = |d: &DetalleAccesibilidad| {
            (d.servicios.iter()).any(|s| s.cambio_en_marcha() == Lectura::Presente(()))
        };
        if perfil.accesibilidad.dato().is_some_and(cambio) {
            evidencias.comprobadas.insert(Indicio {
                raiz: Raiz::Acceso(Capacidad::Accesibilidad),
                fuerza: Fuerza::Contexto,
                fuente: FuenteIndicio::CambioEnMarcha,
                sostiene: Hipotesis::TODOS,
            });
        }
        if let Some(analisis) = analisis {
            evidencias.anotar_archivo(senales, analisis);
        }
        evidencias
    }

    fn anotar_archivo(&mut self, senales: &Senales, analisis: &AnalisisApk) {
        if let Some(fuerza) = analisis.contenido_oculto() {
            self.comprobadas.insert(Indicio {
                raiz: Raiz::ContenidoOculto,
                fuerza,
                fuente: FuenteIndicio::Archivo,
                sostiene: Hipotesis::TODOS,
            });
        }
        for (&referencia, &aparicion) in &analisis.vistas {
            let (raiz, usa): (_, &[IdSenal]) = match referencia {
                Referencia::CapturaDePantalla | Referencia::Gestos => (
                    Raiz::Acceso(Capacidad::Accesibilidad),
                    &[IdSenal::Capacidad(Capacidad::Accesibilidad, Nivel::Activo)],
                ),
                Referencia::Sms => (
                    Raiz::Acceso(Capacidad::Sms),
                    &[IdSenal::Capacidad(Capacidad::Sms, Nivel::Concedido)],
                ),
                Referencia::Instalacion => (
                    Raiz::Acceso(Capacidad::InstalarApps),
                    &[IdSenal::Capacidad(
                        Capacidad::InstalarApps,
                        Nivel::Concedido,
                    )],
                ),
                Referencia::OcultarIcono => {
                    (Raiz::Apariencia, &[IdSenal::Rasgo(Rasgo::SinIconoVisible)])
                }
                // Ya cuentan en el contenido oculto.
                Referencia::CargaDinamica | Referencia::Reflexion => continue,
            };
            let en_uso = usa
                .iter()
                .any(|&id| senales.valor(id) == Lectura::Presente(()));
            let fuerza = if en_uso && aparicion == Aparicion::Metodo {
                Fuerza::Apoyo
            } else {
                Fuerza::Contexto
            };
            self.comprobadas.insert(Indicio {
                raiz,
                fuerza,
                fuente: FuenteIndicio::Codigo(referencia),
                sostiene: Hipotesis::TODOS,
            });
        }
    }

    /// Confianza en una explicación con lo comprobado. `None`: sin respaldo suficiente, no se afirma nada.
    pub fn confianza(&self, hipotesis: Hipotesis) -> Option<Confianza> {
        combinar(self.comprobadas.iter(), hipotesis)
    }

    /// Respaldo de una explicación.
    pub fn respaldo(&self, hipotesis: Hipotesis) -> Respaldo {
        let sostiene = |i: &&Indicio| i.sostiene.contains(&hipotesis);
        let ya_vale = |i: &Indicio| {
            self.comprobadas
                .iter()
                .filter(sostiene)
                .any(|c| c.raiz == i.raiz && c.fuerza >= i.fuerza)
        };
        let faltan: Vec<_> = self
            .en_duda
            .iter()
            .filter(|(i, _)| sostiene(i) && !ya_vale(i))
            .map(|(&i, &motivo)| (i, motivo))
            .collect();
        let todo = self.comprobadas.iter().chain(faltan.iter().map(|(i, _)| i));
        Respaldo {
            hipotesis,
            confianza: self.confianza(hipotesis),
            podria_llegar_a: combinar(todo, hipotesis),
            indicios: self.comprobadas.iter().filter(sostiene).copied().collect(),
            faltan,
        }
    }
}

/// ¿La accesibilidad lee la pantalla y toca, sin límites? Y si no se sabe, por qué.
fn control_por_accesibilidad(perfil: &Perfil) -> (bool, Option<Motivo>) {
    let nivel = |c| perfil.capacidades.get(&c).map(|e| &e.activa);
    let ambas = [
        nivel(CapacidadReal::LeerPantalla),
        nivel(CapacidadReal::TocarPorLaPersona),
    ];
    let total = |n: &Option<&NivelReal>| n.is_some_and(NivelReal::es_total);
    if ambas.iter().all(total) {
        return (true, None);
    }
    let motivo = |n: &Option<&NivelReal>| match n {
        Some(NivelReal::NoComprobable(motivo)) => Some(*motivo),
        Some(NivelReal::Si {
            alcance: crate::Alcance::SinComprobar,
            ..
        }) => Some(Motivo::ErrorLectura),
        _ => None,
    };
    // Si una de las dos se descartó, la otra ya no importa.
    let descartada = ambas.iter().any(|n| !total(n) && motivo(n).is_none());
    let duda = ambas.iter().find_map(motivo);
    (false, duda.filter(|_| !descartada))
}

/// Tabla de combinaciones. Cuenta raíces distintas, cada una con su mayor fuerza. El contenido oculto se muestra, pero
/// no decide la fila.
fn combinar<'a>(
    indicios: impl Iterator<Item = &'a Indicio>,
    hipotesis: Hipotesis,
) -> Option<Confianza> {
    let mut raices: BTreeMap<Raiz, Fuerza> = BTreeMap::new();
    for i in indicios {
        if i.raiz != Raiz::ContenidoOculto && i.sostiene.contains(&hipotesis) {
            let fuerza = raices.entry(i.raiz).or_insert(i.fuerza);
            *fuerza = i.fuerza.max(*fuerza);
        }
    }
    let cuantas = |f| raices.values().filter(|&&x| x == f).count();
    match (
        cuantas(Fuerza::Determinante),
        cuantas(Fuerza::Fuerte),
        cuantas(Fuerza::Apoyo),
    ) {
        (1.., _, _) | (0, 2.., _) => Some(Confianza::Alta),
        (0, 1, 1..) => Some(Confianza::Media),
        (0, 1, 0) | (0, 0, 2..) => Some(Confianza::Baja),
        (0, 0, 0 | 1) => None,
    }
}

/// Qué sostiene una explicación y qué falta por comprobar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Respaldo {
    /// Explicación.
    pub hipotesis: Hipotesis,
    /// Confianza con lo comprobado. Nunca menor que la de una regla que se cumplió.
    pub confianza: Option<Confianza>,
    /// A cuánto llegaría si se comprobara lo que falta y estuviera presente.
    pub podria_llegar_a: Option<Confianza>,
    /// Evidencias comprobadas.
    pub indicios: Vec<Indicio>,
    /// Evidencias sin comprobar que cambiarían algo.
    pub faltan: Vec<(Indicio, Motivo)>,
}

impl Respaldo {
    /// Respaldo de cada explicación de la que trata algún hallazgo. No añade ninguna: una app sin hallazgos no tiene.
    pub fn de_hallazgos(resultado: &ResultadoReglas, evidencias: &Evidencias) -> Vec<Self> {
        let mut declarada: BTreeMap<Hipotesis, Confianza> = BTreeMap::new();
        for hallazgo in &resultado.hallazgos {
            for h in Hipotesis::de_hallazgo(hallazgo) {
                let c = declarada.entry(h).or_insert(hallazgo.confianza);
                *c = hallazgo.confianza.max(*c);
            }
        }
        declarada
            .into_iter()
            .map(|(h, declarada)| {
                let mut respaldo = evidencias.respaldo(h);
                respaldo.confianza = respaldo.confianza.max(Some(declarada));
                respaldo.podria_llegar_a = respaldo.podria_llegar_a.max(respaldo.confianza);
                respaldo
            })
            .collect()
    }
}
