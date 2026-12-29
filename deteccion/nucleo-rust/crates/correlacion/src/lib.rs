//! Construye el grafo de una revisión con lo observado y lo recordado. No lee nada, no guarda nada y no cambia ningún
//! resultado.
#![forbid(unsafe_code)]

mod historias;

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use aplicacion::{AppCorrelada, Correlador, EntradaCorrelacion};
use dominio::{
    Capacidad, ClaseInstalador, Correlacion, EstadoInstalador, FuenteRelacion, Gravedad, Hueco,
    HuellaSha256, INSTALADOR_PLAY, IdSenal, IniciadorVisto, Lectura, Motivo, MotivoPropuesta,
    Nivel, Nodo, Origen, Paquete, Propuesta, Rasgo, Relacion, TipoRelacion,
};

/// Consola de Android. Como su instalador, solo cuenta si venía con el teléfono.
const ADB: &str = "com.android.shell";

/// Topes del grafo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LimitesGrafo {
    /// Puntos.
    pub nodos: usize,
    /// Uniones.
    pub relaciones: usize,
    /// Distancia máxima a un hallazgo para tener prioridad.
    pub saltos: u8,
}

/// Correlador con sus topes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grafo(pub LimitesGrafo);

impl Correlador for Grafo {
    fn correlacionar(&self, entrada: &EntradaCorrelacion<'_>) -> Correlacion {
        let revision = Revision::nueva(entrada);
        let cercania = revision.cercania(self.0.saltos);
        let mut grafo = Constructor {
            limites: self.0,
            salida: Correlacion {
                propuestas: revision.propuestas(),
                historias: historias::historias(&revision),
                ..Correlacion::default()
            },
        };
        // Primero lo que importa: si no cabe todo, se pierde lo que menos dice.
        let mut orden: Vec<_> = revision.apps.values().collect();
        orden.sort_by_key(|a| {
            let paquete = &a.observacion.paquete;
            let prioridad = match cercania.get(paquete) {
                Some(0) => 0,
                Some(_) => 1,
                None if a.resultado.incompleto() => 2,
                None => 3,
            };
            (prioridad, paquete)
        });
        for app in orden {
            if grafo.anotar(&revision, app).is_none() {
                grafo.salida.recortado = true;
                break;
            }
        }
        grafo.salida.cercania = cercania;
        grafo.salida
    }
}

/// Instalador de una app, con lo que se sabe de él hoy.
struct Instalacion {
    paquete: Paquete,
    estado: EstadoInstalador,
    clase: ClaseInstalador,
    certificados: Option<BTreeSet<HuellaSha256>>,
    fuente: FuenteRelacion,
    fecha: dominio::Fecha,
}

impl Instalacion {
    fn nodo(&self) -> Nodo {
        Nodo::Instalador {
            paquete: self.paquete.clone(),
            estado: self.estado,
            clase: self.clase,
        }
    }

    /// Por qué convendría revisarlo. Nunca el instalador de Android, Google Play ni una tienda verificada. Tampoco si
    /// solo falta confirmar que es Google Play.
    fn motivo(&self) -> Option<MotivoPropuesta> {
        match self.clase {
            ClaseInstalador::InstaladorDeAndroid
            | ClaseInstalador::GooglePlay
            | ClaseInstalador::TiendaVerificada => None,
            ClaseInstalador::SinSaber if self.paquete.texto() == INSTALADOR_PLAY => None,
            ClaseInstalador::DelSistema => Some(MotivoPropuesta::LaInstaloDelSistema),
            ClaseInstalador::OtraApp | ClaseInstalador::SinSaber => {
                Some(MotivoPropuesta::LaInstalo)
            }
        }
    }

    fn relacion(&self, app: &Paquete) -> Relacion {
        Relacion {
            tipo: TipoRelacion::Instalo,
            de: self.nodo(),
            a: Nodo::App(app.clone()),
            fuente: self.fuente,
            fecha: self.fecha,
        }
    }
}

