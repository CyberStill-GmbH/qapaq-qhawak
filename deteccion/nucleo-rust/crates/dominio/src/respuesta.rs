//! Qué hacer con una app señalada, paso a paso, sin poner en peligro a la persona ni perder pruebas.
//!
//! Ningún camino empieza por desinstalar. Se llega a ese paso solo después de pedir ayuda o de avisar al banco, de
//! guardar la evidencia y de quitar los accesos.
//!
//! El paso pendiente no se guarda: es el primero sin hacer de los que pide el caso. Así, si se agrava, se piden los que
//! falten sin perder lo hecho.

use std::collections::BTreeSet;
use std::fmt;

use crate::catalogo::enumeracion;
use crate::{
    Capacidad, Fecha, Guia, HuellaSha256, IdRegla, Lectura, Origen, Paquete, Permisos,
    ReferenciaRegla, Valor,
};

enumeracion! {
    /// Camino de un caso. Ordenados de menos a más prudente.
    Ruta {
        Reconocer => "reconocer", "Preguntar primero si la persona la reconoce";
        Troyano => "troyano", "Posible troyano bancario";
        PedirAyuda => "pedir_ayuda", "Posible espionaje o vigilancia, o caso ambiguo";
    }
}

enumeracion! {
    /// Paso pendiente de un caso.
    Paso {
        Reconocer => "reconocer", "Decir si reconoces la app y si la necesitas";
        PedirAyuda => "pedir_ayuda", "Pedir ayuda a Seguridad desde otro teléfono. No desinstales la app todavía";
        CortarConexion => "cortar_conexion", "Activar el modo avión y apagar el wifi";
        LlamarAlBanco => "llamar_al_banco", "Llamar a tu banco desde otro teléfono";
        UsarOtroTelefono => "usar_otro_telefono", "Usar otro teléfono para el banco, las claves y hablar de esto";
        GuardarEvidencia => "guardar_evidencia", "Entregar a Seguridad los datos de la app, desde otro teléfono";
        QuitarAccesos => "quitar_accesos", "Quitarle la accesibilidad y la administración del dispositivo";
        Desinstalar => "desinstalar", "Desinstalarla con el diálogo de Android";
        Comprobar => "comprobar", "Comprobar que ya no está instalada";
        RecuperarCuentas => "recuperar_cuentas", "Cambiar las claves desde otro teléfono, revisar tus cuentas y volver a conectar este";
        Cerrado => "cerrado", "Nada pendiente";
    }
}

enumeracion! {
    /// Cómo terminó un caso.
    Cierre {
        Conservada => "conservada", "La persona decidió conservar la app";
        Retirada => "retirada", "La app ya no está instalada";
        Derivada => "derivada", "Seguridad sigue el caso con la persona. La app puede seguir instalada";
    }
}

impl Ruta {
    /// Camino que corresponde a una guía. Todo lo que no sea un troyano claro ni una simple duda pide ayuda primero.
    pub const fn de_guia(guia: Guia) -> Self {
        match guia {
            Guia::RevisarEnAjustes | Guia::ConfirmarSiLaReconoces => Self::Reconocer,
            Guia::CortarConexionYLlamarAlBanco => Self::Troyano,
            Guia::PedirAyudaAntesDeDesinstalar | Guia::Prudente => Self::PedirAyuda,
        }
    }
}

/// Lo que pide un caso. Un posible troyano que además puede ser espionaje necesita ayuda **y** avisar al banco.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Camino {
    ruta: Ruta,
    troyano: bool,
}

impl Camino {
    /// Un posible troyano nunca se queda en la simple duda.
    pub fn nuevo(ruta: Ruta, troyano: bool) -> Self {
        Self {
            ruta: if troyano {
                ruta.max(Ruta::Troyano)
            } else {
                ruta
            },
            troyano: troyano || ruta == Ruta::Troyano,
        }
    }

    /// Ruta.
    pub const fn ruta(self) -> Ruta {
        self.ruta
    }

    /// Hay que cortar la conexión y avisar al banco.
    pub const fn troyano(self) -> bool {
        self.troyano
    }

    /// Lo que piden los dos. Nunca rebaja ninguno.
    pub fn unir(self, otro: Self) -> Self {
        Self::nuevo(self.ruta.max(otro.ruta), self.troyano || otro.troyano)
    }
}

impl From<Ruta> for Camino {
    fn from(ruta: Ruta) -> Self {
        Self::nuevo(ruta, false)
    }
}

