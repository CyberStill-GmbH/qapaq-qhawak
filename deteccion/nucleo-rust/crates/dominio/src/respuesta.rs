//! Qué hacer con una app señalada, paso a paso, sin poner en peligro a la persona ni perder pruebas.
//!
//! Ningún camino empieza por desinstalar. Se llega a ese paso solo después de pedir ayuda o de avisar al banco, de
//! guardar la evidencia y de quitar los accesos.

use std::collections::BTreeSet;
use std::fmt;

use crate::catalogo::enumeracion;
use crate::{Fecha, Guia, HuellaSha256, Lectura, Origen, Paquete, ReferenciaRegla, Valor};

enumeracion! {
    /// Camino de un caso. Ordenados de menos a más prudente.
    Ruta {
        Reconocer => "reconocer", "Preguntar primero si la persona la reconoce";
        Troyano => "troyano", "Posible troyano bancario";
        PedirAyuda => "pedir_ayuda", "Posible espionaje o vigilancia, o caso ambiguo";
    }
}

enumeracion! {
    /// Paso pendiente de un caso.
    Paso {
        Reconocer => "reconocer", "Decir si reconoces la app y si la necesitas";
        PedirAyuda => "pedir_ayuda", "Pedir ayuda a Seguridad desde otro teléfono. No desinstales la app todavía";
        CortarConexion => "cortar_conexion", "Activar el modo avión y apagar el wifi";
        LlamarAlBanco => "llamar_al_banco", "Llamar a tu banco desde otro teléfono";
        UsarOtroTelefono => "usar_otro_telefono", "Usar otro teléfono para el banco, las claves y hablar de esto";
        GuardarEvidencia => "guardar_evidencia", "Entregar a Seguridad los datos de la app, desde otro teléfono";
        QuitarAccesos => "quitar_accesos", "Quitarle la accesibilidad y la administración del dispositivo";
        Desinstalar => "desinstalar", "Desinstalarla con el diálogo de Android";
        Comprobar => "comprobar", "Comprobar que ya no está instalada";
        RecuperarCuentas => "recuperar_cuentas", "Cambiar las claves desde otro teléfono y revisar tus cuentas";
        Cerrado => "cerrado", "Nada pendiente";
    }
}

enumeracion! {
    /// Cómo terminó un caso.
    Cierre {
        Conservada => "conservada", "La persona decidió conservar la app";
        Retirada => "retirada", "La app ya no está instalada";
    }
}

impl Ruta {
    /// Camino que corresponde a una guía. Todo lo que no sea un troyano claro ni una simple duda pide ayuda primero.
    pub const fn de_guia(guia: Guia) -> Self {
        match guia {
            Guia::RevisarEnAjustes | Guia::ConfirmarSiLaReconoces => Self::Reconocer,
            Guia::CortarConexionYLlamarAlBanco => Self::Troyano,
            Guia::PedirAyudaAntesDeDesinstalar | Guia::Prudente => Self::PedirAyuda,
        }
    }

    /// Pasos en orden. `Cerrado` va después del último.
    const fn pasos(self) -> &'static [Paso] {
        use Paso::*;
        match self {
            Self::Reconocer => &[
                Reconocer,
                PedirAyuda,
                UsarOtroTelefono,
                GuardarEvidencia,
                QuitarAccesos,
                Desinstalar,
                Comprobar,
                RecuperarCuentas,
            ],
            Self::PedirAyuda => &[
                PedirAyuda,
                UsarOtroTelefono,
                GuardarEvidencia,
                QuitarAccesos,
                Desinstalar,
                Comprobar,
                RecuperarCuentas,
            ],
            Self::Troyano => &[
                CortarConexion,
                LlamarAlBanco,
                GuardarEvidencia,
                QuitarAccesos,
                Desinstalar,
                Comprobar,
                RecuperarCuentas,
            ],
        }
    }

    const fn primero(self) -> Paso {
        match self {
            Self::Reconocer => Paso::Reconocer,
            Self::Troyano => Paso::CortarConexion,
            Self::PedirAyuda => Paso::PedirAyuda,
        }
    }
}

/// Lo mínimo para que Seguridad identifique la app aunque ya no esté. Sin nombre visible, contenido, uso ni otras apps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidencia {
    /// Día en que se observó.
    pub fecha: Fecha,
    /// Versión, si se pudo leer.
    pub version_codigo: Option<u64>,
    /// Certificados, si se pudieron leer.
    pub certificados: Option<BTreeSet<HuellaSha256>>,
    /// Instalador que declara Android, si consta.
    pub instalador: Option<Paquete>,
    /// Origen interpretado.
    pub origen: Origen,
    /// Reglas que la señalaron, sin repetir y en orden.
    pub reglas: BTreeSet<ReferenciaRegla>,
}

