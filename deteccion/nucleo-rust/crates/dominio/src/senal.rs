//! Catálogo cerrado de señales. Una señal describe un hecho observado, nunca una conclusión.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use crate::catalogo::enumeracion;
use crate::lectura::{Lectura, Motivo, Valor};

enumeracion! {
    /// Accesos sensibles que una app puede declarar, tener concedidos o estar usando.
    Capacidad {
        Accesibilidad => "accesibilidad", "Servicio de accesibilidad";
        Superposicion => "superposicion", "Mostrarse sobre otras apps";
        Notificaciones => "notificaciones", "Leer las notificaciones";
        Sms => "sms", "Leer o recibir SMS";
        Administrador => "administrador", "Administrador del dispositivo";
        Ubicacion => "ubicacion", "Ubicación";
        Microfono => "microfono", "Micrófono";
        Camara => "camara", "Cámara";
        Llamadas => "llamadas", "Registro de llamadas";
        Contactos => "contactos", "Contactos";
        InstalarApps => "instalar_apps", "Instalar otras apps";
        UsoDeApps => "uso_de_apps", "Ver qué apps se usan";
        Vpn => "vpn", "Servicio de VPN";
    }
}

enumeracion! {
    /// Grado de acceso. No se deducen unos de otros.
    Nivel {
        Declarado => "declarado", "lo pide en su manifiesto";
        Concedido => "concedido", "lo tiene autorizado";
        Activo => "activo", "lo tiene en funcionamiento";
    }
}

enumeracion! {
    /// Otros hechos observables de una app.
    Rasgo {
        SinIconoVisible => "sin_icono_visible", "No muestra un icono para abrirla";
        AppDelSistema => "app_del_sistema", "Viene preinstalada con el sistema";
        GestionadaPorMdm => "gestionada_por_mdm", "La instaló la administración corporativa";
        EmulaTarjetaNfc => "emula_tarjeta_nfc", "Puede emular una tarjeta por NFC";
        ArranqueAutomatico => "arranque_automatico", "Pide iniciarse al encender el teléfono";
        ExentaDeBateria => "exenta_de_bateria", "Está exenta del ahorro de batería";
        ServicioEnPrimerPlano => "servicio_en_primer_plano", "Declara servicios que siguen activos";
        IniciadorDelSistema => "iniciador_del_sistema", "La app que la instaló viene preinstalada con el sistema";
        InstaladorFueraDePlay => "instalador_fuera_de_play", "No consta que venga de Google Play";
        OrigenPlay => "origen_play", "Consta como instalada desde Google Play";
        OrigenSinConfirmar => "origen_sin_confirmar", "Android no confirma quién la instaló";
        TiendaVerificada => "tienda_verificada", "La instaló la tienda del fabricante, verificada";
        CambioCertificado => "cambio_certificado", "Cambió el certificado que la firma";
        CambioPermisosDeclarados => "cambio_permisos_declarados", "Pide accesos sensibles que antes no pedía";
        CambioPermisosConcedidos => "cambio_permisos_concedidos", "Tiene accesos sensibles que antes no tenía";
        PagoPredeterminado => "pago_predeterminado", "Es la app elegida para pagar sin contacto";
        NombreParecido => "nombre_parecido", "Su nombre se parece al de una app protegida";
        IconoParecido => "icono_parecido", "Su icono se parece al de una app protegida";
        PaqueteDeProtegida => "paquete_de_protegida", "Usa el identificador de una app protegida, con otra firma";
    }
}

