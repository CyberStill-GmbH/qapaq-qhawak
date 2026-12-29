//! Orden de los pasos cuando una historia reúne varias apps. Cada una conserva su caso: esto solo dice qué va antes.

use std::collections::{BTreeMap, BTreeSet};

use crate::catalogo::enumeracion;
use crate::{Caso, EstadoInstalador, Paquete, Paso, PasoConcreto, Progreso};

enumeracion! {
    /// Qué dijo la persona de una app sin avisos que instaló a otra.
    SobreElInstalador {
        LaReconoce => "la_reconoce", "La reconozco y la uso";
        NoLaReconoce => "no_la_reconoce", "No la reconozco, o no estoy segura o seguro";
    }
}

enumeracion! {
    /// Qué hay que decir de quien instaló a otra app del grupo.
    InstaladorDelGrupo {
        ConAviso => "con_aviso", "Tiene su propio aviso. Se desinstala antes, para que no vuelva a instalar la otra";
        PorReconocer => "por_reconocer", "Instaló o actualizó una app con un aviso. No significa que sea mala. ¿La reconoces?";
        Reconocida => "reconocida", "La reconoces. No hay que tocarla";
        NoReconocida => "no_reconocida", "No la reconoces. No la desinstales todavía: pide ayuda y quítale el permiso de instalar apps";
        YaNoEsta => "ya_no_esta", "Ya no está instalada. Eso no resuelve el aviso de la otra app";
        SinConfirmar => "sin_confirmar", "No se pudo confirmar si sigue instalada";
    }
}

/// Lo que se sabe de quien instaló a otra app del grupo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstaladorVisto {
    /// Si sigue en el teléfono.
    pub estado: EstadoInstalador,
    /// Hoy tiene un aviso, o su caso no terminó con ella fuera.
    pub con_aviso: bool,
    /// Puede instalar apps, o no se sabe.
    pub puede_instalar: bool,
}

/// Un paso sobre una app del grupo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasoDeApp {
    /// App.
    pub paquete: Paquete,
    /// Qué se hace con ella.
    pub paso: PasoConcreto,
}

/// Qué va antes en un grupo.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PlanDeGrupo {
    /// Apps sobre las que falta una respuesta. Hasta tenerla, no se retira nada de ellas.
    pub por_responder: BTreeSet<Paquete>,
    /// Pasos que protegen a la persona. Una sola vez para todas, y antes de tocar ninguna.
    pub comunes: Vec<Paso>,
    /// Lo que se hace con cada app, en orden.
    pub por_app: Vec<PasoDeApp>,
    /// Quienes instalaron a alguna del grupo.
    pub instaladores: BTreeMap<Paquete, InstaladorDelGrupo>,
    /// Instaladores con un aviso y sin un caso abierto. Hay que abrirlo antes de seguir: no basta con reconocerlos.
    pub sin_caso: BTreeSet<Paquete>,
}

impl PlanDeGrupo {
    /// `casos` son los del grupo. `instaladores`, quienes instalaron a alguna y si siguen en el teléfono, sin las tiendas ni
    /// lo que venía con él.
    pub fn nuevo(
        casos: &[&Caso],
        vistos: &BTreeMap<Paquete, InstaladorVisto>,
        respuestas: &BTreeMap<Paquete, SobreElInstalador>,
    ) -> Self {
        let abiertos: Vec<_> = (casos.iter().copied())
            .filter(|c| c.paso() != Paso::Cerrado)
            .collect();
        let con_caso: BTreeSet<_> = abiertos.iter().map(|c| &c.paquete).collect();
        let instaladores: BTreeMap<_, _> = (vistos.iter())
            .map(|(paquete, visto)| {
                let que = match (visto.estado, respuestas.get(paquete)) {
                    _ if visto.con_aviso || con_caso.contains(paquete) => {
                        InstaladorDelGrupo::ConAviso
                    }
                    (EstadoInstalador::Retirado, _) => InstaladorDelGrupo::YaNoEsta,
                    (EstadoInstalador::SinConfirmar, _) => InstaladorDelGrupo::SinConfirmar,
                    (EstadoInstalador::Presente, None) => InstaladorDelGrupo::PorReconocer,
                    (EstadoInstalador::Presente, Some(SobreElInstalador::LaReconoce)) => {
                        InstaladorDelGrupo::Reconocida
                    }
                    (EstadoInstalador::Presente, Some(SobreElInstalador::NoLaReconoce)) => {
                        InstaladorDelGrupo::NoReconocida
                    }
                };
                (paquete.clone(), que)
            })
            .collect();

        let mut comunes = Progreso::proteccion_de_varias(
            &abiertos.iter().map(|c| c.progreso()).collect::<Vec<_>>(),
        );
        let sin_reconocer = |que: &InstaladorDelGrupo| *que == InstaladorDelGrupo::NoReconocida;
        // La ayuda recibida consta en los casos del grupo: al no reconocerla, la app les aplica `NecesitaAyuda`.
        let con_ayuda = |c: &&Caso| c.progreso().hechos.contains(&Paso::PedirAyuda);
        if instaladores.values().any(sin_reconocer)
            && !comunes.contains(&Paso::PedirAyuda)
            && !abiertos.iter().any(con_ayuda)
        {
            comunes.push(Paso::PedirAyuda);
        }
        let otro_telefono = |c: &&Caso| c.paso() == Paso::UsarOtroTelefono;
        if abiertos.iter().any(otro_telefono) {
            comunes.push(Paso::UsarOtroTelefono);
        }

        let (por_responder, por_quitar): (Vec<_>, Vec<_>) = (abiertos.iter())
            .partition(|c| matches!(c.paso(), Paso::Reconocer | Paso::QuienLaPidio));
        let quedan = || {
            por_quitar
                .iter()
                .filter(|c: &&&Caso| !c.progreso().retirada)
        };
        let mut por_app = Vec::new();
        let mut anadir = |paquete: &Paquete, paso| {
            por_app.push(PasoDeApp {
                paquete: paquete.clone(),
                paso,
            });
        };
        for caso in quedan() {
            if !caso.progreso().hechos.contains(&Paso::QuitarAccesos) {
                for quitar in caso.accesos_por_quitar() {
                    anadir(&caso.paquete, PasoConcreto::Quitar(quitar.acceso));
                }
            }
        }
        for (paquete, _) in instaladores.iter().filter(|(p, que)| {
            sin_reconocer(que) && vistos.get(*p).is_none_or(|v| v.puede_instalar)
        }) {
            anadir(paquete, PasoConcreto::QuitarInstalacion);
        }
        // Quien instala sale antes, para que no vuelva a poner la otra.
        for que_instala in [true, false] {
            for caso in quedan() {
                if instaladores.contains_key(&caso.paquete) == que_instala {
                    let paso = if caso.progreso().del_sistema {
                        PasoConcreto::Desactivar
                    } else {
                        PasoConcreto::Desinstalar
                    };
                    anadir(&caso.paquete, paso);
                }
            }
        }
        let sin_caso = (instaladores.iter())
            .filter(|(p, que)| {
                **que == InstaladorDelGrupo::ConAviso
                    && !con_caso.contains(p)
                    && vistos
                        .get(*p)
                        .is_some_and(|v| v.estado != EstadoInstalador::Retirado)
            })
            .map(|(p, _)| p.clone())
            .collect();
        Self {
            por_responder: por_responder.iter().map(|c| c.paquete.clone()).collect(),
            comunes,
            por_app,
            instaladores,
            sin_caso,
        }
    }
}