/// Algo que ocurrió. Lo que dice la persona y lo que se observa son eventos distintos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Evento {
    /// La persona la reconoce y la necesita.
    LaReconoce,
    /// No la reconoce, o no está segura.
    NoLaReconoce,
    /// Seguridad ya acompaña a la persona y acordaron seguir.
    AyudaRecibida,
    /// Cortó la conexión.
    ConexionCortada,
    /// Habló con su banco.
    BancoAvisado,
    /// Tiene otro teléfono a mano.
    OtroTelefonoListo,
    /// Seguridad tiene los datos de la app.
    EvidenciaEntregada,
    /// Se leyó si la app conserva sus accesos.
    AccesosObservados {
        /// Servicio de accesibilidad concedido.
        accesibilidad: Valor,
        /// Administración concedida.
        administrador: Valor,
        /// La persona dice haberlos quitado. Solo cuenta para lo que Android no dejó comprobar.
        segun_la_persona: bool,
    },
    /// El diálogo de Android se cerró. No dice si la desinstaló.
    DialogoCerrado,
    /// Se comprobó si sigue instalada: `Presente` significa que sí.
    PresenciaObservada(Valor),
    /// Revisó sus cuentas y cambió las claves.
    CuentasRevisadas,
    /// Decidió conservarla, ya con ayuda o con el banco avisado.
    Conservar,
}

/// El evento no corresponde al paso pendiente. El caso no cambia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventoFueraDeLugar;

impl fmt::Display for EventoFueraDeLugar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("el evento no corresponde al paso pendiente")
    }
}

impl std::error::Error for EventoFueraDeLugar {}

/// Respuesta a una app. Se puede abandonar en cualquier paso y seguir después.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caso {
    /// App.
    pub paquete: Paquete,
    /// Día en que se abrió.
    pub abierto: Fecha,
    /// Último día con un cambio.
    pub actualizado: Fecha,
    /// Datos de la app. Se toman al abrir el caso, antes de tocar nada.
    pub evidencia: Evidencia,
    ruta: Ruta,
    paso: Paso,
    cierre: Option<Cierre>,
    retirada: bool,
    accesos_sin_comprobar: bool,
    intentos: u8,
}

/// Partes de un caso guardado que solo cambia la máquina.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progreso {
    /// Camino.
    pub ruta: Ruta,
    /// Paso pendiente.
    pub paso: Paso,
    /// Cómo terminó, si está cerrado.
    pub cierre: Option<Cierre>,
    /// La última vez que se miró, no estaba instalada.
    pub retirada: bool,
    /// Se siguió adelante sin poder comprobar que perdió los accesos.
    pub accesos_sin_comprobar: bool,
    /// Desinstalaciones que no la quitaron, desde la última ayuda.
    pub intentos: u8,
}

/// Desinstalaciones fallidas antes de volver a pedir ayuda.
const INTENTOS: u8 = 3;

impl Caso {
    /// Abre un caso en el primer paso de su camino.
    pub fn abrir(paquete: Paquete, ruta: Ruta, evidencia: Evidencia, hoy: Fecha) -> Self {
        Self {
            paquete,
            abierto: hoy,
            actualizado: hoy,
            evidencia,
            ruta,
            paso: ruta.primero(),
            cierre: None,
            retirada: false,
            accesos_sin_comprobar: false,
            intentos: 0,
        }
    }

    /// Recupera un caso guardado. `None` si sus partes no son coherentes entre sí.
    pub fn restaurar(
        paquete: Paquete,
        (abierto, actualizado): (Fecha, Fecha),
        evidencia: Evidencia,
        p: Progreso,
    ) -> Option<Self> {
        let cerrado = p.paso == Paso::Cerrado;
        let coherente = cerrado == p.cierre.is_some()
            && (cerrado || p.ruta.pasos().contains(&p.paso))
            // Al agotarlos se vuelve a pedir ayuda, y de ahí solo se sale con ella.
            && (p.intentos < INTENTOS || p.intentos == INTENTOS && p.paso == Paso::PedirAyuda)
            && match p.paso {
                // Con la app fuera no hay nada que quitar, y sin ella fuera no se dan por hechos los pasos.
                Paso::QuitarAccesos | Paso::Desinstalar | Paso::Comprobar => !p.retirada,
                Paso::RecuperarCuentas => p.retirada,
                Paso::Cerrado => p.retirada == (p.cierre == Some(Cierre::Retirada)),
                _ => true,
            };
        coherente.then_some(Self {
            paquete,
            abierto,
            actualizado,
            evidencia,
            ruta: p.ruta,
            paso: p.paso,
            cierre: p.cierre,
            retirada: p.retirada,
            accesos_sin_comprobar: p.accesos_sin_comprobar,
            intentos: p.intentos,
        })
    }

    /// Estado de la máquina.
    pub const fn progreso(&self) -> Progreso {
        Progreso {
            ruta: self.ruta,
            paso: self.paso,
            cierre: self.cierre,
            retirada: self.retirada,
            accesos_sin_comprobar: self.accesos_sin_comprobar,
            intentos: self.intentos,
        }
    }

    /// Aplica un evento. Si no corresponde al paso, el caso queda igual.
    pub fn aplicar(&mut self, evento: Evento, hoy: Fecha) -> Result<(), EventoFueraDeLugar> {
        let mut nuevo = self.clone();
        nuevo.transitar(evento)?;
        if nuevo != *self {
            nuevo.actualizado = hoy;
            *self = nuevo;
        }
        Ok(())
    }