/// Lo mínimo para que Seguridad identifique la app aunque ya no esté. Sin nombre visible, contenido, uso ni otras apps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidencia {
    /// Día en que se observó.
    pub fecha: Fecha,
    /// Versión, si se pudo leer.
    pub version_codigo: Option<u64>,
    /// Certificados, si se pudieron leer.
    pub certificados: Option<BTreeSet<HuellaSha256>>,
    /// Instalador que declara Android, si consta.
    pub instalador: Option<Paquete>,
    /// Origen interpretado, o el último que se confirmó si ya no consta.
    pub origen: Origen,
    /// Accesos sensibles.
    pub permisos: Permisos,
    /// Reglas que la señalaron, sin repetir y en orden.
    pub reglas: BTreeSet<ReferenciaRegla>,
}

impl Evidencia {
    /// Añade reglas. De cada una se conserva la versión que ya estaba.
    pub fn sumar_reglas(&mut self, otras: impl IntoIterator<Item = ReferenciaRegla>) {
        for regla in otras {
            if !self.reglas.iter().any(|r| r.id == regla.id) {
                self.reglas.insert(regla);
            }
        }
    }
}

/// Lo último que se vio de la app, para saber si cambió después de cerrar el caso. La evidencia no sirve para eso: guarda
/// cómo estaba al abrirlo, antes de quitarle nada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observado {
    /// Versión, si se pudo leer alguna vez.
    pub version_codigo: Option<u64>,
    /// Certificados, si se pudieron leer alguna vez.
    pub certificados: Option<BTreeSet<HuellaSha256>>,
    /// Accesos sensibles.
    pub permisos: Permisos,
    /// Reglas que la señalaron, con su última versión.
    pub reglas: BTreeSet<ReferenciaRegla>,
    /// Reglas que quedaron detrás de otra más grave. Si un día aparecen solas, no son una novedad.
    pub detras: BTreeSet<IdRegla>,
}

impl From<&Evidencia> for Observado {
    fn from(evidencia: &Evidencia) -> Self {
        Self {
            version_codigo: evidencia.version_codigo,
            certificados: evidencia.certificados.clone(),
            permisos: evidencia.permisos.clone(),
            reglas: evidencia.reglas.clone(),
            detras: BTreeSet::new(),
        }
    }
}

impl Observado {
    /// ¿Hay algo nuevo? Cuentan otra versión, otro certificado, un acceso ganado y otra regla. No poder leer ahora un dato
    /// no cuenta. Sí cuenta un acceso que consta y nunca se había podido leer. Perder un acceso tampoco: es lo que se busca al responder.
    fn difiere(&self, ahora: &Self) -> bool {
        fn cambio<T: PartialEq>(antes: &Option<T>, ahora: &Option<T>) -> bool {
            matches!((antes, ahora), (Some(a), Some(b)) if a != b)
        }
        let ganado = |antes, ahora| ahora == Some(true) && antes != Some(true);
        let accesos = ahora.permisos.iter().any(|(capacidad, b)| {
            let a = self.permisos.get(capacidad).copied().unwrap_or_default();
            ganado(a.declarado, b.declarado) || ganado(a.concedido, b.concedido)
        });
        let reglas = ahora
            .reglas
            .iter()
            .any(|r| match self.reglas.iter().find(|v| v.id == r.id) {
                Some(vista) => vista.version != r.version,
                None => !self.detras.contains(&r.id),
            });
        accesos
            || reglas
            || cambio(&self.version_codigo, &ahora.version_codigo)
            || cambio(&self.certificados, &ahora.certificados)
    }

    /// Se queda con lo de ahora. Lo que no se pudo leer conserva el último dato.
    fn actualizar(&mut self, ahora: Self) {
        self.version_codigo = ahora.version_codigo.or(self.version_codigo);
        self.certificados = ahora.certificados.or(self.certificados.take());
        for (capacidad, b) in ahora.permisos {
            let a = self.permisos.entry(capacidad).or_default();
            a.declarado = b.declarado.or(a.declarado);
            a.concedido = b.concedido.or(a.concedido);
        }
        self.reglas
            .retain(|vista| ahora.reglas.iter().all(|r| r.id != vista.id));
        self.reglas.extend(ahora.reglas);
        self.detras.extend(ahora.detras);
    }

