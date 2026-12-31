//! Reconoce cadenas de ataque y agrupa los hallazgos que cuentan lo mismo. No crea, cambia ni quita ninguno.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use aplicacion::AppCorrelada;
use dominio::{
    AccesoVisto, Acompanante, Cadena, CadenaReconocida, Capacidad, CapacidadReal, ClaseInstalador,
    ContextoDeCadena, Cronologia, EstadoCadena, EstadoEtapa, EstadoInstalador, EtapaCadena, Grupo,
    Hecho, Hipotesis, Historias, IdCadena, IdSenal, Instante, Intervalo, Lectura, Miembro, Motivo,
    Nivel, NivelReal, Nota, Orden, Origen, OrigenVisto, Paquete, PasoGuia, Pista, Portadora, Rasgo,
    SenalDispositivo, Valor,
};

use crate::{Instalacion, Revision, con_hallazgos};

const SI: Valor = Lectura::Presente(());

/// Consta como instalador de lo que se instala con un computador o por la red.
const INSTALADOR_ADB: &str = "com.android.shell";

/// La única en la que importa que cualquiera pueda usar el teléfono.
const VIGILANTE_OCULTA: &str = "CAD-03";

pub(crate) fn historias(revision: &Revision<'_>) -> Option<Historias> {
    let cadenas = revision.entrada.cadenas;
    if cadenas.is_empty() {
        return None;
    }
    let mut salida = Historias {
        reloj_no_fiable: revision.entrada.momento.retrocede(),
        ..Historias::default()
    };
    let mut reconocidas = Vec::new();
    for (&paquete, app) in revision.apps.iter().filter(|(_, a)| con_hallazgos(a)) {
        let mirada = Mirada::nueva(revision, app);
        salida.reloj_no_fiable |= mirada.tiempos.reloj_no_fiable;
        let mut faltan = BTreeSet::new();
        for cadena in cadenas {
            match mirada.reconocer(cadena) {
                Reconocimiento::Si(vista) => reconocidas.push(vista),
                Reconocimiento::No => {}
                Reconocimiento::SinSaber(pistas) => faltan.extend(pistas),
            }
        }
        if !faltan.is_empty() {
            salida.notas.push(Nota {
                paquete: paquete.clone(),
                faltan,
            });
        }
    }
    salida.grupos = agrupar(revision, reconocidas);
    Some(salida)
}

enum Reconocimiento {
    Si(CadenaReconocida),
    No,
    SinSaber(BTreeSet<Pista>),
}

/// Una app con hallazgos y lo que se sabe de quien la trajo.
struct Mirada<'a> {
    revision: &'a Revision<'a>,
    app: &'a AppCorrelada<'a>,
    cronologia: Option<&'a Cronologia>,
    portadora: Option<&'a Instalacion>,
    tiempos: Tiempos,
}

impl<'a> Mirada<'a> {
    fn nueva(revision: &'a Revision<'a>, app: &'a AppCorrelada<'a>) -> Self {
        let paquete = &app.observacion.paquete;
        let registro = revision.entrada.linea_base.apps.get(paquete);
        let cronologia = registro.map(|r| &r.cronologia);
        let instaladores = revision.instalaciones.get(paquete).into_iter().flatten();
        Self {
            revision,
            app,
            cronologia,
            // El primero que se vio: quien solo la actualizó después no es el origen.
            portadora: instaladores
                .into_iter()
                .find(|i| i.clase == ClaseInstalador::OtraApp),
            tiempos: Tiempos::nuevos(revision, app, cronologia),
        }
    }

