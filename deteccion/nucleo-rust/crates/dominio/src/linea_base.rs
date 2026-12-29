//! Línea base mínima para reconocer cambios de una app entre revisiones.
//!
//! Un cambio detectado sigue informándose hasta que la persona lo acepta. Una lectura fallida nunca borra lo
//! que ya se sabía.

use std::collections::{BTreeMap, BTreeSet};

use crate::{
    Capacidad, Fecha, HuellaSha256, IdSenal, Instante, Intervalo, Lectura, Motivo, Nivel,
    ObservacionApp, Origen, Paquete, Rasgo, ResultadoReglas, Senales, Valor,
};

/// Lo que se sabía de un acceso sensible. `None` significa que no se pudo comprobar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PermisoGuardado {
    /// Lo declaraba.
    pub declarado: Option<bool>,
    /// Lo tenía concedido.
    pub concedido: Option<bool>,
}

/// Accesos sensibles de una app.
pub type Permisos = BTreeMap<Capacidad, PermisoGuardado>;

/// Último origen que Android confirmó. Sirve si después desaparece quien instaló la app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrigenVisto {
    /// Origen: Google Play, una tienda verificada u otro. Nunca uno en duda.
    pub origen: Origen,
    /// Certificados que tenía la app ese día, si se pudieron leer.
    pub certificados: Option<BTreeSet<HuellaSha256>>,
    /// Último día en que se confirmó.
    pub fecha: Fecha,
}

impl OrigenVisto {
    fn es_de(&self, app: &ObservacionApp) -> bool {
        misma_app(self.certificados.as_ref(), app)
    }
}

/// ¿Puede ser la misma app? Cambiar de clave con el permiso de la anterior no la hace otra: si no, bastaría para borrar
/// el recuerdo de quien la instaló. No poder leer el certificado no demuestra que haya cambiado.
fn misma_app(antes: Option<&BTreeSet<HuellaSha256>>, app: &ObservacionApp) -> bool {
    match (antes, &app.certificados_sha256) {
        (Some(antes), Lectura::Presente(ahora)) => {
            // Android solo deja cambiar de clave sin desinstalar si la anterior lo autoriza, y lo comprueba él.
            let autorizada = |previos: &BTreeSet<_>| !antes.is_empty() && antes.is_subset(previos);
            antes == ahora || app.certificados_anteriores.dato().is_some_and(autorizada)
        }
        _ => true,
    }
}

/// Quien instaló o actualizó una app desde fuera de Google Play, el día en que se vio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IniciadorVisto {
    /// Su nombre.
    pub paquete: Paquete,
    /// Sus certificados, si se pudieron leer.
    pub certificados: Option<BTreeSet<HuellaSha256>>,
    /// Si venía con el teléfono. `None` si no se pudo leer.
    pub del_sistema: Option<bool>,
    /// Día en que se vio.
    pub visto: Fecha,
}

impl IniciadorVisto {
    fn de(app: &ObservacionApp, hoy: Fecha) -> Option<Self> {
        let paquete = app.iniciador.dato().filter(|p| **p != app.paquete)?;
        let del_sistema = IdSenal::Rasgo(Rasgo::IniciadorDelSistema);
        Some(Self {
            paquete: paquete.clone(),
            certificados: app.iniciador_certificados_sha256.dato().cloned(),
            del_sistema: app.senales.valor(del_sistema).comprobado(),
            visto: hoy,
        })
    }

    /// ¿Son la misma? Con un certificado sin leer, el nombre basta para no repetirla.
    pub fn puede_ser(&self, otro: &Self) -> bool {
        self.paquete == otro.paquete
            && match (&self.certificados, &otro.certificados) {
                (Some(a), Some(b)) => a == b,
                _ => true,
            }
    }
}

/// Los dos iniciadores de fuera de Google Play que se recuerdan de una app. El primero no se pierde cuando otra la
/// actualiza.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Iniciadores {
    /// Certificados que tenía la app, si se pudieron leer.
    pub certificados: Option<BTreeSet<HuellaSha256>>,
    /// El primero que se vio.
    pub primero: IniciadorVisto,
    /// El último, si fue otro.
    pub ultimo: Option<IniciadorVisto>,
}

