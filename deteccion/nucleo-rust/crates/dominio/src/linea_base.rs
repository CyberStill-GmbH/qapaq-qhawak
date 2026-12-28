//! Línea base mínima para reconocer cambios de una app entre revisiones.
//!
//! Un cambio detectado sigue informándose hasta que la persona lo acepta. Una lectura fallida nunca borra lo
//! que ya se sabía.

use std::collections::{BTreeMap, BTreeSet};

use crate::{
    Capacidad, Fecha, HuellaSha256, IdSenal, Lectura, Motivo, Nivel, ObservacionApp, Origen,
    Paquete, Rasgo, Senales, Valor,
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
}

/// Registros por paquete.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LineaBase {
    /// Un registro por app instalada.
    pub apps: BTreeMap<Paquete, RegistroApp>,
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
        };
        vacio.actualizar(app, hoy)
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