    fn transitar(&mut self, evento: Evento) -> Result<(), EventoFueraDeLugar> {
        match (self.paso, evento) {
            (Paso::Cerrado, _) => return Err(EventoFueraDeLugar),
            (_, Evento::PresenciaObservada(presencia)) => self.presencia(presencia),
            (Paso::Reconocer, Evento::LaReconoce) => self.cerrar(if self.retirada {
                Cierre::Retirada
            } else {
                Cierre::Conservada
            }),
            (Paso::PedirAyuda, Evento::AyudaRecibida) => {
                self.intentos = 0;
                self.avanzar();
            }
            (Paso::Reconocer, Evento::NoLaReconoce)
            | (Paso::CortarConexion, Evento::ConexionCortada)
            | (Paso::LlamarAlBanco, Evento::BancoAvisado)
            | (Paso::UsarOtroTelefono, Evento::OtroTelefonoListo)
            | (Paso::GuardarEvidencia, Evento::EvidenciaEntregada)
            | (Paso::Desinstalar, Evento::DialogoCerrado) => self.avanzar(),
            (
                Paso::QuitarAccesos | Paso::Desinstalar,
                Evento::AccesosObservados {
                    accesibilidad,
                    administrador,
                    segun_la_persona,
                },
            ) => self.accesos([accesibilidad, administrador], segun_la_persona),
            (Paso::RecuperarCuentas, Evento::CuentasRevisadas) => self.cerrar(Cierre::Retirada),
            (
                Paso::UsarOtroTelefono
                | Paso::GuardarEvidencia
                | Paso::QuitarAccesos
                | Paso::Desinstalar,
                Evento::Conservar,
            ) if !self.retirada => self.cerrar(Cierre::Conservada),
            _ => return Err(EventoFueraDeLugar),
        }
        Ok(())
    }

    fn cerrar(&mut self, cierre: Cierre) {
        self.paso = Paso::Cerrado;
        self.cierre = Some(cierre);
        self.retirada = cierre == Cierre::Retirada;
    }

    /// Pasa al siguiente. Los pasos que quitan la app se saltan si ya no está.
    fn avanzar(&mut self) {
        let siguientes = self
            .ruta
            .pasos()
            .iter()
            .skip_while(|p| **p != self.paso)
            .skip(1);
        let quita =
            |p: &Paso| matches!(p, Paso::QuitarAccesos | Paso::Desinstalar | Paso::Comprobar);
        if let Some(&paso) = siguientes
            .into_iter()
            .find(|p| !(self.retirada && quita(p)))
        {
            self.paso = paso;
        }
    }

    fn accesos(&mut self, vistos: [Valor; 2], segun_la_persona: bool) {
        let alguno = vistos.contains(&Lectura::Presente(()));
        let comprobados = vistos.iter().all(|v| *v == Lectura::Ausente);
        if alguno {
            self.paso = Paso::QuitarAccesos;
            self.accesos_sin_comprobar = false;
        } else if self.paso == Paso::QuitarAccesos && (comprobados || segun_la_persona) {
            self.accesos_sin_comprobar = !comprobados;
            self.avanzar();
        }
    }

    fn presencia(&mut self, presencia: Valor) {
        match presencia {
            // Sigue pendiente: no saberlo no equivale a que ya no esté.
            Lectura::NoComprobable(_) => {}
            Lectura::Ausente => {
                self.retirada = true;
                if matches!(
                    self.paso,
                    Paso::QuitarAccesos | Paso::Desinstalar | Paso::Comprobar
                ) {
                    self.paso = Paso::RecuperarCuentas;
                }
            }
            Lectura::Presente(()) => {
                self.retirada = false;
                match self.paso {
                    Paso::Comprobar => {
                        self.intentos += 1;
                        if self.intentos >= INTENTOS {
                            // Algo impide quitarla: hace falta alguien que mire el teléfono.
                            self.ruta = Ruta::PedirAyuda;
                            self.paso = Paso::PedirAyuda;
                        } else {
                            self.paso = Paso::QuitarAccesos;
                        }
                    }
                    // Ha vuelto.
                    Paso::RecuperarCuentas => self.paso = Paso::QuitarAccesos,
                    _ => {}
                }
            }
        }
    }

    /// Una revisión posterior encontró algo que pide más prudencia. Nunca pasa a un camino menos prudente, y uno nuevo
    /// empieza por su primer paso.
    pub fn agravar(&mut self, ruta: Ruta, hoy: Fecha) {
        if self.paso != Paso::Cerrado && ruta > self.ruta {
            // Quien ya tiene ayuda sigue donde estaba. Un posible troyano entonces es un caso ambiguo.
            let con_ayuda = self.ruta == Ruta::Reconocer
                && !matches!(self.paso, Paso::Reconocer | Paso::PedirAyuda);
            if con_ayuda {
                self.ruta = Ruta::PedirAyuda;
            } else {
                self.ruta = ruta;
                self.paso = ruta.primero();
            }
            self.actualizado = hoy;
        }
    }
}