/// Entre qué dos revisiones consiguió un acceso.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AccesoVisto {
    /// Última revisión en la que consta sin él.
    pub sin: Option<Instante>,
    /// Primera revisión, después de esa, en la que consta con él. `None` si hoy no lo tiene.
    pub con: Option<Instante>,
}

/// Última revisión en la que la app no cumplía ninguna regla, ni quedó ninguna sin comprobar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SinAvisos {
    /// Cuándo fue.
    pub revision: Instante,
    /// Reglas de esa revisión.
    pub version_reglas: u64,
    /// La revisión siguiente usó otras reglas: el aviso pudo salir por eso. `None` si sigue sin avisos.
    pub cambiaron_las_reglas: Option<bool>,
    /// Accesos que tenía entonces, o que no se pudieron leer.
    pub accesos: BTreeSet<Capacidad>,
}

/// Cuándo le pasó cada cosa a una app, según las revisiones.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Cronologia {
    /// Por acceso.
    pub accesos: BTreeMap<Capacidad, AccesoVisto>,
    /// Cambio de versión. Abierto si su hora no tiene sentido.
    pub version: Option<Intervalo>,
    /// Última vez sin avisos.
    pub sin_avisos: Option<SinAvisos>,
    /// Hora de instalación que contradice una revisión anterior en la que la app no estaba.
    pub instalacion_falsa: Option<Instante>,
    /// Último día en que se vio con icono.
    pub con_icono: Option<Fecha>,
    /// Última revisión que leyó esta app. La general no vale: pudo cortarse antes de llegar a ella.
    pub vista: Option<Instante>,
    /// Hora de instalación que dio Android entonces. Si cambia, se desinstaló y se volvió a instalar.
    pub instalada: Option<Instante>,
    /// Sin hallazgos, pero con alguna regla sin comprobar, y nunca vista sin ninguna de las dos cosas.
    pub dudosa: bool,
    /// Certificados que tenía entonces, si no son los de referencia. La persona puede tardar en aceptar el cambio.
    pub certificados: Option<BTreeSet<HuellaSha256>>,
}

/// Cuándo se hacen esta revisión y las anteriores.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Momento {
    /// Día.
    pub hoy: Fecha,
    /// Instante. Sin él no se anota ninguna hora.
    pub ahora: Option<Instante>,
    /// Instante de la revisión anterior.
    pub anterior: Option<Instante>,
    /// Instante de la última revisión de todas las apps instaladas.
    pub inventario: Option<Instante>,
}

impl Momento {
    /// El reloj marca antes que en la revisión anterior.
    pub fn retrocede(self) -> bool {
        self.ahora.is_some() && self.ahora < self.anterior
    }
}

/// Registro de una app. No guarda etiqueta, contenido ni uso.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistroApp {
    /// Última versión leída.
    pub version_codigo: Option<u64>,
    /// Certificados de referencia.
    pub certificados: Option<BTreeSet<HuellaSha256>>,
    /// Último instalador leído.
    pub instalador: Option<Paquete>,
    /// Último origen confirmado.
    pub origen: Option<OrigenVisto>,
    /// Quién la instaló desde fuera de Google Play.
    pub iniciadores: Option<Iniciadores>,
    /// Accesos sensibles de referencia.
    pub permisos: Permisos,
    /// Fecha de la última revisión.
    pub ultima_revision: Fecha,
    /// Cuándo le pasó cada cosa.
    pub cronologia: Cronologia,
}

/// Registros por paquete.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LineaBase {
    /// Un registro por app instalada.
    pub apps: BTreeMap<Paquete, RegistroApp>,
    /// Instante de la última revisión.
    pub revision: Option<Instante>,
    /// Instante de la última revisión de todas las apps instaladas.
    pub inventario: Option<Instante>,
}

/// Señales de cambio calculadas al comparar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CambiosApp {
    /// Cambió el certificado.
    pub certificado: Valor,
    /// Declara accesos nuevos.
    pub permisos_declarados: Valor,
    /// Tiene concedidos accesos nuevos.
    pub permisos_concedidos: Valor,
}