    fn reconocer(&self, cadena: &Cadena) -> Reconocimiento {
        let orden: Vec<_> = (cadena.orden.iter())
            .map(|&(a, b)| (a, b, self.tiempos.orden(a, b)))
            .collect();
        if orden.iter().any(|(_, _, o)| *o == Orden::Contrario) {
            return Reconocimiento::No;
        }
        let etapas: BTreeMap<_, _> = (cadena.etapas.iter())
            .map(|e| (e.etapa, self.etapa(e)))
            .collect();
        let obligatorias = || {
            (cadena.etapas.iter()).filter_map(|e| etapas.get(&e.etapa).filter(|_| e.obligatoria))
        };
        if obligatorias().any(|e| matches!(e, EstadoEtapa::NoVista(_) | EstadoEtapa::NoObservable))
        {
            return Reconocimiento::No;
        }
        let dudas: BTreeSet<_> = obligatorias()
            .filter_map(|e| match e {
                EstadoEtapa::NoComprobable(pistas) => Some(pistas),
                _ => None,
            })
            .flatten()
            .collect();
        if !dudas.is_empty() {
            // Que no hubiera una revisión anterior no es una lectura que fallara.
            let falta = |m| matches!(m, Motivo::PrimeraRevision | Motivo::RegistroAusente);
            let faltan = dudas.into_iter().filter(|(_, m)| !falta(*m));
            return Reconocimiento::SinSaber(faltan.map(|(p, _)| p.clone()).collect());
        }
        let vista = |e: &EstadoEtapa| {
            matches!(e, EstadoEtapa::Observada { .. } | EstadoEtapa::NoObservable)
        };
        let trata_de_quien_instalo = (cadena.etapas.iter())
            .flat_map(|e| e.exige.iter().flatten())
            .any(|p| *p == Pista::TraidaPorOtraApp);
        Reconocimiento::Si(CadenaReconocida {
            id: cadena.id.clone(),
            version: cadena.version,
            experimental: cadena.experimental,
            paquete: self.app.observacion.paquete.clone(),
            portadora: (self.portadora.filter(|_| trata_de_quien_instalo))
                .map(|i| self.describir_portadora(i)),
            estado: if etapas.values().all(vista) {
                EstadoCadena::Completa
            } else {
                EstadoCadena::Incompleta
            },
            etapas,
            orden,
            limpia_entre_medias: self.limpia_entre_medias(),
            contexto: self.contexto(&cadena.id),
        })
    }

    /// Lo del teléfono que tiene que ver con esta cadena. Tabla cerrada: ver S08.
    fn contexto(&self, cadena: &IdCadena) -> Vec<ContextoDeCadena> {
        let esta = |dato| {
            let valor =
                (self.revision.entrada.dispositivo).map(|s| s.valor(IdSenal::Dispositivo(dato)));
            valor == Some(SI)
        };
        let o = self.app.observacion;
        let por_adb = [&o.iniciador, &o.instalador]
            .into_iter()
            .any(|q| q.dato().is_some_and(|p| p.texto() == INSTALADOR_ADB));
        let depura =
            esta(SenalDispositivo::DepuracionUsb) || esta(SenalDispositivo::DepuracionInalambrica);
        let mut contexto = Vec::new();
        if por_adb && depura {
            contexto.push(ContextoDeCadena::DepuracionActivada);
        }
        if cadena.texto() == VIGILANTE_OCULTA && esta(SenalDispositivo::SinBloqueoPantalla) {
            contexto.push(ContextoDeCadena::SinBloqueo);
        }
        contexto
    }

    /// Hubo una revisión sin avisos después del cambio de versión: la actualización puede no tener nada que ver.
    fn limpia_entre_medias(&self) -> bool {
        self.cronologia.is_some_and(|c| {
            let cambio = c.version.and_then(|v| v.no_despues);
            cambio.is_some() && cambio < c.sin_avisos.as_ref().map(|s| s.revision)
        })
    }

    fn describir_portadora(&self, i: &Instalacion) -> Portadora {
        let fechas = &self.app.observacion.instalacion;
        Portadora {
            paquete: i.paquete.clone(),
            visto: i.fecha,
            presente: match i.estado {
                EstadoInstalador::Presente => Some(true),
                EstadoInstalador::Retirado => Some(false),
                EstadoInstalador::SinConfirmar => None,
            },
            // Sin ninguna actualización, quien consta solo puede ser quien la instaló, salvo que se viera antes de
            // que la persona la quitara y la volviera a instalar.
            la_instalo: fechas.instalada == fechas.actualizada
                && (fechas.instalada.dato())
                    .is_some_and(|hora| Some(*hora) <= Intervalo::del_dia(i.fecha).no_despues),
        }
    }