    /// Si Android no deja comprobarlo, vale lo que dice la persona. Si después consta que lo tiene, será una novedad.
    fn acceso_visto(&mut self, capacidad: Capacidad, valor: Valor, segun_la_persona: bool) {
        let visto = valor.comprobado().or(segun_la_persona.then_some(false));
        if let Some(concedido) = visto {
            self.permisos.entry(capacidad).or_default().concedido = Some(concedido);
        }
    }
}

/// Días que se guarda un caso cerrado. `None` lo guarda hasta que la persona lo borre o falte sitio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Caducidad(pub Option<u16>);

impl Caducidad {
    /// Propuesta para Seguridad, que todavía no la ha aprobado.
    pub const PROPUESTA: Self = Self(Some(90));
}

/// Algo que ocurrió. Lo que dice la persona y lo que se observa son eventos distintos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Evento {
    /// La persona la reconoce y la necesita.
    LaReconoce,
    /// No la reconoce, o no está segura.
    NoLaReconoce,
    /// Seguridad ya acompaña a la persona y acordaron seguir.
    AyudaRecibida,
    /// Cortó la conexión.
    ConexionCortada,
    /// Habló con su banco.
    BancoAvisado,
    /// Tiene otro teléfono a mano.
    OtroTelefonoListo,
    /// Seguridad tiene los datos de la app.
    EvidenciaEntregada,
    /// Se leyó si la app conserva sus accesos.
    AccesosObservados {
        /// Servicio de accesibilidad concedido.
        accesibilidad: Valor,
        /// Administración concedida.
        administrador: Valor,
        /// La persona dice haberlos quitado. Solo cuenta para lo que Android no dejó comprobar.
        segun_la_persona: bool,
    },
    /// El diálogo de Android se cerró. No dice si la desinstaló.
    DialogoCerrado,
    /// Se comprobó si sigue instalada: `Presente` significa que sí.
    PresenciaObservada(Valor),
    /// Revisó sus cuentas y cambió las claves.
    CuentasRevisadas,
    /// Decidió conservarla, ya con ayuda o con el banco avisado.
    Conservar,
    /// No puede seguir sola: la app se lo impide, no se deja comprobar o tiene dudas. Vale en cualquier paso.
    NecesitaAyuda,
    /// Seguridad se encarga de lo que falta, por ejemplo de restablecer el teléfono. Solo después de recibir ayuda.
    SeguridadSeEncarga,
}

/// El evento no corresponde al paso pendiente. El caso no cambia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventoFueraDeLugar;

impl fmt::Display for EventoFueraDeLugar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("el evento no corresponde al paso pendiente")
    }
}

impl std::error::Error for EventoFueraDeLugar {}

/// Respuesta a una app. Se puede abandonar en cualquier paso y seguir después.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caso {
    /// App.
    pub paquete: Paquete,
    /// Día en que se abrió.
    pub abierto: Fecha,
    /// Último día con un cambio.
    pub actualizado: Fecha,
    evidencia: Evidencia,
    visto: Observado,
    progreso: Progreso,
}

/// Partes de un caso que solo cambia la máquina.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progreso {
    /// Lo que pide el caso.
    pub camino: Camino,
    /// Pasos hechos, de los que se pueden dar por hechos.
    pub hechos: BTreeSet<Paso>,
    /// Cómo terminó, si está cerrado.
    pub cierre: Option<Cierre>,
    /// La última vez que se miró, no estaba instalada.
    pub retirada: bool,
    /// Se siguió adelante sin poder comprobar que perdió los accesos.
    pub accesos_sin_comprobar: bool,
    /// Veces que no se pudo quitar, desde la última ayuda.
    pub intentos: u8,
}

/// Intentos fallidos antes de volver a pedir ayuda.
const INTENTOS: u8 = 3;

impl Progreso {
    fn hecho(&self, paso: Paso) -> bool {
        self.hechos.contains(&paso)
    }

    /// Primer paso que falta. El orden es el de la prudencia: ayuda, banco, evidencia y solo entonces tocar la app.
    fn pendiente(&self) -> Paso {
        let (ruta, troyano) = (self.camino.ruta, self.camino.troyano);
        let quitar = !self.retirada;
        [
            (Paso::Reconocer, ruta == Ruta::Reconocer),
            (Paso::PedirAyuda, ruta != Ruta::Troyano),
            (Paso::CortarConexion, troyano),
            (Paso::LlamarAlBanco, troyano),
            (Paso::UsarOtroTelefono, ruta != Ruta::Troyano),
            (Paso::GuardarEvidencia, true),
            (Paso::QuitarAccesos, quitar),
            (Paso::Desinstalar, quitar),
            (Paso::Comprobar, quitar),
        ]
        .into_iter()
        .find(|(paso, hace_falta)| *hace_falta && !self.hecho(*paso))
        .map_or(Paso::RecuperarCuentas, |(paso, _)| paso)
    }