impl CambiosApp {
    /// Sin registro con el que comparar, el cambio no es comprobable.
    pub const fn sin_referencia(motivo: Motivo) -> Self {
        Self {
            certificado: Lectura::NoComprobable(motivo),
            permisos_declarados: Lectura::NoComprobable(motivo),
            permisos_concedidos: Lectura::NoComprobable(motivo),
        }
    }

    /// Copia los cambios en las señales de la app.
    pub fn anotar(self, senales: &mut Senales) {
        senales.fijar(IdSenal::Rasgo(Rasgo::CambioCertificado), self.certificado);
        senales.fijar(
            IdSenal::Rasgo(Rasgo::CambioPermisosDeclarados),
            self.permisos_declarados,
        );
        senales.fijar(
            IdSenal::Rasgo(Rasgo::CambioPermisosConcedidos),
            self.permisos_concedidos,
        );
    }
}

impl Cronologia {
    fn anotar_accesos(&mut self, app: &ObservacionApp, ahora: Instante) {
        // Android retira los accesos al desinstalar: los de antes no son de esta instalación.
        if let Some(&hora) = app.instalacion.instalada.dato() {
            if self.instalada.is_some_and(|antes| antes != hora) {
                self.accesos.clear();
            }
            self.instalada = Some(hora);
        }
        for &capacidad in Capacidad::TODOS {
            let id = IdSenal::Capacidad(capacidad, Nivel::Concedido);
            match app.senales.valor(id) {
                Lectura::Ausente => {
                    let visto = AccesoVisto {
                        sin: Some(ahora),
                        con: None,
                    };
                    self.accesos.insert(capacidad, visto);
                }
                Lectura::Presente(()) => {
                    let visto = self.accesos.entry(capacidad).or_default();
                    // Con el reloj atrasado, la última vez sin él quedaría después: deja de servir.
                    visto.sin = visto.sin.filter(|sin| *sin <= ahora);
                    visto.con = visto.con.or(Some(ahora));
                }
                // No poder leerlo no es estar sin él.
                Lectura::NoComprobable(_) => {}
            }
        }
    }

    fn anotar_version(
        &mut self,
        app: &ObservacionApp,
        momento: Momento,
        ahora: Instante,
        anterior: Option<&RegistroApp>,
    ) {
        let (Some(antes), Some(&hoy)) = (
            anterior.and_then(|r| r.version_codigo),
            app.version_codigo.dato(),
        ) else {
            return;
        };
        // Después del primer aviso no se cambia por otro: si no, bastaría con volver a actualizar.
        let sin_avisos = |s: &SinAvisos| s.cambiaron_las_reglas.is_none();
        let sigue_limpia = self.sin_avisos.as_ref().is_some_and(sin_avisos);
        if antes == hoy || self.version.is_some() && !sigue_limpia {
            return;
        }
        let vista = self.vista.or(momento.anterior);
        let entre = Intervalo {
            no_antes: vista,
            no_despues: Some(ahora),
        };
        self.version = Some(match app.instalacion.actualizada.dato() {
            _ if momento.retrocede() => Intervalo::ABIERTO,
            // La hora de Android vale si cae entre las dos revisiones. Si no, el reloj cambió.
            Some(&hora) if Some(hora) < vista || hora > ahora => Intervalo::ABIERTO,
            Some(&hora) => Intervalo::en(hora),
            None => entre,
        });
    }

    fn anotar_instalacion(&mut self, app: &ObservacionApp, momento: Momento, nueva: bool) {
        let hora = app.instalacion.instalada.dato().copied();
        // Las que añade una actualización de Android traen una hora de fábrica.
        let sistema = app.senales.valor(IdSenal::Rasgo(Rasgo::AppDelSistema));
        if nueva && sistema == Lectura::Ausente {
            self.instalacion_falsa = hora.filter(|h| Some(*h) < momento.inventario);
        } else {
            self.instalacion_falsa = self.instalacion_falsa.filter(|h| Some(*h) == hora);
        }
    }