    fn etapa(&self, etapa: &EtapaCadena) -> EstadoEtapa {
        if etapa.exige.is_empty() {
            return EstadoEtapa::NoObservable;
        }
        let mut pistas = BTreeSet::new();
        let mut dudas = BTreeSet::new();
        let mut falta = None;
        for grupo in &etapa.exige {
            let mut cumple = false;
            let mut grupo_dudas = Vec::new();
            for pista in grupo {
                match self.valor(pista) {
                    Lectura::Presente(()) => {
                        cumple = true;
                        pistas.insert(pista.clone());
                    }
                    Lectura::NoComprobable(motivo) => grupo_dudas.push((pista.clone(), motivo)),
                    Lectura::Ausente => {}
                }
            }
            if !cumple {
                if grupo_dudas.is_empty() {
                    falta = falta.or(grupo.first().cloned());
                }
                dudas.extend(grupo_dudas);
            }
        }
        if let Some(pista) = falta {
            return EstadoEtapa::NoVista(pista);
        }
        if !dudas.is_empty() {
            return EstadoEtapa::NoComprobable(dudas);
        }
        let mut tecnicas = BTreeSet::new();
        for (pista, tecnica) in &etapa.citas {
            if self.valor(pista) == SI {
                pistas.insert(pista.clone());
                tecnicas.insert(tecnica.clone());
            }
        }
        EstadoEtapa::Observada { pistas, tecnicas }
    }

    fn valor(&self, pista: &Pista) -> Valor {
        let senal = |rasgo| self.app.senales.valor(IdSenal::Rasgo(rasgo));
        match pista {
            Pista::Regla(id) => {
                let r = self.app.resultado;
                let cumplida =
                    (r.hallazgos.iter()).any(|h| h.regla.id == *id || h.sustituye.contains(id));
                let duda = r.sin_comprobar.iter().find(|s| s.regla.id == *id);
                match duda {
                    _ if cumplida => SI,
                    Some(s) => Lectura::NoComprobable(
                        s.faltan.first().map_or(Motivo::NoInformada, |f| f.motivo),
                    ),
                    None => Lectura::Ausente,
                }
            }
            Pista::Senal(id) => self.app.senales.valor(*id),
            Pista::Puede(capacidad) => self.puede(*capacidad),
            Pista::FueraDePlay => senal(Rasgo::InstaladorFueraDePlay),
            Pista::SinIcono => sin_icono(self.app),
            Pista::TraidaPorOtraApp => self.traida(),
            Pista::InstaladorFueraDePlay => self.de_portadora(|p| match p {
                EnQuien::Revisada(a) => a
                    .senales
                    .valor(IdSenal::Rasgo(Rasgo::InstaladorFueraDePlay)),
                EnQuien::Recordada(origen) => match origen {
                    Some(visto) if visto.origen == Origen::Otro => SI,
                    // Que entonces viniera de Google Play no tranquiliza hoy, pero tampoco se puede decir lo contrario.
                    _ => Lectura::NoComprobable(Motivo::NoInformada),
                },
            }),
            Pista::InstaladorSinIcono => self.de_portadora(|p| match p {
                EnQuien::Revisada(a) => sin_icono(a),
                EnQuien::Recordada(_) => Lectura::NoComprobable(Motivo::NoInformada),
            }),
            Pista::FechaDeInstalacion => match self.app.observacion.instalacion.instalada {
                Lectura::Presente(_) => SI,
                Lectura::Ausente => Lectura::Ausente,
                Lectura::NoComprobable(m) => Lectura::NoComprobable(m),
            },
            Pista::SinAvisosAntes => self.sin_avisos_antes(),
            Pista::AccesoGanadoTrasActualizar => self.acceso_ganado(),
        }
    }