    fn coherente(&self) -> bool {
        let pendiente = self.pendiente();
        let admitidos = self
            .hechos
            .iter()
            .all(|p| !matches!(p, Paso::Comprobar | Paso::RecuperarCuentas | Paso::Cerrado));
        admitidos
            // Solo se toca la app con todo lo anterior hecho, y si ya no está no queda nada que tocar.
            && (!self.hecho(Paso::QuitarAccesos)
                || matches!(pendiente, Paso::Desinstalar | Paso::Comprobar))
            && (!self.hecho(Paso::Desinstalar) || pendiente == Paso::Comprobar)
            // Al agotarlos se vuelve a pedir ayuda, y de ahí solo se sale con ella.
            && (self.intentos < INTENTOS
                || self.intentos == INTENTOS
                    && pendiente == Paso::PedirAyuda
                    && self.cierre.is_none())
            && match self.cierre {
                None => true,
                Some(Cierre::Retirada) => self.retirada,
                Some(Cierre::Conservada) => !self.retirada,
                Some(Cierre::Derivada) => self.hecho(Paso::PedirAyuda),
            }
    }

    /// Hay que volver a mirar los accesos y a desinstalar.
    fn repetir_retirada(&mut self) {
        self.hechos.remove(&Paso::QuitarAccesos);
        self.hechos.remove(&Paso::Desinstalar);
    }

    fn pedir_ayuda(&mut self) {
        self.camino = self.camino.unir(Ruta::PedirAyuda.into());
        self.hechos.remove(&Paso::PedirAyuda);
        self.repetir_retirada();
    }

    /// No se pudo quitar. Si se repite, algo lo impide: hace falta alguien que mire el teléfono.
    fn fallo(&mut self) {
        self.repetir_retirada();
        self.intentos += 1;
        if self.intentos >= INTENTOS {
            self.pedir_ayuda();
        }
    }

    fn accesos(&mut self, paso: Paso, vistos: [Valor; 2], segun_la_persona: bool) {
        let comprobados = vistos.iter().all(|v| *v == Lectura::Ausente);
        if vistos.contains(&Lectura::Presente(())) {
            self.accesos_sin_comprobar = false;
            // Los recuperó, o la persona no consigue quitárselos. Solo mirar no cuenta.
            if paso == Paso::Desinstalar || segun_la_persona {
                self.fallo();
            }
        } else if paso == Paso::QuitarAccesos && (comprobados || segun_la_persona) {
            self.accesos_sin_comprobar = !comprobados;
            self.hechos.insert(paso);
        }
    }

    fn presencia(&mut self, paso: Paso, presencia: Valor) {
        match presencia {
            // Sigue pendiente: no saberlo no equivale a que ya no esté.
            Lectura::NoComprobable(_) => {}
            Lectura::Ausente => {
                self.retirada = true;
                self.repetir_retirada();
            }
            Lectura::Presente(()) => {
                self.retirada = false;
                // Sigue ahí después de desinstalarla, o ha vuelto.
                if matches!(paso, Paso::Comprobar | Paso::RecuperarCuentas) {
                    self.fallo();
                }
            }
        }
    }
}

impl Caso {
    /// Abre un caso en el primer paso de su camino.
    pub fn abrir(paquete: Paquete, camino: Camino, evidencia: Evidencia, hoy: Fecha) -> Self {
        Self {
            paquete,
            abierto: hoy,
            actualizado: hoy,
            visto: Observado::from(&evidencia),
            evidencia,
            progreso: Progreso {
                camino,
                hechos: BTreeSet::new(),
                cierre: None,
                retirada: false,
                accesos_sin_comprobar: false,
                intentos: 0,
            },
        }
    }

    /// Recupera un caso guardado. `None` si sus partes no son coherentes entre sí.
    pub fn restaurar(
        paquete: Paquete,
        (abierto, actualizado): (Fecha, Fecha),
        (evidencia, visto): (Evidencia, Observado),
        progreso: Progreso,
    ) -> Option<Self> {
        progreso.coherente().then_some(Self {
            paquete,
            abierto,
            actualizado,
            evidencia,
            visto,
            progreso,
        })
    }

