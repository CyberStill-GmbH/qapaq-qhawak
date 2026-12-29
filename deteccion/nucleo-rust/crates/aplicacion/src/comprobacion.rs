//! Comprueba qué quedó después de retirar una app. No guarda nada.

use std::collections::{BTreeMap, BTreeSet};

use dominio::{
    AvisoComprobacion, Capacidad, Caso, Comprobacion, Falta, HuellaSha256, IdSenal, Iniciadores,
    Lectura, ObservacionApp, ObservacionRetirada, Origen, Paquete, Paso, Rasgo, Resto, TipoResto,
};

use crate::casos::RevisionRapida;
use crate::puertos::CatalogoIndicadores;

/// Quién consta como instalador o actualizador de una app, hoy y antes.
fn quienes<'a>(
    app: &'a ObservacionApp,
    recordados: Option<&'a Iniciadores>,
) -> BTreeSet<&'a Paquete> {
    let hoy = [app.instalador.dato(), app.iniciador.dato()];
    (hoy.into_iter().flatten())
        .chain(de_antes(recordados))
        .collect()
}

fn de_antes(recordados: Option<&Iniciadores>) -> impl Iterator<Item = &Paquete> {
    recordados
        .into_iter()
        .flat_map(|i| std::iter::once(&i.primero).chain(&i.ultimo))
        .map(|i| &i.paquete)
}

fn del_sistema(app: &ObservacionApp) -> Lectura<()> {
    app.senales.valor(IdSenal::Rasgo(Rasgo::AppDelSistema))
}