    fn puede(&self, capacidad: CapacidadReal) -> Valor {
        let estado = self.app.perfil.capacidades.get(&capacidad);
        // Poder pulsar «Atrás» no es controlar el teléfono.
        let solo_total = capacidad == CapacidadReal::TocarPorLaPersona;
        match estado.map(|e| &e.activa) {
            Some(NivelReal::Si { alcance, .. }) => match alcance {
                dominio::Alcance::Total => SI,
                dominio::Alcance::Parcial if solo_total => Lectura::Ausente,
                dominio::Alcance::SinComprobar if solo_total => {
                    Lectura::NoComprobable(Motivo::NoInformada)
                }
                _ => SI,
            },
            Some(NivelReal::NoComprobable(motivo)) => Lectura::NoComprobable(*motivo),
            Some(NivelReal::No | NivelReal::NoAplica) => Lectura::Ausente,
            None => Lectura::NoComprobable(Motivo::NoInformada),
        }
    }

    fn traida(&self) -> Valor {
        let del_sistema = IdSenal::Rasgo(Rasgo::AppDelSistema);
        if self.portadora.is_some() {
            return SI;
        }
        if self.app.senales.valor(del_sistema) == SI {
            return Lectura::Ausente;
        }
        let paquete = &self.app.observacion.paquete;
        let todas = self.revision.instalaciones.get(paquete);
        let sin_saber = |i: &Instalacion| i.clase == ClaseInstalador::SinSaber;
        match todas {
            Some(todas) if !todas.is_empty() && !todas.iter().any(sin_saber) => Lectura::Ausente,
            _ => Lectura::NoComprobable(match self.app.observacion.iniciador {
                Lectura::NoComprobable(m) => m,
                _ => Motivo::InstaladorNoRegistrado,
            }),
        }
    }