    /// Paso pendiente.
    pub fn paso(&self) -> Paso {
        if self.progreso.cierre.is_some() {
            Paso::Cerrado
        } else {
            self.progreso.pendiente()
        }
    }

    /// Estado de la máquina.
    pub const fn progreso(&self) -> &Progreso {
        &self.progreso
    }

    /// Datos de la app. Se toman al abrir el caso, antes de tocar nada.
    pub const fn evidencia(&self) -> &Evidencia {
        &self.evidencia
    }

    /// Está cerrado y pasó su plazo. Un reloj atrasado no lo vence.
    pub fn caducado(&self, caducidad: Caducidad, hoy: Fecha) -> bool {
        self.progreso.cierre.is_some()
            && caducidad
                .0
                .is_some_and(|dias| hoy.dias_desde(self.actualizado) >= i64::from(dias))
    }

    /// Lo último que se vio de la app.
    pub const fn visto(&self) -> &Observado {
        &self.visto
    }

    /// Anota lo que ve una revisión. Vale también con el caso cerrado, y no alarga su plazo.
    pub fn observar(&mut self, ahora: Observado) {
        self.visto.actualizar(ahora);
    }

    /// Anota solo los accesos que perdió, cuando ninguna regla la señala. Así cuenta si después los recupera.
    pub fn anotar_perdidos(&mut self, permisos: &Permisos) {
        for (capacidad, ahora) in permisos {
            let visto = self.visto.permisos.entry(*capacidad).or_default();
            if ahora.declarado == Some(false) {
                visto.declarado = ahora.declarado;
            }
            if ahora.concedido == Some(false) {
                visto.concedido = ahora.concedido;
            }
        }
    }

    /// Está cerrado, pero lo que se decidió ya no vale: cambió algo, la app ha vuelto, o lo que hoy se comprueba en ella
    /// pide más que entonces, aunque la regla sea la misma.
    pub fn debe_reabrirse(&self, ahora: &Observado, camino: Camino) -> bool {
        match self.progreso.cierre {
            None => false,
            Some(Cierre::Retirada) => true,
            Some(Cierre::Conservada | Cierre::Derivada) => {
                let cerrado = self.progreso.camino;
                self.visto.difiere(ahora) || cerrado.unir(camino) != cerrado
            }
        }
    }

    /// Añade lo que otra revisión supo después: reglas nuevas y datos que faltaban. No reemplaza nada. Si Seguridad ya
    /// tenía la evidencia, hay que volver a entregarla.
    pub fn completar_evidencia(&mut self, otra: Evidencia, hoy: Fecha) {
        let mut nueva = self.evidencia.clone();
        nueva.sumar_reglas(otra.reglas);
        nueva.version_codigo = nueva.version_codigo.or(otra.version_codigo);
        nueva.certificados = nueva.certificados.or(otra.certificados);
        nueva.instalador = nueva.instalador.or(otra.instalador);
        for (capacidad, ahora) in otra.permisos {
            let guardado = nueva.permisos.entry(capacidad).or_default();
            guardado.declarado = guardado.declarado.or(ahora.declarado);
            guardado.concedido = guardado.concedido.or(ahora.concedido);
        }
        if nueva.origen == Origen::Desconocido {
            nueva.origen = otra.origen;
        }
        if nueva != self.evidencia {
            self.evidencia = nueva;
            self.actualizado = hoy;
            if self.progreso.cierre.is_none() {
                self.progreso.hechos.remove(&Paso::GuardarEvidencia);
                self.progreso.repetir_retirada();
            }
        }
    }

    /// Aplica un evento. Si no corresponde al paso, el caso queda igual.
    pub fn aplicar(&mut self, evento: Evento, hoy: Fecha) -> Result<(), EventoFueraDeLugar> {
        let mut nuevo = self.progreso.clone();
        transitar(&mut nuevo, self.paso(), evento)?;
        if let Evento::AccesosObservados {
            accesibilidad,
            administrador,
            segun_la_persona,
        } = evento
        {
            self.visto
                .acceso_visto(Capacidad::Accesibilidad, accesibilidad, segun_la_persona);
            self.visto
                .acceso_visto(Capacidad::Administrador, administrador, segun_la_persona);
        }
        self.cambiar(nuevo, hoy);
        Ok(())
    }