/// Punto por el que se puede pasar de una app a otra.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Vertice<'a> {
    App(&'a Paquete),
    /// Instalador que hoy no se puede identificar con ninguna app instalada.
    Ido(&'a Paquete, Option<&'a BTreeSet<HuellaSha256>>),
    Certificado(&'a HuellaSha256),
}

struct Revision<'a> {
    entrada: &'a EntradaCorrelacion<'a>,
    apps: BTreeMap<&'a Paquete, AppCorrelada<'a>>,
    instalaciones: BTreeMap<&'a Paquete, Vec<Instalacion>>,
}

impl<'a> Revision<'a> {
    fn nueva(entrada: &'a EntradaCorrelacion<'a>) -> Self {
        let mut revision = Self {
            entrada,
            apps: (entrada.apps.iter())
                .map(|a| (&a.observacion.paquete, *a))
                .collect(),
            instalaciones: BTreeMap::new(),
        };
        revision.instalaciones = (revision.apps.iter())
            .map(|(&p, app)| (p, revision.instalaciones_de(app)))
            .collect();
        revision
    }

    /// Los dos recordados y el de hoy, sin repetir.
    fn instalaciones_de(&self, app: &AppCorrelada<'_>) -> Vec<Instalacion> {
        let hoy = iniciador_de_hoy(app, self.entrada.momento.hoy);
        let recordados = app
            .iniciadores
            .into_iter()
            .flat_map(|i| [Some(&i.primero), i.ultimo.as_ref()])
            .flatten();
        let mut todas: Vec<Instalacion> = Vec::new();
        for visto in recordados.chain(&hoy) {
            let de_hoy = hoy.as_ref().filter(|h| h.puede_ser(visto));
            let repetida = |i: &Instalacion| {
                i.paquete == visto.paquete
                    && (i.certificados == visto.certificados
                        || de_hoy.is_some() && i.estado == EstadoInstalador::Presente)
            };
            if todas.iter().any(repetida) {
                continue;
            }
            // Lo que Android dice hoy es más completo que lo recordado. La fecha es la del primer día en que se vio.
            let datos = de_hoy.unwrap_or(visto);
            todas.push(Instalacion {
                paquete: datos.paquete.clone(),
                estado: self.estado(datos, de_hoy.is_some()),
                clase: clase(datos, de_hoy.map(|_| app.origen)),
                certificados: datos.certificados.clone(),
                fuente: if de_hoy.is_some() && visto.visto == self.entrada.momento.hoy {
                    FuenteRelacion::Android
                } else {
                    FuenteRelacion::LineaBase
                },
                fecha: visto.visto,
            });
        }
        todas
    }

    fn estado(&self, visto: &IniciadorVisto, hoy: bool) -> EstadoInstalador {
        let instalada = self.instalada(&visto.paquete);
        let mismos = match (&visto.certificados, self.certificados(&visto.paquete)) {
            (Some(antes), Some(ahora)) => Some(antes == ahora),
            _ => None,
        };
        match (instalada, mismos) {
            (Some(false), _) if !hoy => EstadoInstalador::Retirado,
            (Some(true), Some(true)) => EstadoInstalador::Presente,
            // Android calla el nombre cuando se desinstala: si lo dice hoy, sigue ahí.
            (_, None) if hoy => EstadoInstalador::Presente,
            _ => EstadoInstalador::SinConfirmar,
        }
    }

    /// `None` si no se sabe: la lista de apps no es completa.
    fn instalada(&self, paquete: &Paquete) -> Option<bool> {
        if self.apps.contains_key(paquete) {
            return Some(true);
        }
        self.entrada.inventario.map(|i| i.contains(paquete))
    }