    fn de_portadora(&self, leer: impl Fn(EnQuien<'_>) -> Valor) -> Valor {
        let Some(portadora) = self.portadora else {
            return self.traida();
        };
        if portadora.estado == EstadoInstalador::Presente {
            if let Some(app) = self.revision.apps.get(&portadora.paquete) {
                return leer(EnQuien::Revisada(app));
            }
            if let Some(r) = self
                .revision
                .entrada
                .linea_base
                .apps
                .get(&portadora.paquete)
            {
                return leer(EnQuien::Recordada(r.origen.as_ref()));
            }
        }
        Lectura::NoComprobable(Motivo::RegistroAusente)
    }

    /// Por qué no hay ninguna revisión anterior sin avisos.
    fn sin_historia(&self) -> Valor {
        if self.revision.entrada.momento.ahora.is_none() {
            return Lectura::NoComprobable(Motivo::NoInformada);
        }
        if self.cronologia.is_some_and(|c| c.dudosa) {
            return Lectura::NoComprobable(Motivo::NoInformada);
        }
        match self.app.cambios.certificado {
            Lectura::NoComprobable(
                m @ (Motivo::RegistroDanado | Motivo::PrimeraRevision | Motivo::RegistroAusente),
            ) => Lectura::NoComprobable(m),
            _ => Lectura::Ausente,
        }
    }

    fn sin_avisos_antes(&self) -> Valor {
        let Some(antes) = self.cronologia.and_then(|c| c.sin_avisos.as_ref()) else {
            return self.sin_historia();
        };
        match antes.cambiaron_las_reglas {
            // Pudo cambiar la regla y no la app.
            Some(true) => Lectura::NoComprobable(Motivo::NoInformada),
            _ => SI,
        }
    }

    fn acceso_ganado(&self) -> Valor {
        let Some(antes) = self.cronologia.and_then(|c| c.sin_avisos.as_ref()) else {
            return self.sin_historia();
        };
        if self.cronologia.is_none_or(|c| c.version.is_none()) {
            return match self.app.observacion.version_codigo {
                Lectura::NoComprobable(m) => Lectura::NoComprobable(m),
                _ => Lectura::Ausente,
            };
        }
        let nuevos = || {
            Capacidad::TODOS
                .iter()
                .filter(|c| !antes.accesos.contains(c))
        };
        let valores = nuevos().map(|&c| self.app.senales.valor(concedido(c)));
        valores.reduce(peor).unwrap_or(Lectura::Ausente)
    }
}

/// Lo que se sabe de quien trajo la app.
enum EnQuien<'a> {
    Revisada(&'a AppCorrelada<'a>),
    Recordada(Option<&'a OrigenVisto>),
}

fn concedido(capacidad: Capacidad) -> IdSenal {
    IdSenal::Capacidad(capacidad, Nivel::Concedido)
}

/// Presente si alguno lo está; si no, lo que falte por saber.
fn peor(a: Valor, b: Valor) -> Valor {
    match (a, b) {
        (Lectura::Presente(()), _) | (_, Lectura::Presente(())) => SI,
        (Lectura::NoComprobable(m), _) | (_, Lectura::NoComprobable(m)) => {
            Lectura::NoComprobable(m)
        }
        _ => Lectura::Ausente,
    }
}

/// Muchas apps del sistema no tienen icono, y a una desactivada se lo quitó la persona: ninguna se esconde.
fn sin_icono(app: &AppCorrelada<'_>) -> Valor {
    let valor = |rasgo| app.senales.valor(IdSenal::Rasgo(rasgo));
    let sin = valor(Rasgo::SinIconoVisible);
    match (
        valor(Rasgo::AppDelSistema),
        app.observacion.instalacion.habilitada,
    ) {
        (Lectura::Presente(()), _) | (_, Lectura::Presente(false)) => Lectura::Ausente,
        (_, Lectura::NoComprobable(motivo)) if sin == SI => Lectura::NoComprobable(motivo),
        _ => sin,
    }
}

/// Cuándo pasó cada hecho. Lo que no tiene sentido queda abierto.
struct Tiempos {
    instalacion: Intervalo,
    actualizacion: Intervalo,
    accesos: Vec<Intervalo>,
    ganados: Vec<Intervalo>,
    reloj_no_fiable: bool,
}

impl Tiempos {
    fn nuevos(
        revision: &Revision<'_>,
        app: &AppCorrelada<'_>,
        cronologia: Option<&Cronologia>,
    ) -> Self {
        let momento = revision.entrada.momento;
        let retrocede = momento.retrocede();
        let mut reloj_no_fiable = retrocede;
        let mut fiable = |i: Intervalo| {
            let futuro = momento.ahora.is_some_and(|ahora| i.despues_de(ahora));
            if i.invertido() || futuro {
                reloj_no_fiable = true;
            }
            if retrocede || i.invertido() || futuro {
                Intervalo::ABIERTO
            } else {
                i
            }
        };
        let hora = app.observacion.instalacion.instalada.dato().copied();
        let falsa = cronologia.and_then(|c| c.instalacion_falsa);
        let instalacion = match hora {
            Some(hora) if falsa != Some(hora) => fiable(Intervalo::en(hora)),
            _ => Intervalo::ABIERTO,
        };
        let version = cronologia.and_then(|c| c.version);
        let actualizacion = version.map_or(Intervalo::ABIERTO, &mut fiable);
        let mut accesos = Vec::new();
        let mut ganados = Vec::new();
        let antes = cronologia.and_then(|c| c.sin_avisos.as_ref());
        for &capacidad in Capacidad::TODOS {
            if app.senales.valor(concedido(capacidad)) != SI {
                continue;
            }
            let AccesoVisto { sin, con } = (cronologia.and_then(|c| c.accesos.get(&capacidad)))
                .copied()
                .unwrap_or_default();
            let desde: Option<Instante> = sin.or(instalacion.no_antes);
            let cuando = fiable(Intervalo {
                no_antes: desde,
                no_despues: con,
            });
            accesos.push(cuando);
            if antes.is_some_and(|a| !a.accesos.contains(&capacidad)) {
                ganados.push(cuando);
            }
        }
        Self {
            instalacion,
            actualizacion,
            accesos,
            ganados,
            // Un cambio de versión sin ninguna hora se anotó así porque la suya no tenía sentido.
            reloj_no_fiable: reloj_no_fiable
                || version == Some(Intervalo::ABIERTO)
                || falsa.is_some(),
        }
    }

