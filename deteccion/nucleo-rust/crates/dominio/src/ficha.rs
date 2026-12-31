//! Cómo se hace cada paso en cada versión de Android: qué pantalla se abre, cuál si esa no está, cómo se comprueba y qué
//! hacer si falla. Kotlin abre la pantalla. Nada de esto toca ni desinstala por la persona.

use crate::catalogo::enumeracion;
use crate::{Capacidad, IdSenal, Nivel, SenalDispositivo};

enumeracion! {
    /// Acceso que se retira antes de desinstalar, en este orden. La accesibilidad primero: con ella, la app puede tocar
    /// la pantalla y deshacer los demás pasos.
    AccesoRetirable {
        Accesibilidad => "accesibilidad", "Apaga su servicio de accesibilidad";
        Administrador => "administrador", "Desactívala como administradora del teléfono";
        Notificaciones => "notificaciones", "Quítale el acceso a las notificaciones";
        Superposicion => "superposicion", "Quítale el permiso de mostrarse sobre otras apps";
    }
}

impl AccesoRetirable {
    /// Acceso sensible que le corresponde.
    pub const fn capacidad(self) -> Capacidad {
        match self {
            Self::Accesibilidad => Capacidad::Accesibilidad,
            Self::Administrador => Capacidad::Administrador,
            Self::Notificaciones => Capacidad::Notificaciones,
            Self::Superposicion => Capacidad::Superposicion,
        }
    }

    /// Hace falta comprobarlo para desinstalar. La superposición no: hasta Android 10 no se puede leer, y no impide nada.
    pub const fn obligatorio(self) -> bool {
        !matches!(self, Self::Superposicion)
    }
}

enumeracion! {
    /// Pantalla de Android que abre un paso. El nombre es la clave que usa Kotlin.
    AccionSistema {
        ListaDeAccesibilidad => "lista_de_accesibilidad", "Servicios de accesibilidad";
        Administradores => "administradores", "Apps de administración del dispositivo";
        NotificacionesDeLaApp => "notificaciones_de_la_app", "Acceso a notificaciones de esa app";
        ListaDeNotificaciones => "lista_de_notificaciones", "Apps que leen las notificaciones";
        SuperposicionDeLaApp => "superposicion_de_la_app", "Mostrar esa app sobre otras";
        ListaDeSuperposicion => "lista_de_superposicion", "Apps que se muestran sobre otras";
        InstalarDesdeLaApp => "instalar_desde_la_app", "Permitir que esa app instale otras";
        FichaDeLaApp => "ficha_de_la_app", "Información de la app";
        DialogoDeDesinstalar => "dialogo_de_desinstalar", "Diálogo para desinstalar";
        ModoAvion => "modo_avion", "Modo avión";
        Conexiones => "conexiones", "Redes e internet";
        Desarrollador => "desarrollador", "Opciones de desarrollador";
        Vpn => "vpn", "VPN";
        Seguridad => "seguridad", "Seguridad";
        Ajustes => "ajustes", "Ajustes";
        Indicaciones => "indicaciones", "Sin pantalla: se explica por escrito y se ofrece ayuda";
    }
}

/// Lo que se hace en un paso concreto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PasoConcreto {
    /// Quitarle un acceso.
    Quitar(AccesoRetirable),
    /// Quitarle el permiso de instalar apps, si trajo a otra.
    QuitarInstalacion,
    /// Desactivarla, si venía con el teléfono y no se puede desinstalar.
    Desactivar,
    /// Desinstalarla.
    Desinstalar,
    /// Cortar la conexión.
    CortarConexion,
    /// Cambiar un ajuste de riesgo del teléfono.
    Ajuste(SenalDispositivo),
}

/// Cómo se sabe que un paso está hecho.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComoSeComprueba {
    /// Mirando otra vez el teléfono: la señal debe faltar.
    Observada(IdSenal),
    /// La app falta en una lista completa.
    Inventario,
    /// La app consta como desactivada.
    Desactivada,
    /// Android no lo dice. Se anota que lo dijo la persona.
    PalabraDeLaPersona,
}

enumeracion! {
    /// Qué hacer si el paso no sale.
    SiFalla {
        ContarIntento => "contar_intento", "Volver a intentarlo. Al tercer intento, pedir ayuda";
        VolverALosAccesos => "volver_a_los_accesos", "Mirar otra vez sus accesos: alguno puede impedirlo";
        DarIndicaciones => "dar_indicaciones", "Explicarlo por escrito y ofrecer ayuda. No darlo por hecho";
        PedirAyuda => "pedir_ayuda", "Pedir ayuda a Seguridad desde otro teléfono";
    }
}

/// Todo lo que hace falta para dar un paso. Los cuatro datos son obligatorios: sin uno, no compila.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FichaPaso {
    /// Pantalla que se abre.
    pub accion: AccionSistema,
    /// Pantalla que se abre si esa falta o no es del sistema.
    pub alternativa: AccionSistema,
    /// Cómo se sabe que está hecho.
    pub comprobacion: ComoSeComprueba,
    /// Qué hacer si no sale.
    pub si_falla: SiFalla,
}