    fn certificados(&self, paquete: &Paquete) -> Option<&'a BTreeSet<HuellaSha256>> {
        match self.apps.get(paquete) {
            Some(app) => app.observacion.certificados_sha256.dato(),
            None => (self.entrada.linea_base.apps.get(paquete))?
                .certificados
                .as_ref(),
        }
    }

    fn vertice<'b>(&'b self, instalacion: &'b Instalacion) -> Option<Vertice<'b>> {
        if instalacion.clase.es_general() {
            return None;
        }
        Some(match instalacion.estado {
            EstadoInstalador::Presente => Vertice::App(&instalacion.paquete),
            _ => Vertice::Ido(&instalacion.paquete, instalacion.certificados.as_ref()),
        })
    }

    /// Certificados que solo tiene su autor.
    fn propios<'b>(&'b self, app: &'b AppCorrelada<'_>) -> impl Iterator<Item = &'b HuellaSha256> {
        let certificados = app.observacion.certificados_sha256.dato();
        certificados
            .into_iter()
            .flatten()
            .filter(|h| !(self.entrada.es_certificado_publico)(h))
    }

    /// Apps con hallazgos y las que están a pocos saltos. Recorre en anchura y visita cada punto una vez, así que
    /// termina aunque haya ciclos.
    fn cercania(&self, saltos: u8) -> BTreeMap<Paquete, u8> {
        let mut vecinos: BTreeMap<Vertice<'_>, Vec<Vertice<'_>>> = BTreeMap::new();
        for (&paquete, app) in &self.apps {
            let instaladores = self.instalaciones.get(paquete).into_iter().flatten();
            let autores = self.propios(app).map(Vertice::Certificado);
            for otro in instaladores.filter_map(|i| self.vertice(i)).chain(autores) {
                let yo = Vertice::App(paquete);
                vecinos.entry(yo.clone()).or_default().push(otro.clone());
                vecinos.entry(otro).or_default().push(yo);
            }
        }
        let senaladas = self.apps.iter().filter(|(_, a)| con_hallazgos(a));
        let mut cola: VecDeque<_> = senaladas.map(|(&p, _)| (Vertice::App(p), 0)).collect();
        let mut vistos: BTreeMap<_, u8> = cola.iter().cloned().collect();
        while let Some((vertice, distancia)) = cola.pop_front() {
            if distancia == saltos {
                continue;
            }
            for vecino in vecinos.get(&vertice).into_iter().flatten() {
                if !vistos.contains_key(vecino) {
                    vistos.insert(vecino.clone(), distancia + 1);
                    cola.push_back((vecino.clone(), distancia + 1));
                }
            }
        }
        let apps = vistos.into_iter().filter_map(|(v, d)| match v {
            Vertice::App(p) => Some((p.clone(), d)),
            _ => None,
        });
        apps.collect()
    }

    fn firmo(&self, huella: &HuellaSha256, app: &Paquete) -> Relacion {
        Relacion {
            tipo: TipoRelacion::Firmo,
            de: Nodo::Certificado(*huella),
            a: Nodo::App(app.clone()),
            fuente: FuenteRelacion::Android,
            fecha: self.entrada.momento.hoy,
        }
    }

    /// Como mucho dos por app: una por certificado y otra por haber instalado. No da a nadie un hallazgo.
    fn propuestas(&self) -> BTreeSet<Propuesta> {
        let mut firmadas: BTreeMap<&HuellaSha256, &Paquete> = BTreeMap::new();
        let mut elegidas: BTreeMap<(Paquete, MotivoPropuesta), Propuesta> = BTreeMap::new();
        let mut proponer = |p: Propuesta| {
            elegidas.entry((p.paquete.clone(), p.motivo)).or_insert(p);
        };
        for (&por, app) in self.apps.iter().filter(|(_, a)| con_aviso(a)) {
            for huella in self.propios(app) {
                firmadas.entry(huella).or_insert(por);
            }
            for i in self.instalaciones.get(por).into_iter().flatten() {
                let candidata = self.apps.get(&i.paquete);
                if i.estado == EstadoInstalador::Presente
                    && let Some(motivo) = i.motivo()
                    && candidata.is_none_or(|a| !con_hallazgos(a))
                {
                    proponer(Propuesta {
                        paquete: i.paquete.clone(),
                        motivo,
                        por: por.clone(),
                        de: vec![i.relacion(por)],
                    });
                }
            }
        }
        for (&paquete, app) in &self.apps {
            let del_sistema = IdSenal::Rasgo(Rasgo::AppDelSistema);
            let excluida = con_hallazgos(app)
                || app.observacion.senales.valor(del_sistema) == Lectura::Presente(());
            let comun = self.propios(app).find_map(|h| Some((h, *firmadas.get(h)?)));
            if let Some((huella, por)) = comun.filter(|_| !excluida) {
                proponer(Propuesta {
                    paquete: paquete.clone(),
                    motivo: MotivoPropuesta::MismoCertificado,
                    por: por.clone(),
                    de: vec![self.firmo(huella, por), self.firmo(huella, paquete)],
                });
            }
        }
        elegidas.into_values().collect()
    }
}

