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
        Administracion => "administracion", "Este teléfono puede estar administrado, y quien lo administra puede ocultar apps. En un teléfono del trabajo siempre sale esto: no significa que haya algo malo";
        OtraFirma => "otra_firma", "Hay una app con el mismo nombre, pero hecha por otro autor. Puede ser la original. Comprueba que la instalaste tú desde la tienda oficial";
        DelSistema => "del_sistema", "Pudo venir con el teléfono, y entonces seguiría ahí, desactivada";
        Archivada => "archivada", "No se sabe si Android guardó sus datos para restaurarla";
        SuFirma => "su_firma", "No se pudo buscar otras apps del mismo autor";
        FirmasDeOtras => "firmas_de_otras", "De alguna app no se pudo saber el autor";
        AppsSinLeer => "apps_sin_leer", "Alguna app no se pudo revisar";
        QuienLaTrajo => "quien_la_trajo", "No consta qué app la instaló, y podría seguir aquí. Si la que quitaste vuelve a aparecer, pide ayuda a Seguridad desde otro teléfono";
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
                | Self::OtraFirma
                | Self::DelSistema
        )
    }
}

enumeracion! {
    /// Lo que conviene decir aunque no cambie el resultado.
    AvisoComprobacion {
        OtroPerfil => "otro_perfil", "Solo se miró este perfil. Si usas otro, como el de trabajo, búscala también ahí";
        PudoInstalarOtras => "pudo_instalar_otras", "Pudo instalar otras apps sin que quede constancia. Mira si hay alguna que no reconozcas";
    }
}

enumeracion! {
    /// Por qué una app es un resto.
    TipoResto {
        Archivada => "archivada", "Android la archivó: quedan sus datos y se puede restaurar. Termina de borrarla en Ajustes";
        LaInstalo => "la_instalo", "La instaló o actualizó la app que quitaste";
        LaTrajo => "la_trajo", "Instaló o actualizó la app que quitaste, y podría volver a hacerlo";
        MismaFirma => "misma_firma", "Es del mismo autor que la app que quitaste. Puede ser de la misma empresa";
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
    /// Venía con el teléfono y está desactivada, que es lo que se pedía. Hay que dar `ConstaDesactivada` a la máquina.
    pub desactivada: bool,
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
            // Una revisión de antes de desinstalarla no dice nada de ahora, y otra app con el mismo nombre no es ella.
            let no_es = [Falta::RevisionAnterior, Falta::OtraFirma];
            if no_es.iter().any(|f| self.faltan.contains(f)) {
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
            ResultadoRetirada::SiguePresente if self.desactivada => {
                Lectura::NoComprobable(Motivo::RestringidoPorSistema)
            }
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
            (ResultadoRetirada::SiguePresente, _) if self.desactivada => {
                "Sigue en el teléfono, desactivada. Venía con él y no se puede desinstalar"
            }
            (ResultadoRetirada::NoComprobable, Lectura::Ausente) => {
                "La app de este aviso ya no está, pero no se pudo comprobar si dejó algo"
            }
            (ResultadoRetirada::NoComprobable, _) if self.faltan.contains(&Falta::OtraFirma) => {
                "La app de este aviso ya no parece estar. Hay otra con el mismo nombre y de otro autor"
            }
            (ResultadoRetirada::NoComprobable, _) => "No se pudo comprobar si la app sigue",
            (otro, _) => otro.descripcion(),
        }
    }
}