    fn anotar_avisos(&mut self, app: &ObservacionApp, ahora: Instante, r: &ResultadoReglas) {
        if r.hallazgos.is_empty() && !r.incompleto() {
            let sin_el =
                |c| app.senales.valor(IdSenal::Capacidad(c, Nivel::Concedido)) == Lectura::Ausente;
            self.sin_avisos = Some(SinAvisos {
                revision: ahora,
                version_reglas: r.version_reglas,
                cambiaron_las_reglas: None,
                accesos: (Capacidad::TODOS.iter().copied())
                    .filter(|&c| !sin_el(c))
                    .collect(),
            });
            self.dudosa = false;
        } else if let Some(antes) = &mut self.sin_avisos {
            let cambiaron = antes.version_reglas != r.version_reglas;
            antes.cambiaron_las_reglas.get_or_insert(cambiaron);
        } else if r.hallazgos.is_empty() {
            self.dudosa = true;
        }
    }
}

impl RegistroApp {
    /// Registro inicial a partir de una observación.
    pub fn nuevo(app: &ObservacionApp, hoy: Fecha) -> Self {
        let leer = |c, n| app.senales.valor(IdSenal::Capacidad(c, n)).comprobado();
        let permisos = Capacidad::TODOS.iter().map(|&c| {
            let guardado = PermisoGuardado {
                declarado: leer(c, Nivel::Declarado),
                concedido: leer(c, Nivel::Concedido),
            };
            (c, guardado)
        });
        Self {
            version_codigo: app.version_codigo.dato().copied(),
            certificados: app.certificados_sha256.dato().cloned(),
            instalador: app.instalador.dato().cloned(),
            origen: None,
            iniciadores: None,
            permisos: permisos.collect(),
            ultima_revision: hoy,
            cronologia: Cronologia::default(),
        }
    }

    /// Origen de fuera de Google Play que se vio antes en esta misma app. Los favorables no se recuerdan: una
    /// confirmación vieja no puede tranquilizar.
    pub fn origen_adverso(&self, app: &ObservacionApp) -> Option<&OrigenVisto> {
        self.origen
            .as_ref()
            .filter(|visto| visto.origen == Origen::Otro && visto.es_de(app))
    }

    /// Anota el origen de hoy. Si no se pudo confirmar, conserva el anterior con su fecha, salvo que la app ya no sea
    /// la misma.
    pub fn anotar_origen(
        &mut self,
        app: &ObservacionApp,
        origen: Origen,
        anterior: Option<&OrigenVisto>,
    ) {
        self.origen = match origen {
            Origen::Play | Origen::TiendaFabricante | Origen::Otro => Some(OrigenVisto {
                origen,
                certificados: app.certificados_sha256.dato().cloned(),
                fecha: self.ultima_revision,
            }),
            Origen::Desconocido | Origen::NoComprobable => {
                anterior.filter(|visto| visto.es_de(app)).cloned()
            }
        };
    }

    /// Anota quién la instaló hoy. Un origen favorable no se recuerda. Google Play confirmado, o que la app cambie de
    /// certificado, hacen olvidar lo anterior.
    pub fn anotar_iniciador(
        &mut self,
        app: &ObservacionApp,
        origen: Origen,
        anterior: Option<&Iniciadores>,
    ) {
        if origen == Origen::Play {
            self.iniciadores = None;
            return;
        }
        let anterior = anterior.filter(|i| misma_app(i.certificados.as_ref(), app));
        let hoy = IniciadorVisto::de(app, self.ultima_revision).filter(|_| origen == Origen::Otro);
        let leidos = app.certificados_sha256.dato().cloned();
        self.iniciadores = match (anterior.cloned(), hoy) {
            (None, None) => None,
            (None, Some(primero)) => Some(Iniciadores {
                certificados: leidos,
                primero,
                ultimo: None,
            }),
            (Some(mut antes), hoy) => {
                antes.certificados = leidos.or(antes.certificados);
                if let Some(hoy) = hoy
                    && !(antes.ultimo.is_none() && antes.primero.puede_ser(&hoy))
                {
                    antes.ultimo = Some(hoy);
                }
                Some(antes)
            }
        };
    }