enumeracion! {
    /// Coincidencias con indicadores conocidos. Es un tipo de evidencia propio, que calcula el motor.
    Identidad {
        EspionajeConfirmado => "espionaje_confirmado", "Su paquete y su certificado son los de una app de espionaje conocida";
        SupervisionConfirmada => "supervision_confirmada", "Su paquete y su certificado son los de una app de supervisión conocida";
        DobleUsoConfirmado => "doble_uso_confirmado", "Su paquete y su certificado son los de una app conocida que puede compartir ubicación o actividad";
        SoloCertificado => "solo_certificado", "Su certificado es el de una app de espionaje conocida";
        SoloPaquete => "solo_paquete", "Su nombre de paquete es el de una app de espionaje conocida";
        SoloCertificadoDobleUso => "solo_certificado_doble_uso", "Su certificado es el de una app de doble uso conocida, pero su nombre de paquete no";
        FirmaDistintaNoEspia => "firma_distinta_no_espia", "Usa el nombre de paquete de una app de supervisión o de doble uso conocida, pero su firma no es la conocida";
        SoloPaqueteNoEspia => "solo_paquete_no_espia", "Su nombre de paquete es el de una app de supervisión o de doble uso conocida";
    }
}

enumeracion! {
    /// Hechos observables del dispositivo. La presencia es siempre el estado que interesa revisar.
    SenalDispositivo {
        DepuracionUsb => "depuracion_usb", "Depuración USB activada";
        DepuracionInalambrica => "depuracion_inalambrica", "Depuración inalámbrica activada";
        OpcionesDesarrollador => "opciones_desarrollador", "Opciones de desarrollador activadas";
        SinBloqueoPantalla => "sin_bloqueo_pantalla", "Sin PIN, patrón ni contraseña";
        VpnEnRedActiva => "vpn_en_red_activa", "La red activa pasa por una VPN";
        IndiciosRoot => "indicios_root", "Hay indicios de acceso root";
        CertificadosAnadidos => "certificados_anadidos", "Hay algún certificado raíz añadido";
        ConAdministracion => "con_administracion", "Alguien administra el teléfono o este perfil";
        ParcheAntiguo => "parche_antiguo", "Su parche de seguridad tiene más de un año";
    }
}

/// Qué describe una señal o una regla.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ambito {
    /// Una app instalada.
    App,
    /// El dispositivo.
    Dispositivo,
}

/// Identificador de señal. Su texto es `capacidad.nivel`, `app.rasgo`, `identidad.dato` o
/// `dispositivo.senal`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum IdSenal {
    /// Acceso sensible y su nivel.
    Capacidad(Capacidad, Nivel),
    /// Otro hecho de la app.
    Rasgo(Rasgo),
    /// Coincidencia con un indicador conocido.
    Identidad(Identidad),
    /// Hecho del dispositivo.
    Dispositivo(SenalDispositivo),
}

impl IdSenal {
    /// Recorre todas las señales del catálogo.
    pub fn todas() -> impl Iterator<Item = Self> {
        let capacidades = Capacidad::TODOS
            .iter()
            .flat_map(|&c| Nivel::TODOS.iter().map(move |&n| Self::Capacidad(c, n)));
        capacidades
            .chain(Rasgo::TODOS.iter().map(|&r| Self::Rasgo(r)))
            .chain(Identidad::TODOS.iter().map(|&i| Self::Identidad(i)))
            .chain(
                SenalDispositivo::TODOS
                    .iter()
                    .map(|&s| Self::Dispositivo(s)),
            )
    }

    /// Nombre estable.
    pub fn nombre(self) -> String {
        match self {
            Self::Capacidad(c, n) => format!("{}.{}", c.nombre(), n.nombre()),
            Self::Rasgo(r) => format!("app.{}", r.nombre()),
            Self::Identidad(i) => format!("identidad.{}", i.nombre()),
            Self::Dispositivo(s) => format!("dispositivo.{}", s.nombre()),
        }
    }

    /// Descripción en español.
    pub fn descripcion(self) -> String {
        match self {
            Self::Capacidad(c, n) => format!("{}: {}", c.descripcion(), n.descripcion()),
            Self::Rasgo(r) => r.descripcion().to_owned(),
            Self::Identidad(i) => i.descripcion().to_owned(),
            Self::Dispositivo(s) => s.descripcion().to_owned(),
        }
    }