fn con_hallazgos(app: &AppCorrelada<'_>) -> bool {
    !app.resultado.hallazgos.is_empty()
}

/// Un hallazgo solo informativo no basta para pedir que se revise otra app.
fn con_aviso(app: &AppCorrelada<'_>) -> bool {
    let avisa = |h: &dominio::Hallazgo| h.gravedad > Gravedad::Informativa;
    app.resultado.hallazgos.iter().any(avisa)
}

/// Lo que Android dice hoy. Una app que consta como instalada por sí misma solo se actualizó.
fn iniciador_de_hoy(app: &AppCorrelada<'_>, hoy: dominio::Fecha) -> Option<IniciadorVisto> {
    let o = app.observacion;
    let del_sistema = IdSenal::Rasgo(Rasgo::IniciadorDelSistema);
    Some(IniciadorVisto {
        paquete: o.iniciador.dato().filter(|p| **p != o.paquete)?.clone(),
        certificados: o.iniciador_certificados_sha256.dato().cloned(),
        del_sistema: o.senales.valor(del_sistema).comprobado(),
        visto: hoy,
    })
}

/// `origen` es el de hoy, y solo si este instalador es el de hoy.
fn clase(visto: &IniciadorVisto, origen: Option<Origen>) -> ClaseInstalador {
    match (origen, visto.del_sistema) {
        (Some(Origen::Play), _) => ClaseInstalador::GooglePlay,
        (Some(Origen::TiendaFabricante), _) => ClaseInstalador::TiendaVerificada,
        (_, Some(true))
            if visto.paquete.texto() == ADB || visto.paquete.es_instalador_de_archivos() =>
        {
            ClaseInstalador::InstaladorDeAndroid
        }
        (_, Some(true)) if visto.paquete.texto() == INSTALADOR_PLAY => ClaseInstalador::GooglePlay,
        (_, Some(true)) => ClaseInstalador::DelSistema,
        (_, Some(false)) => ClaseInstalador::OtraApp,
        (_, None) => ClaseInstalador::SinSaber,
    }
}

struct Constructor {
    limites: LimitesGrafo,
    salida: Correlacion,
}

impl Constructor {
    fn nodo(&mut self, nodo: &Nodo) -> Option<()> {
        if !self.salida.nodos.contains(nodo) {
            if self.salida.nodos.len() >= self.limites.nodos {
                return None;
            }
            self.salida.nodos.insert(nodo.clone());
        }
        Some(())
    }

    fn unir(&mut self, relacion: Relacion) -> Option<()> {
        if self.salida.relaciones.contains(&relacion) {
            return Some(());
        }
        if self.salida.relaciones.len() >= self.limites.relaciones {
            return None;
        }
        self.nodo(&relacion.de)?;
        self.nodo(&relacion.a)?;
        self.salida.relaciones.insert(relacion);
        Some(())
    }