    fn de(&self, hecho: Hecho) -> &[Intervalo] {
        match hecho {
            Hecho::Instalacion => std::slice::from_ref(&self.instalacion),
            Hecho::Actualizacion => std::slice::from_ref(&self.actualizacion),
            Hecho::Accesos => &self.accesos,
            Hecho::AccesosGanados => &self.ganados,
        }
    }

    fn orden(&self, antes: Hecho, despues: Hecho) -> Orden {
        let pares =
            (self.de(antes).iter()).flat_map(|a| self.de(despues).iter().map(|b| a.antes_que(*b)));
        Orden::frente_a_varios(pares)
    }
}

/// Une las cadenas que comparten un hallazgo. Las de una misma tienda sin hallazgos quedan aparte.
fn agrupar(revision: &Revision<'_>, cadenas: Vec<CadenaReconocida>) -> Vec<Grupo> {
    // Cada app con hallazgos apunta a la menor de su grupo.
    let mut raiz: BTreeMap<Paquete, Paquete> = BTreeMap::new();
    let buscar = |raiz: &BTreeMap<Paquete, Paquete>, p: &Paquete| {
        let mut actual = p.clone();
        while let Some(otra) = raiz.get(&actual).filter(|o| **o != actual) {
            actual = otra.clone();
        }
        actual
    };
    for cadena in &cadenas {
        raiz.entry(cadena.paquete.clone())
            .or_insert_with(|| cadena.paquete.clone());
        if let Some(otra) = portadora_presente(revision, cadena).filter(|a| con_hallazgos(a)) {
            let otra = &otra.observacion.paquete;
            raiz.entry(otra.clone()).or_insert_with(|| otra.clone());
            let (a, b) = (buscar(&raiz, &cadena.paquete), buscar(&raiz, otra));
            raiz.insert(a.clone().max(b.clone()), a.min(b));
        }
    }
    let mut juntas: BTreeMap<Paquete, Vec<CadenaReconocida>> = BTreeMap::new();
    for cadena in cadenas {
        let destino = buscar(&raiz, &cadena.paquete);
        juntas.entry(destino).or_default().push(cadena);
    }
    let mut grupos: Vec<_> = (juntas.into_values())
        .map(|cadenas| grupo(revision, cadenas))
        .collect();
    grupos.sort_by_cached_key(|g| {
        let primero = g.miembros.first().map(|m| (m.guia, m.paquete.clone()));
        (Reverse(g.gravedad), primero)
    });
    grupos
}

fn portadora_presente<'a>(
    revision: &'a Revision<'_>,
    cadena: &CadenaReconocida,
) -> Option<&'a AppCorrelada<'a>> {
    let portadora = cadena.portadora.as_ref()?;
    (revision.apps.get(&portadora.paquete)).filter(|_| portadora.presente == Some(true))
}