    /// Una revisión posterior encontró algo que pide más prudencia. Nunca quita pasos ni olvida la ayuda, el banco o la
    /// evidencia. Los accesos y la desinstalación se vuelven a mirar.
    pub fn agravar(&mut self, camino: Camino, hoy: Fecha) {
        let mut nuevo = self.progreso.clone();
        nuevo.camino = nuevo.camino.unir(camino);
        if nuevo.cierre.is_some() || nuevo.camino == self.progreso.camino {
            return;
        }
        // Quien no la reconoce ya necesitaba ayuda, y no la pierde porque ahora parezca un troyano.
        if nuevo.hecho(Paso::Reconocer) || nuevo.hecho(Paso::PedirAyuda) {
            nuevo.camino = nuevo.camino.unir(Ruta::PedirAyuda.into());
        }
        // La ayuda que se acordó para una duda no vale para un posible espionaje.
        if camino.ruta == Ruta::PedirAyuda && self.progreso.camino.ruta != Ruta::PedirAyuda {
            nuevo.hechos.remove(&Paso::PedirAyuda);
        }
        nuevo.repetir_retirada();
        self.cambiar(nuevo, hoy);
    }

    fn cambiar(&mut self, nuevo: Progreso, hoy: Fecha) {
        if nuevo != self.progreso {
            self.progreso = nuevo;
            self.actualizado = hoy;
        }
    }
}

fn transitar(p: &mut Progreso, paso: Paso, evento: Evento) -> Result<(), EventoFueraDeLugar> {
    match (paso, evento) {
        (Paso::Cerrado, _) => return Err(EventoFueraDeLugar),
        (_, Evento::PresenciaObservada(presencia)) => p.presencia(paso, presencia),
        (_, Evento::NecesitaAyuda) => p.pedir_ayuda(),
        (Paso::Reconocer, Evento::LaReconoce) => {
            p.cierre = Some(if p.retirada {
                Cierre::Retirada
            } else {
                Cierre::Conservada
            });
        }
        (Paso::PedirAyuda, Evento::AyudaRecibida) => {
            p.intentos = 0;
            p.hechos.insert(paso);
        }
        // Mientras llega la ayuda no hay que dejar al troyano conectado ni al banco sin avisar.
        (Paso::PedirAyuda, Evento::ConexionCortada) if p.camino.troyano => {
            p.hechos.insert(Paso::CortarConexion);
        }
        (Paso::PedirAyuda, Evento::BancoAvisado) if p.camino.troyano => {
            p.hechos.insert(Paso::LlamarAlBanco);
        }
        (Paso::Reconocer, Evento::NoLaReconoce)
        | (Paso::CortarConexion, Evento::ConexionCortada)
        | (Paso::LlamarAlBanco, Evento::BancoAvisado)
        | (Paso::UsarOtroTelefono, Evento::OtroTelefonoListo)
        | (Paso::GuardarEvidencia, Evento::EvidenciaEntregada)
        | (Paso::Desinstalar, Evento::DialogoCerrado) => {
            p.hechos.insert(paso);
        }
        (
            Paso::QuitarAccesos | Paso::Desinstalar,
            Evento::AccesosObservados {
                accesibilidad,
                administrador,
                segun_la_persona,
            },
        ) => p.accesos(paso, [accesibilidad, administrador], segun_la_persona),
        (Paso::RecuperarCuentas, Evento::CuentasRevisadas) => p.cierre = Some(Cierre::Retirada),
        // Estos pasos van después de la ayuda y del banco, si el caso los pide.
        (
            Paso::UsarOtroTelefono
            | Paso::GuardarEvidencia
            | Paso::QuitarAccesos
            | Paso::Desinstalar
            | Paso::Comprobar,
            Evento::Conservar,
        ) if !p.retirada => p.cierre = Some(Cierre::Conservada),
        (
            Paso::UsarOtroTelefono
            | Paso::GuardarEvidencia
            | Paso::QuitarAccesos
            | Paso::Desinstalar
            | Paso::Comprobar
            | Paso::RecuperarCuentas,
            Evento::SeguridadSeEncarga,
        ) if p.hecho(Paso::PedirAyuda) => p.cierre = Some(Cierre::Derivada),
        _ => return Err(EventoFueraDeLugar),
    }
    Ok(())
}