    /// Añade una app con todo lo suyo. `None` si no cabe.
    fn anotar(&mut self, revision: &Revision<'_>, app: &AppCorrelada<'_>) -> Option<()> {
        let o = app.observacion;
        let paquete = &o.paquete;
        let hoy = revision.entrada.momento.hoy;
        let yo = Nodo::App(paquete.clone());
        self.nodo(&yo)?;
        let tuyo = |tipo, a, fuente| Relacion {
            tipo,
            de: yo.clone(),
            a,
            fuente,
            fecha: hoy,
        };

        for i in revision.instalaciones.get(paquete).into_iter().flatten() {
            self.unir(i.relacion(paquete))?;
            for huella in i.certificados.iter().flatten() {
                self.unir(Relacion {
                    tipo: TipoRelacion::Firmo,
                    de: Nodo::Certificado(*huella),
                    a: i.nodo(),
                    fuente: i.fuente,
                    fecha: i.fecha,
                })?;
            }
        }
        if o.iniciador.dato() == Some(paquete) {
            self.salida.actualizadas_solas.insert(paquete.clone());
            if (revision.instalaciones.get(paquete)).is_none_or(Vec::is_empty) {
                let motivo = Motivo::InstaladorNoRegistrado;
                self.falta(paquete, TipoRelacion::Instalo, None, motivo);
            }
        }
        match &o.iniciador {
            Lectura::NoComprobable(motivo) => {
                self.falta(paquete, TipoRelacion::Instalo, None, *motivo);
            }
            Lectura::Ausente => {
                let motivo = Motivo::InstaladorNoRegistrado;
                self.falta(paquete, TipoRelacion::Instalo, None, motivo);
            }
            Lectura::Presente(_) => {}
        }

        for &c in Capacidad::TODOS {
            let valor = |n| o.senales.valor(IdSenal::Capacidad(c, n));
            match (valor(Nivel::Activo), valor(Nivel::Concedido)) {
                (Lectura::Presente(()), _) | (_, Lectura::Presente(())) => {
                    let acceso = Nodo::Acceso(paquete.clone(), c);
                    self.unir(tuyo(TipoRelacion::Obtuvo, acceso, FuenteRelacion::Android))?;
                }
                (Lectura::NoComprobable(m), _) | (_, Lectura::NoComprobable(m)) => {
                    self.falta(paquete, TipoRelacion::Obtuvo, Some(c.nombre()), m);
                }
                (Lectura::Ausente, Lectura::Ausente) => {}
            }
        }

        match &o.certificados_sha256 {
            Lectura::Presente(huellas) => {
                for huella in huellas {
                    self.unir(revision.firmo(huella, paquete))?;
                }
            }
            Lectura::NoComprobable(motivo) => {
                self.falta(paquete, TipoRelacion::Firmo, None, *motivo);
            }
            Lectura::Ausente => {
                self.falta(paquete, TipoRelacion::Firmo, None, Motivo::ErrorLectura);
            }
        }

        for (rasgo, valor) in [
            (Rasgo::CambioCertificado, app.cambios.certificado),
            (
                Rasgo::CambioPermisosDeclarados,
                app.cambios.permisos_declarados,
            ),
            (
                Rasgo::CambioPermisosConcedidos,
                app.cambios.permisos_concedidos,
            ),
        ] {
            match valor {
                Lectura::Presente(()) => {
                    let cambio = Nodo::Cambio(paquete.clone(), rasgo);
                    self.unir(tuyo(TipoRelacion::Cambio, cambio, FuenteRelacion::Android))?;
                }
                Lectura::NoComprobable(motivo) => {
                    let cual = Some(rasgo.nombre());
                    self.falta(paquete, TipoRelacion::Cambio, cual, motivo);
                }
                Lectura::Ausente => {}
            }
        }

        match app.analisis {
            Some(analisis) => {
                for i in &analisis.incrustados {
                    let dentro = Nodo::Artefacto(paquete.clone(), i.sha256, i.tipo.clone());
                    self.unir(tuyo(
                        TipoRelacion::Contiene,
                        dentro,
                        FuenteRelacion::Archivo,
                    ))?;
                }
                if !analisis.cobertura.completa() {
                    let motivo = Motivo::ErrorLectura;
                    self.falta(paquete, TipoRelacion::Contiene, None, motivo);
                }
            }
            None => self.falta(paquete, TipoRelacion::Contiene, None, Motivo::NoInformada),
        }
        Some(())
    }

    fn falta(
        &mut self,
        paquete: &Paquete,
        relacion: TipoRelacion,
        detalle: Option<&'static str>,
        motivo: Motivo,
    ) {
        self.salida.sin_comprobar.insert(Hueco {
            paquete: paquete.clone(),
            relacion,
            detalle,
            motivo,
        });
    }
}
