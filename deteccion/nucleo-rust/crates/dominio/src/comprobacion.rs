//! Qué queda después de retirar una app. Se refiere a su aviso, nunca a todo el teléfono.

use std::collections::BTreeSet;

use crate::catalogo::enumeracion;
use crate::{Instante, Lectura, Motivo, Paquete, Valor};

/// Lo que Android dice de la app retirada, aparte de la lista de apps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObservacionRetirada {
    /// Android guardó sus datos y quitó su código. Ausente antes de Android 15, donde no existe.
    pub archivada: Valor,
    /// Algún acceso de accesibilidad, notificaciones o administración sigue a su nombre.
    pub con_accesos: Valor,
    /// El teléfono, o este perfil, tiene quien lo administra y puede ocultar apps.
    pub con_dueno: Valor,
    /// Hay otro perfil, que no se puede mirar.
    pub otro_perfil: Valor,
    /// Cuándo se cerró el diálogo de desinstalar. `None` si no se sabe, o si no hubo.
    pub dialogo: Option<Instante>,
}

enumeracion! {
    /// Resultado de la comprobación.
    ResultadoRetirada {
        Resuelto => "resuelto", "La app de este aviso ya no está, y no se encontró nada relacionado con ella. Esto no dice nada de las demás apps";
        ConRestos => "resuelto_con_restos", "La app de este aviso ya no está, pero quedan cosas relacionadas con ella. Revísalas";
        SiguePresente => "sigue_presente", "Sigue instalada";
        NoComprobable => "no_se_pudo_comprobar", "No se pudo comprobar todo";
    }
}

enumeracion! {
    /// Dato que faltó. Los que impiden saber si la app sigue van primero.
    Falta {
        RevisionAnterior => "revision_anterior", "La revisión es anterior a la desinstalación. Hay que hacer otra";
        ListaIncompleta => "lista_incompleta", "Android no dio la lista completa de apps";
        AccesosVivos => "accesos_vivos", "Ya no sale en la lista, pero algún permiso puede seguir a su nombre. Algo no cuadra";
        Administracion => "administracion", "Este teléfono puede tener quien lo administre, y podría ocultar apps";
        DelSistema => "del_sistema", "Venía con el teléfono y puede seguir ahí, desactivada";
        Archivada => "archivada", "No se sabe si quedó archivada";
        SuFirma => "su_firma", "No se conoce su firma, o la usa mucha gente, y no se pudo buscar otras apps del mismo autor";
        FirmasDeOtras => "firmas_de_otras", "Alguna app no dejó leer su firma";
        AppsSinLeer => "apps_sin_leer", "Alguna app no se pudo revisar";
        QuienInstalo => "quien_instalo", "De alguna app no se sabe quién la instaló, y la que quitaste podía instalar otras";
    }
}

impl Falta {
    /// Impide saber si la app sigue. Con las demás, la app ya no está, pero no se pudo buscar todo.
    pub const fn sobre_la_app(self) -> bool {
        matches!(
            self,
            Self::RevisionAnterior
                | Self::ListaIncompleta
                | Self::AccesosVivos
                | Self::Administracion
                | Self::DelSistema
        )
    }
}

enumeracion! {
    /// Lo que conviene decir aunque no cambie el resultado.
    AvisoComprobacion {
        OtroPerfil => "otro_perfil", "Solo se miró este perfil. Si usas otro, como el de trabajo, búscala también ahí";
        PudoInstalarOtras => "pudo_instalar_otras", "Pudo instalar otras apps sin que quede constancia. Mira si hay alguna que no reconozcas";
        QuienLaTrajo => "quien_la_trajo", "No se sabe qué app la instaló. Si vuelve a aparecer, pide ayuda a Seguridad desde otro teléfono";
        OtraFirma => "otra_firma", "Hay una app con el mismo nombre interno y otra firma. Puede ser la original, o una copia";
    }
}

enumeracion! {
    /// Por qué una app es un resto.
    TipoResto {
        Archivada => "archivada", "Está archivada: quedan sus datos y se puede restaurar. Termina de borrarla en Ajustes";
        LaInstalo => "la_instalo", "La instaló o actualizó la app que quitaste";
        LaTrajo => "la_trajo", "Instaló o actualizó la app que quitaste, y podría volver a hacerlo";
        MismaFirma => "misma_firma", "Tiene la misma firma que la app que quitaste. Puede ser de la misma empresa";
    }
}

/// Algo que quedó. No es un hallazgo ni significa que sea malo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resto {
    /// App. La propia retirada, si quedó archivada.
    pub paquete: Paquete,
    /// Por qué.
    pub tipos: BTreeSet<TipoResto>,
    /// Tiene su propio aviso.
    pub con_aviso: bool,
    /// Venía con el teléfono.
    pub del_sistema: bool,
}

impl Resto {
    /// Qué hacer con él.
    pub fn que_hacer(&self) -> &'static str {
        if self.tipos.contains(&TipoResto::Archivada) {
            "Termina de borrarla desde su ficha en Ajustes."
        } else if self.con_aviso {
            "Tiene su propio aviso. Sigue sus pasos."
        } else if self.del_sistema {
            "Venía con el teléfono. No significa que sea mala y no hace falta tocarla."
        } else {
            "No significa que sea mala. ¿La reconoces? Si no, déjala como está y pide ayuda a Seguridad desde otro teléfono."
        }
    }
}

/// Resultado, con lo que se encontró y lo que faltó.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comprobacion {
    /// App retirada.
    pub paquete: Paquete,
    /// Está en la lista de apps.
    pub en_la_lista: bool,
    /// Restos, ordenados por paquete.
    pub restos: Vec<Resto>,
    /// Lo que faltó.
    pub faltan: BTreeSet<Falta>,
    /// Lo que hay que decir de todos modos.
    pub avisos: BTreeSet<AvisoComprobacion>,
}

impl Comprobacion {
    /// Se calcula: a «resuelto» solo se llega si no falta nada.
    pub fn resultado(&self) -> ResultadoRetirada {
        if self.en_la_lista {
            // Una revisión hecha antes de desinstalarla no dice nada de ahora.
            if self.faltan.contains(&Falta::RevisionAnterior) {
                ResultadoRetirada::NoComprobable
            } else {
                ResultadoRetirada::SiguePresente
            }
        } else if !self.faltan.is_empty() {
            ResultadoRetirada::NoComprobable
        } else if self.restos.is_empty() {
            ResultadoRetirada::Resuelto
        } else {
            ResultadoRetirada::ConRestos
        }
    }

    /// Lo que recibe la máquina de respuesta: si sigue instalada. Que falte buscar restos no la detiene.
    pub fn presencia(&self) -> Valor {
        match self.resultado() {
            ResultadoRetirada::SiguePresente => Lectura::Presente(()),
            _ if self.faltan.iter().any(|f| f.sobre_la_app()) => {
                Lectura::NoComprobable(Motivo::RestringidoPorSistema)
            }
            _ => Lectura::Ausente,
        }
    }

    /// Frase que resume el resultado. No es lo mismo no saber si sigue que no haber podido buscar todo.
    pub fn texto(&self) -> &'static str {
        match (self.resultado(), self.presencia()) {
            (ResultadoRetirada::NoComprobable, Lectura::Ausente) => {
                "La app de este aviso ya no está, pero no se pudo comprobar si dejó algo"
            }
            (ResultadoRetirada::NoComprobable, _) => "No se pudo comprobar si la app sigue",
            (otro, _) => otro.descripcion(),
        }
    }
}