/// Desde esta versión se puede abrir el acceso a notificaciones de una sola app, y leer el permiso de superposición.
const ANDROID_11: u16 = 30;

impl PasoConcreto {
    /// Todos los pasos que abren alguna pantalla.
    pub fn todos() -> impl Iterator<Item = Self> {
        let accesos = AccesoRetirable::TODOS.iter().map(|&a| Self::Quitar(a));
        let ajustes = SenalDispositivo::TODOS.iter().map(|&s| Self::Ajuste(s));
        accesos
            .chain([
                Self::QuitarInstalacion,
                Self::Desactivar,
                Self::Desinstalar,
                Self::CortarConexion,
            ])
            .chain(ajustes)
    }

    /// Cómo se hace en esta versión de Android.
    pub fn ficha(self, nivel_api: u16) -> FichaPaso {
        use AccionSistema as A;
        use ComoSeComprueba::{Desactivada, Inventario, Observada, PalabraDeLaPersona};
        let moderno = nivel_api >= ANDROID_11;
        let concedido = |c| Observada(IdSenal::Capacidad(c, Nivel::Concedido));
        // Hasta Android 10 no se puede leer el permiso de otra app.
        let especial = |c| {
            if moderno {
                concedido(c)
            } else {
                PalabraDeLaPersona
            }
        };
        let (accion, alternativa, comprobacion, si_falla) = match self {
            Self::Quitar(acceso) => {
                let (accion, alternativa) = match acceso {
                    AccesoRetirable::Accesibilidad => (A::ListaDeAccesibilidad, A::Ajustes),
                    AccesoRetirable::Administrador => (A::Administradores, A::Seguridad),
                    AccesoRetirable::Notificaciones if moderno => {
                        (A::NotificacionesDeLaApp, A::ListaDeNotificaciones)
                    }
                    AccesoRetirable::Notificaciones => (A::ListaDeNotificaciones, A::Ajustes),
                    // Desde Android 11 la pantalla de una sola app ya no se puede abrir desde fuera.
                    AccesoRetirable::Superposicion if moderno => {
                        (A::ListaDeSuperposicion, A::FichaDeLaApp)
                    }
                    AccesoRetirable::Superposicion => (A::SuperposicionDeLaApp, A::FichaDeLaApp),
                };
                let comprobacion = match acceso {
                    AccesoRetirable::Superposicion => especial(Capacidad::Superposicion),
                    otro => concedido(otro.capacidad()),
                };
                (accion, alternativa, comprobacion, SiFalla::ContarIntento)
            }
            Self::QuitarInstalacion => (
                A::InstalarDesdeLaApp,
                A::Seguridad,
                especial(Capacidad::InstalarApps),
                SiFalla::DarIndicaciones,
            ),
            Self::Desactivar => (
                A::FichaDeLaApp,
                A::Ajustes,
                Desactivada,
                SiFalla::PedirAyuda,
            ),
            Self::Desinstalar => (
                A::DialogoDeDesinstalar,
                A::FichaDeLaApp,
                Inventario,
                SiFalla::VolverALosAccesos,
            ),
            // El wifi puede seguir encendido en modo avión.
            Self::CortarConexion => (
                A::ModoAvion,
                A::Conexiones,
                PalabraDeLaPersona,
                SiFalla::DarIndicaciones,
            ),
            Self::Ajuste(senal) => {
                let accion = match senal {
                    SenalDispositivo::DepuracionUsb
                    | SenalDispositivo::DepuracionInalambrica
                    | SenalDispositivo::OpcionesDesarrollador => A::Desarrollador,
                    SenalDispositivo::SinBloqueoPantalla
                    | SenalDispositivo::CertificadosAnadidos => A::Seguridad,
                    SenalDispositivo::VpnEnRedActiva => A::Vpn,
                    // No hay un ajuste que quite el acceso root.
                    SenalDispositivo::IndiciosRoot => A::Indicaciones,
                    SenalDispositivo::ConAdministracion => A::Administradores,
                    // Cada fabricante pone la actualización en un sitio.
                    SenalDispositivo::ParcheAntiguo => A::Ajustes,
                };
                let alternativa = match senal {
                    SenalDispositivo::IndiciosRoot | SenalDispositivo::ParcheAntiguo => {
                        A::Indicaciones
                    }
                    _ => A::Ajustes,
                };
                let como = Observada(IdSenal::Dispositivo(senal));
                (accion, alternativa, como, SiFalla::DarIndicaciones)
            }
        };
        FichaPaso {
            accion,
            alternativa,
            comprobacion,
            si_falla,
        }
    }
}

impl FichaPaso {
    /// Qué abrir después de tantas pantallas que no se pudieron abrir. Al agotarlas quedan las indicaciones por escrito, y
    /// el paso sigue pendiente.
    pub const fn abrir(&self, fallidas: usize) -> AccionSistema {
        match fallidas {
            0 => self.accion,
            1 => self.alternativa,
            _ => AccionSistema::Indicaciones,
        }
    }
}