    /// Anota cuándo pasó cada cosa. `anterior` es el registro de la revisión pasada, si es de la misma app.
    pub fn anotar_cronologia(
        &mut self,
        app: &ObservacionApp,
        momento: Momento,
        anterior: Option<&Self>,
        resultado: &ResultadoReglas,
    ) {
        let anterior = anterior.filter(|r| misma_app(r.vistos(), app));
        let mut c = anterior.map_or_else(Cronologia::default, |r| r.cronologia.clone());
        let valor = |rasgo| app.senales.valor(IdSenal::Rasgo(rasgo));
        if valor(Rasgo::SinIconoVisible) == Lectura::Ausente {
            c.con_icono = Some(momento.hoy);
        }
        if let Some(ahora) = momento.ahora {
            c.anotar_accesos(app, ahora);
            c.anotar_version(app, momento, ahora, anterior);
            c.anotar_instalacion(app, momento, anterior.is_none());
            c.anotar_avisos(app, ahora, resultado);
            c.vista = Some(ahora);
        }
        if let Some(hoy) = app.certificados_sha256.dato() {
            c.certificados = (self.certificados.as_ref() != Some(hoy)).then(|| hoy.clone());
        }
        self.cronologia = c;
    }

    /// Último día en que mostró su icono, si hoy no lo muestra. No se dice de una app del sistema ni de una desactivada.
    pub fn icono_retirado(&self, app: &ObservacionApp) -> Option<Fecha> {
        let valor = |rasgo| app.senales.valor(IdSenal::Rasgo(rasgo));
        let hoy_no = valor(Rasgo::SinIconoVisible) == Lectura::Presente(())
            && valor(Rasgo::AppDelSistema) == Lectura::Ausente
            && app.instalacion.habilitada == Lectura::Presente(true);
        (self.cronologia.con_icono).filter(|_| hoy_no && misma_app(self.vistos(), app))
    }

    /// Registro que reemplaza a uno dañado. Lo que podría ser un cambio perdido queda sin referencia, y por
    /// tanto no comprobable, hasta que la persona lo acepte.
    pub fn sin_confirmar(app: &ObservacionApp, hoy: Fecha) -> Self {
        let vacio = Self {
            version_codigo: None,
            certificados: None,
            instalador: None,
            origen: None,
            iniciadores: None,
            permisos: BTreeMap::new(),
            ultima_revision: hoy,
            cronologia: Cronologia::default(),
        };
        vacio.actualizar(app, hoy)
    }

    /// Certificados de la última revisión, los haya aceptado la persona o no.
    fn vistos(&self) -> Option<&BTreeSet<HuellaSha256>> {
        (self.cronologia.certificados.as_ref()).or(self.certificados.as_ref())
    }

    fn permiso(&self, capacidad: Capacidad) -> PermisoGuardado {
        self.permisos.get(&capacidad).copied().unwrap_or_default()
    }

    /// Compara la app con su registro.
    pub fn comparar(&self, app: &ObservacionApp) -> CambiosApp {
        let certificado = match (&self.certificados, &app.certificados_sha256) {
            (_, Lectura::NoComprobable(motivo)) => Lectura::NoComprobable(*motivo),
            (None, _) => Lectura::NoComprobable(Motivo::RegistroAusente),
            (Some(antes), Lectura::Presente(ahora)) if antes == ahora => Lectura::Ausente,
            (Some(_), Lectura::Presente(_) | Lectura::Ausente) => Lectura::Presente(()),
        };
        CambiosApp {
            certificado,
            permisos_declarados: self.accesos_nuevos(app, Nivel::Declarado, |p| p.declarado),
            permisos_concedidos: self.accesos_nuevos(app, Nivel::Concedido, |p| p.concedido),
        }
    }