impl RevisionRapida {
    /// Compara el caso con esta revisión, que tiene que ser de todas las apps y posterior a la desinstalación.
    pub fn comprobar_retirada(
        &self,
        caso: &Caso,
        retirada: &ObservacionRetirada,
        indicadores: &impl CatalogoIndicadores,
    ) -> Comprobacion {
        let paquete = &caso.paquete;
        let ella = self.observadas().find(|a| a.paquete == *paquete);
        let listada = |p: &Paquete| self.inventario().is_some_and(|i| i.contains(p));
        let en_la_lista = ella.is_some() || listada(paquete);

        let mut faltan = BTreeSet::new();
        let mut falta = |si: bool, que| {
            if si {
                faltan.insert(que);
            }
        };
        // Sin hora de la revisión no se sabe si fue después.
        let esperaba = retirada.dialogo.is_none() && en_la_lista && caso.paso() == Paso::Comprobar;
        let antes =
            (retirada.dialogo).is_some_and(|d| self.informe().instante.is_none_or(|i| i < d));
        falta(antes || esperaba, Falta::RevisionAnterior);
        falta(self.inventario().is_none(), Falta::ListaIncompleta);
        falta(
            retirada.con_accesos != Lectura::Ausente,
            Falta::AccesosVivos,
        );
        falta(
            retirada.con_dueno != Lectura::Ausente,
            Falta::Administracion,
        );
        let sistema = caso.progreso().del_sistema || caso.progreso().sistema_sin_saber;
        falta(sistema && !en_la_lista, Falta::DelSistema);
        falta(
            matches!(retirada.archivada, Lectura::NoComprobable(_)),
            Falta::Archivada,
        );

        let suyos: BTreeSet<&HuellaSha256> = (caso.visto().certificados.iter().flatten())
            .chain(&caso.visto().anteriores)
            .filter(|h| !indicadores.es_certificado_publico(h))
            .collect();
        falta(suyos.is_empty(), Falta::SuFirma);
        let leidas: BTreeSet<_> = self.observadas().map(|a| &a.paquete).collect();
        let sin_leer = (self.inventario().into_iter().flatten()).any(|p| !leidas.contains(p));
        falta(sin_leer, Falta::AppsSinLeer);

        let podia = caso.visto().permisos.get(&Capacidad::InstalarApps);
        let podia_instalar =
            caso.visto().pudo_instalar || podia.and_then(|p| p.declarado) != Some(false);
        // Quién la trajo: lo que se recordaba hasta esta revisión, o lo que se guardó como evidencia.
        let registro = self.retirada(paquete);
        let la_trajo: BTreeSet<&Paquete> = de_antes(registro.and_then(|r| r.iniciadores.as_ref()))
            .chain(registro.and_then(|r| r.instalador.as_ref()))
            .chain(caso.evidencia().and_then(|e| e.instalador.as_ref()))
            .filter(|p| *p != paquete)
            .collect();

        let informes: BTreeMap<_, _> = (self.informe().apps.iter())
            .map(|a| (&a.paquete, a))
            .collect();
        let sistemas: BTreeSet<_> = (self.observadas())
            .filter(|a| del_sistema(a) == Lectura::Presente(()))
            .map(|a| &a.paquete)
            .collect();
        let mut avisos = BTreeSet::new();
        let mut restos = Vec::new();
        if retirada.archivada == Lectura::Presente(()) && !en_la_lista {
            restos.push(Resto {
                paquete: paquete.clone(),
                tipos: [TipoResto::Archivada].into(),
                con_aviso: false,
                del_sistema: false,
            });
        }
        for app in self.observadas().filter(|a| a.paquete != *paquete) {
            let sistema = del_sistema(app);
            let recordados =
                (self.base().apps.get(&app.paquete)).and_then(|r| r.iniciadores.as_ref());
            let quienes = quienes(app, recordados);
            let informe = informes.get(&app.paquete);
            let mut tipos = BTreeSet::new();
            if quienes.contains(paquete) {
                tipos.insert(TipoResto::LaInstalo);
            }
            // Una tienda, o el propio Android, trae tantas apps que no dice nada.
            if la_trajo.contains(&app.paquete) && sistema != Lectura::Presente(()) {
                tipos.insert(TipoResto::LaTrajo);
            }
            match &app.certificados_sha256 {
                Lectura::Presente(certificados)
                    if certificados.iter().any(|c| suyos.contains(c)) =>
                {
                    tipos.insert(TipoResto::MismaFirma);
                }
                Lectura::Presente(_) => {}
                _ if sistema != Lectura::Presente(()) => {
                    faltan.insert(Falta::FirmasDeOtras);
                }
                _ => {}
            }
            if sistema != Lectura::Presente(()) && podia_instalar && tipos.is_empty() {
                let sin_nombrarla = |q: &&Paquete| **q == app.paquete || sistemas.contains(*q);
                if quienes.is_empty() {
                    faltan.insert(Falta::QuienInstalo);
                } else if informe.is_none_or(|a| a.origen != Origen::Play)
                    && quienes.iter().all(sin_nombrarla)
                {
                    // Pudo pedírselo al instalador de Android, y entonces consta Android. O la otra ya se actualizó sola.
                    avisos.insert(AvisoComprobacion::PudoInstalarOtras);
                }
            }
            if !tipos.is_empty() {
                restos.push(Resto {
                    paquete: app.paquete.clone(),
                    tipos,
                    con_aviso: informe.is_some_and(|a| !a.resultado.hallazgos.is_empty()),
                    del_sistema: sistema == Lectura::Presente(()),
                });
            }
        }
        restos.sort_by(|a, b| a.paquete.cmp(&b.paquete));

        if retirada.otro_perfil != Lectura::Ausente {
            avisos.insert(AvisoComprobacion::OtroPerfil);
        }
        if la_trajo.is_empty() && !en_la_lista {
            faltan.insert(Falta::QuienLaTrajo);
        }
        let otra = |a: &ObservacionApp| {
            let hoy = a.certificados_sha256.dato();
            caso.visto().certificados.is_some()
                && hoy.is_some()
                && hoy != caso.visto().certificados.as_ref()
        };
        if ella.is_some_and(otra) {
            faltan.insert(Falta::OtraFirma);
        }
        let apagada = |a: &ObservacionApp| {
            a.instalacion.habilitada == Lectura::Presente(false)
                && del_sistema(a) == Lectura::Presente(())
        };
        Comprobacion {
            paquete: paquete.clone(),
            en_la_lista,
            desactivada: ella.is_some_and(apagada),
            restos,
            faltan,
            avisos,
        }
    }
}