fn grupo(revision: &Revision<'_>, mut cadenas: Vec<CadenaReconocida>) -> Grupo {
    cadenas.sort_by(|a, b| (&a.id, &a.paquete).cmp(&(&b.id, &b.paquete)));
    let mut apps: BTreeMap<&Paquete, &AppCorrelada<'_>> = BTreeMap::new();
    let mut acompanantes = BTreeSet::new();
    for cadena in &cadenas {
        if let Some((&p, app)) = revision.apps.get_key_value(&cadena.paquete) {
            apps.insert(p, app);
        }
        let Some(portadora) = &cadena.portadora else {
            continue;
        };
        match portadora_presente(revision, cadena) {
            Some(app) if con_hallazgos(app) => {
                apps.insert(&app.observacion.paquete, app);
            }
            otra if portadora.presente == Some(true) => {
                acompanantes.insert(Acompanante {
                    paquete: portadora.paquete.clone(),
                    revisada: otra.is_some_and(|a| !a.resultado.incompleto()),
                });
            }
            _ => {}
        }
    }
    let mut miembros: Vec<_> = (apps.values())
        .flat_map(|a| {
            a.resultado.hallazgos.iter().map(|h| Miembro {
                paquete: a.observacion.paquete.clone(),
                regla: h.regla.clone(),
                clasificacion: h.clasificacion,
                gravedad: h.gravedad,
                guia: h.guia,
                sustituye: h.sustituye.clone(),
            })
        })
        .collect();
    miembros.sort_by(|a, b| {
        let clave = |m: &Miembro| (Reverse(m.gravedad), m.guia);
        (clave(a).cmp(&clave(b))).then_with(|| (&a.paquete, &a.regla).cmp(&(&b.paquete, &b.regla)))
    });
    // Las reglas sin comprobar también cuentan: un dato que falta no puede quitar un paso.
    let pendientes = (apps.values()).flat_map(|a| &a.resultado.sin_comprobar);
    let guias = (miembros.iter().map(|m| m.guia)).chain(pendientes.map(|r| r.guia));
    let mut pasos: BTreeSet<PasoGuia> = BTreeSet::new();
    let mut guia = dominio::Guia::RevisarEnAjustes;
    for otra in guias {
        guia = guia.combinar(otra);
        pasos.extend(otra.proteccion());
    }
    // Si se pide no desinstalar, es porque alguien podría notarlo, aunque ninguna regla se atreva a decirlo.
    let alguien = |m: &Miembro| m.clasificacion.puede_haber_alguien();
    let puede_notarse = pasos.contains(&PasoGuia::NoDesinstalar) || miembros.iter().any(alguien);
    if !pasos.is_empty() && puede_notarse {
        pasos.insert(PasoGuia::AvisoDeVigilancia);
    }
    let gravedad = (miembros.iter().map(|m| m.gravedad)).max();
    let (hipotesis, confianza) = explicacion(&apps, &miembros);
    let portadora = cadenas.iter().find_map(|c| c.portadora.as_ref());
    Grupo {
        titulo: Grupo::titular(&miembros, portadora),
        gravedad: gravedad.unwrap_or(dominio::Gravedad::Informativa),
        hipotesis,
        confianza,
        guia,
        pasos: pasos.into_iter().collect(),
        miembros,
        acompanantes: acompanantes.into_iter().collect(),
        cadenas,
    }
}

/// Explicación de la que habla el título, con la confianza de su app. Las evidencias de dos apps no se suman.
fn explicacion(
    apps: &BTreeMap<&Paquete, &AppCorrelada<'_>>,
    miembros: &[Miembro],
) -> (Option<Hipotesis>, dominio::Confianza) {
    let baja = dominio::Confianza::Baja;
    let hallado = miembros.first().and_then(|m| {
        let app = apps.get(&m.paquete)?;
        let hallazgo = (app.resultado.hallazgos.iter()).find(|h| h.regla == m.regla)?;
        let hipotesis = Hipotesis::de_hallazgo(hallazgo);
        let respaldo = (app.respaldo.iter())
            .filter(|r| hipotesis.contains(&r.hipotesis))
            .max_by_key(|r| (r.confianza, Reverse(r.hipotesis)));
        let confianza = respaldo
            .and_then(|r| r.confianza)
            .max(Some(hallazgo.confianza));
        Some((respaldo.map(|r| r.hipotesis), confianza.unwrap_or(baja)))
    });
    hallado.unwrap_or((None, baja))
}