    fn accesos_nuevos(
        &self,
        app: &ObservacionApp,
        nivel: Nivel,
        antes: fn(PermisoGuardado) -> Option<bool>,
    ) -> Valor {
        let mut sin_comprobar = None;
        for &capacidad in Capacidad::TODOS {
            let ahora = app.senales.valor(IdSenal::Capacidad(capacidad, nivel));
            match (antes(self.permiso(capacidad)), ahora) {
                (Some(false), Lectura::Presente(())) => return Lectura::Presente(()),
                (None, Lectura::Presente(())) => {
                    sin_comprobar = sin_comprobar.or(Some(Motivo::RegistroAusente));
                }
                // Si antes ya lo tenía, no puede ser nuevo aunque ahora no se lea.
                (Some(false) | None, Lectura::NoComprobable(motivo)) => {
                    sin_comprobar = sin_comprobar.or(Some(motivo));
                }
                _ => {}
            }
        }
        sin_comprobar.map_or(Lectura::Ausente, Lectura::NoComprobable)
    }

    /// Registro para la próxima revisión. Conserva como referencia lo que cambió y aún no se aceptó.
    pub fn actualizar(&self, app: &ObservacionApp, hoy: Fecha) -> Self {
        let nuevo = Self::nuevo(app, hoy);
        let fusionar = |antes: Option<bool>, ahora: Option<bool>| match (antes, ahora) {
            // Un acceso nuevo sigue siendo nuevo hasta que se acepte.
            (Some(false), Some(true)) => Some(false),
            // Sin referencia no se sabe si es nuevo, y sigue sin saberse hasta que se acepte.
            (None, Some(true)) => None,
            (_, Some(ahora)) => Some(ahora),
            (antes, None) => antes,
        };
        let permisos = nuevo.permisos.iter().map(|(&capacidad, ahora)| {
            let antes = self.permiso(capacidad);
            let guardado = PermisoGuardado {
                declarado: fusionar(antes.declarado, ahora.declarado),
                concedido: fusionar(antes.concedido, ahora.concedido),
            };
            (capacidad, guardado)
        });
        Self {
            version_codigo: nuevo.version_codigo.or(self.version_codigo),
            certificados: self.certificados.clone(),
            instalador: nuevo.instalador.or_else(|| self.instalador.clone()),
            origen: self.origen.clone(),
            iniciadores: self.iniciadores.clone(),
            permisos: permisos.collect(),
            ultima_revision: hoy,
            cronologia: self.cronologia.clone(),
        }
    }

    /// La persona reconoce lo que se le mostró, que pasa a ser la referencia. Lo que no se pudo leer entonces
    /// conserva la anterior.
    #[must_use]
    pub fn aceptar(&self, visto: &Self) -> Self {
        let mut aceptado = self.clone();
        if visto.certificados.is_some() {
            aceptado.certificados.clone_from(&visto.certificados);
        }
        for (&capacidad, ahora) in &visto.permisos {
            let guardado = aceptado.permisos.entry(capacidad).or_default();
            guardado.declarado = ahora.declarado.or(guardado.declarado);
            guardado.concedido = ahora.concedido.or(guardado.concedido);
        }
        aceptado
    }
}

#[cfg(test)]
mod tests {
    use super::RegistroApp;
    use crate::*;
    use std::collections::BTreeSet;

    const SMS: IdSenal = IdSenal::Capacidad(Capacidad::Sms, Nivel::Declarado);
    const FALLO: Valor = Lectura::NoComprobable(Motivo::ErrorLectura);
    const SI: Valor = Lectura::Presente(());

    fn hoy() -> Fecha {
        Fecha::desde_texto("2026-12-26").unwrap()
    }

    fn app(certificado: &str, sms: Valor) -> ObservacionApp {
        let mut senales = Senales::default();
        for &c in Capacidad::TODOS {
            senales.fijar(IdSenal::Capacidad(c, Nivel::Declarado), Lectura::Ausente);
            senales.fijar(IdSenal::Capacidad(c, Nivel::Concedido), Lectura::Ausente);
        }
        senales.fijar(SMS, sms);
        let huella = HuellaSha256::desde_hex(&certificado.repeat(64)).unwrap();
        ObservacionApp {
            paquete: Paquete::nuevo("pe.ejemplo.app").unwrap(),
            version_codigo: Lectura::Presente(1),
            etiqueta: Lectura::Ausente,
            instalador: Lectura::Ausente,
            iniciador: Lectura::NoComprobable(Motivo::NoInformada),
            certificados_anteriores: Lectura::Ausente,
            iniciador_certificados_sha256: Lectura::NoComprobable(Motivo::NoInformada),
            certificados_sha256: Lectura::Presente(BTreeSet::from([huella])),
            certificados_sha1: Lectura::NoComprobable(Motivo::ErrorLectura),
            senales,
            detalle: DetalleAccesos::default(),
            instalacion: InstalacionApp::default(),
            visible: crate::Visible::default(),
        }
    }