    /// Busca por nombre exacto.
    pub fn desde_nombre(nombre: &str) -> Option<Self> {
        let (grupo, resto) = nombre.split_once('.')?;
        match grupo {
            "app" => Rasgo::desde_nombre(resto).map(Self::Rasgo),
            "identidad" => Identidad::desde_nombre(resto).map(Self::Identidad),
            "dispositivo" => SenalDispositivo::desde_nombre(resto).map(Self::Dispositivo),
            _ => Some(Self::Capacidad(
                Capacidad::desde_nombre(grupo)?,
                Nivel::desde_nombre(resto)?,
            )),
        }
    }

    /// Ámbito al que pertenece.
    pub const fn ambito(self) -> Ambito {
        match self {
            Self::Capacidad(..) | Self::Rasgo(_) | Self::Identidad(_) => Ambito::App,
            Self::Dispositivo(_) => Ambito::Dispositivo,
        }
    }

    /// El motor la calcula. Una observación que la incluya se rechaza.
    pub const fn es_derivada(self) -> bool {
        matches!(
            self,
            Self::Identidad(_)
                | Self::Dispositivo(SenalDispositivo::ParcheAntiguo)
                | Self::Rasgo(
                    Rasgo::InstaladorFueraDePlay
                        | Rasgo::OrigenPlay
                        | Rasgo::OrigenSinConfirmar
                        | Rasgo::TiendaVerificada
                        | Rasgo::CambioCertificado
                        | Rasgo::CambioPermisosDeclarados
                        | Rasgo::CambioPermisosConcedidos
                        | Rasgo::PagoPredeterminado
                        | Rasgo::NombreParecido
                        | Rasgo::IconoParecido
                        | Rasgo::PaqueteDeProtegida
                )
        )
    }

    /// Acceso sensible al que se refiere, si es de ese tipo.
    pub const fn capacidad(self) -> Option<Capacidad> {
        match self {
            Self::Capacidad(capacidad, _) => Some(capacidad),
            Self::Rasgo(_) | Self::Identidad(_) | Self::Dispositivo(_) => None,
        }
    }
}

/// Valores de las señales. Una señal que falta se lee como no comprobable.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Senales(BTreeMap<IdSenal, Valor>);

impl Senales {
    /// Añade una señal. Devuelve `false`, sin cambiar nada, si ya estaba.
    #[must_use]
    pub fn agregar(&mut self, id: IdSenal, valor: Valor) -> bool {
        match self.0.entry(id) {
            Entry::Vacant(hueco) => {
                hueco.insert(valor);
                true
            }
            Entry::Occupied(_) => false,
        }
    }

    /// Fija una señal calculada por el motor.
    pub fn fijar(&mut self, id: IdSenal, valor: Valor) {
        self.0.insert(id, valor);
    }

    /// Valor de la señal.
    pub fn valor(&self, id: IdSenal) -> Valor {
        self.0
            .get(&id)
            .copied()
            .unwrap_or(Lectura::NoComprobable(Motivo::NoInformada))
    }

    /// Señales incluidas, en orden estable.
    pub fn iter(&self) -> impl Iterator<Item = (IdSenal, Valor)> + '_ {
        self.0.iter().map(|(&id, &valor)| (id, valor))
    }
}

#[cfg(test)]
mod tests {
    use super::{IdSenal, Senales};
    use crate::{Lectura, Motivo};
    use std::collections::BTreeSet;

    #[test]
    fn cada_nombre_es_unico_y_recuperable() {
        let nombres: BTreeSet<_> = IdSenal::todas().map(IdSenal::nombre).collect();
        assert_eq!(nombres.len(), IdSenal::todas().count());
        for id in IdSenal::todas() {
            assert_eq!(IdSenal::desde_nombre(&id.nombre()), Some(id));
        }
        for malo in [
            "",
            "app",
            "app.",
            "sms",
            "sms.Activo",
            "app.sms.activo",
            "otra.activo",
        ] {
            assert_eq!(IdSenal::desde_nombre(malo), None, "{malo}");
        }
    }

    #[test]
    fn una_senal_que_falta_no_es_ausente() {
        for id in IdSenal::todas() {
            assert_eq!(
                Senales::default().valor(id),
                Lectura::NoComprobable(Motivo::NoInformada)
            );
        }
    }
}
