//! Cómo está el teléfono. Describe: no es una alarma ni un puntaje.

use crate::{IdSenal, Lectura, SenalDispositivo, Senales, Valor};

/// Un dato del teléfono, explicado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DatoDelTelefono {
    /// Cuál.
    pub dato: SenalDispositivo,
    /// Cómo está.
    pub valor: Valor,
}

/// Todos los datos, siempre en el mismo orden, también los que no se pudieron leer.
pub fn estado_del_telefono(senales: &Senales) -> Vec<DatoDelTelefono> {
    (SenalDispositivo::TODOS.iter())
        .map(|&dato| DatoDelTelefono {
            dato,
            valor: senales.valor(IdSenal::Dispositivo(dato)),
        })
        .collect()
}

impl DatoDelTelefono {
    /// Cómo está, en una frase.
    pub const fn frase(&self) -> &'static str {
        use SenalDispositivo as D;
        let [si, no, no_se] = match self.dato {
            D::DepuracionUsb => [
                "La depuración por USB está activada",
                "La depuración por USB está desactivada",
                "No se pudo saber si la depuración por USB está activada",
            ],
            D::DepuracionInalambrica => [
                "La depuración inalámbrica está activada",
                "La depuración inalámbrica está desactivada",
                "No se pudo saber si la depuración inalámbrica está activada",
            ],
            D::OpcionesDesarrollador => [
                "Las opciones de desarrollador están activadas",
                "Las opciones de desarrollador están desactivadas",
                "No se pudo saber si las opciones de desarrollador están activadas",
            ],
            D::SinBloqueoPantalla => [
                "No tiene PIN, patrón ni contraseña",
                "Tiene bloqueo de pantalla",
                "No se pudo saber si tiene bloqueo de pantalla",
            ],
            D::VpnEnRedActiva => [
                "La conexión pasa por una VPN",
                "La conexión no pasa por una VPN",
                "No se pudo saber si la conexión pasa por una VPN",
            ],
            // Sin indicios no se puede decir que no lo tenga: quien lo oculta también sale así.
            D::IndiciosRoot => [
                "Hay indicios de acceso root",
                "No se puede saber si tiene acceso root",
                "No se puede saber si tiene acceso root",
            ],
            D::CertificadosAnadidos => [
                "Hay algún certificado raíz añadido",
                "No hay certificados raíz añadidos en este perfil",
                "No se pudo saber si hay certificados raíz añadidos",
            ],
            D::ConAdministracion => [
                "Alguien administra el teléfono o este perfil",
                "No consta que alguien administre este perfil",
                "No se pudo saber si alguien administra el teléfono",
            ],
            D::ParcheAntiguo => [
                "Su parche de seguridad tiene más de un año",
                "Su parche de seguridad tiene menos de un año",
                "No se pudo saber la antigüedad de su parche de seguridad",
            ],
        };
        match self.valor {
            Lectura::Presente(()) => si,
            Lectura::Ausente => no,
            Lectura::NoComprobable(_) => no_se,
        }
    }

    /// Por qué importa.
    pub const fn por_que(&self) -> &'static str {
        use SenalDispositivo as D;
        match self.dato {
            D::DepuracionUsb => {
                "Desde un computador conectado se pueden instalar apps y leer datos, si el teléfono lo autoriza"
            }
            D::DepuracionInalambrica => {
                "Desde la misma red wifi se pueden instalar apps, si el teléfono lo autoriza"
            }
            D::OpcionesDesarrollador => {
                "Por sí solas no cambian nada. Permiten activar la depuración"
            }
            D::SinBloqueoPantalla => "Quien tenga el teléfono en la mano puede usarlo entero",
            D::VpnEnRedActiva => {
                "Quien da el servicio puede ver a qué sitios se conecta el teléfono"
            }
            D::IndiciosRoot => {
                "Una app con ese acceso puede leer y cambiar casi todo, también lo que Qhawak ve"
            }
            D::CertificadosAnadidos => {
                "Quien lo creó podría leer parte de la conexión, sobre todo en el navegador. Muchas apps no confían en él"
            }
            D::ConAdministracion => "Quien administra puede instalar, ocultar y bloquear apps",
            D::ParcheAntiguo => "Puede tener fallos ya corregidos en versiones más nuevas",
        }
    }

    /// Cuándo es normal.
    pub const fn cuando_es_normal(&self) -> &'static str {
        use SenalDispositivo as D;
        match self.dato {
            D::DepuracionUsb | D::DepuracionInalambrica | D::OpcionesDesarrollador => {
                "Si programas, o si la activó quien repara o administra el teléfono"
            }
            // Sin recomendar que se ponga: quien vigila a esa persona lo notaría.
            D::SinBloqueoPantalla => "Si prefieres no usarlo. Es una decisión tuya",
            D::VpnEnRedActiva => "Si la pusiste tú o la usa tu trabajo",
            D::IndiciosRoot => "Si modificaste el teléfono a propósito",
            D::CertificadosAnadidos => {
                "Si lo puso tu trabajo, tu centro de estudios o un bloqueador de anuncios"
            }
            D::ConAdministracion => {
                "En un teléfono o un perfil de trabajo, y con algunos controles parentales"
            }
            D::ParcheAntiguo => {
                "Muchos teléfonos dejan de recibir parches a los pocos años. No significa que estén atacados"
            }
        }
    }
}

/// Lo que hay que decir antes de cambiar un ajuste.
pub const AVISO_AL_CAMBIAR: &str = "Si alguien te vigila, puede notar que cambiaste este ajuste. Si temes por tu \
seguridad, primero pide ayuda a Seguridad desde otro teléfono";

/// Se añade si alguien administra el teléfono, o no se sabe.
pub const PUEDE_SER_DEL_TRABAJO: &str = "Si es un teléfono del trabajo, varios de estos ajustes pueden ser de la \
empresa. Pregunta antes de cambiarlos";