    #[test]
    fn sin_cambios_queda_ausente() {
        let base = RegistroApp::nuevo(&app("a", Lectura::Ausente), hoy());
        let cambios = base.comparar(&app("a", Lectura::Ausente));
        assert_eq!(cambios.certificado, Lectura::Ausente);
        assert_eq!(cambios.permisos_declarados, Lectura::Ausente);
        assert_eq!(cambios.permisos_concedidos, Lectura::Ausente);
    }

    #[test]
    fn un_cambio_se_informa_hasta_que_se_acepta() {
        let base = RegistroApp::nuevo(&app("a", Lectura::Ausente), hoy());
        let nueva = app("b", SI);
        let siguiente = base.actualizar(&nueva, hoy());
        for registro in [&base, &siguiente] {
            assert_eq!(registro.comparar(&nueva).certificado, SI);
            assert_eq!(registro.comparar(&nueva).permisos_declarados, SI);
        }
        let aceptado = siguiente.aceptar(&RegistroApp::nuevo(&nueva, hoy()));
        assert_eq!(aceptado.comparar(&nueva).certificado, Lectura::Ausente);
        assert_eq!(
            aceptado.comparar(&nueva).permisos_declarados,
            Lectura::Ausente
        );
    }

    #[test]
    fn una_lectura_fallida_no_borra_la_referencia_ni_aparece_como_segura() {
        let base = RegistroApp::nuevo(&app("a", Lectura::Ausente), hoy());
        let mut ilegible = app("a", FALLO);
        ilegible.certificados_sha256 = Lectura::NoComprobable(Motivo::ErrorLectura);
        assert_eq!(base.comparar(&ilegible).certificado, FALLO);
        assert_eq!(base.comparar(&ilegible).permisos_declarados, FALLO);
        let siguiente = base
            .actualizar(&ilegible, hoy())
            .aceptar(&RegistroApp::nuevo(&ilegible, hoy()));
        assert_eq!(siguiente.comparar(&app("b", SI)).certificado, SI);
        assert_eq!(siguiente.comparar(&app("b", SI)).permisos_declarados, SI);
    }

    #[test]
    fn lo_que_antes_no_se_pudo_leer_sigue_en_duda_hasta_aceptarlo() {
        let duda = Lectura::NoComprobable(Motivo::RegistroAusente);
        let ahora = app("a", SI);
        let mut ilegible = app("a", FALLO);
        ilegible.certificados_sha256 = Lectura::NoComprobable(Motivo::ErrorLectura);
        let mut registro = RegistroApp::nuevo(&ilegible, hoy());
        for _ in 0..3 {
            assert_eq!(registro.comparar(&ahora).permisos_declarados, duda);
            assert_eq!(registro.comparar(&ahora).certificado, duda);
            registro = registro.actualizar(&ahora, hoy());
        }
        let aceptado = registro.aceptar(&RegistroApp::nuevo(&ahora, hoy()));
        assert_eq!(
            aceptado.comparar(&ahora).permisos_declarados,
            Lectura::Ausente
        );
        assert_eq!(aceptado.comparar(&ahora).certificado, Lectura::Ausente);
    }

    #[test]
    fn un_acceso_retirado_y_vuelto_a_pedir_es_nuevo() {
        let base = RegistroApp::nuevo(&app("a", SI), hoy());
        let sin = base.actualizar(&app("a", Lectura::Ausente), hoy());
        assert_eq!(sin.comparar(&app("a", SI)).permisos_declarados, SI);
    }
}
