//! Qué hacer con una app señalada, paso a paso, sin poner en peligro a la persona ni perder pruebas.
//!
//! Ningún camino empieza por desinstalar. Se llega a ese paso solo después de pedir ayuda o de avisar al banco, de decidir
//! sobre la evidencia y de quitar los accesos.
//!
//! El paso pendiente no se guarda: es el primero sin hacer de los que pide el caso. Así, si se agrava, se piden los que
//! falten sin perder lo hecho.

use std::collections::BTreeSet;
use std::fmt;

use crate::catalogo::enumeracion;
use crate::{
    AccesoRetirable, Capacidad, Fecha, Guia, HuellaSha256, IdRegla, Lectura, Origen, Paquete,
    Permisos, ReferenciaRegla, Valor,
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
        QuienLaPidio => "quien_la_pidio", "Decir si alguien te pidió instalarla, o está conectado ahora, y quién";
        PedirAyuda => "pedir_ayuda", "Pedir ayuda a Seguridad desde otro teléfono. No desinstales la app todavía";
        CortarConexion => "cortar_conexion", "Activar el modo avión y apagar el wifi";
        LlamarAlBanco => "llamar_al_banco", "Llamar a tu banco desde otro teléfono, al número de tu tarjeta. No al que te dieron en una llamada o un mensaje";
        UsarOtroTelefono => "usar_otro_telefono", "Usar otro teléfono para el banco, las claves y hablar de esto";
        GuardarEvidencia => "guardar_evidencia", "Decidir si guardas los datos de la app para entregárselos a Seguridad. Puedes saltarlo";
        QuitarAccesos => "quitar_accesos", "Quitarle los accesos, uno por uno y en orden";
        Desinstalar => "desinstalar", "Desinstalarla con el diálogo de Android";
        Comprobar => "comprobar", "Comprobar que ya no está instalada";
        RecuperarCuentas => "recuperar_cuentas", "Cambiar tus claves y revisar tus cuentas desde otro teléfono";
        Cerrado => "cerrado", "Este caso está cerrado. Solo trata de esta app";
    }
}

enumeracion! {
    /// Cómo terminó un caso.
    Cierre {
        Conservada => "conservada", "La persona decidió conservar la app";
        Retirada => "retirada", "La app ya no está instalada";
        Desactivada => "desactivada", "La desactivaste. Venía con el teléfono y sigue en él, sin funcionar";
        SinComprobar => "sin_comprobar", "Nos dijiste que la quitaste, y no se pudo comprobar";
        Derivada => "derivada", "Seguridad sigue el caso con la persona. La app puede seguir instalada";
    }
}

enumeracion! {
    /// Quién pidió instalar una app que la persona reconoce. A la víctima de una llamada falsa le hicieron instalarla: la
    /// reconoce.
    Quien {
        Nadie => "nadie", "Nadie. La instalé yo, por mi cuenta, y nadie está conectado";
        AlguienConocido => "alguien_conocido", "Alguien que conozco";
        MiTrabajo => "mi_trabajo", "Mi trabajo";
        Desconocido => "desconocido", "Alguien que no conozco, o que dijo ser del banco o de soporte";
        NoEstaSegura => "no_esta_segura", "No estoy segura o seguro";
    }
}

enumeracion! {
    /// Por qué no se puede seguir en el teléfono.
    MotivoBloqueo {
        Intentos => "intentos", "Se intentó tres veces y no se pudo quitar";
        DuenaDelDispositivo => "duena_del_dispositivo", "Administra todo el teléfono, y Android no deja quitarla";
        DelSistema => "del_sistema", "Venía con el teléfono y no se puede desinstalar";
        OtroPerfil => "otro_perfil", "Está en otro perfil, que Qhawak no puede ver";
    }
}

enumeracion! {
    /// Lo que hay que tener delante mientras se da un paso.
    AvisoPlan {
        PodrianNotarlo => "podrian_notarlo", "Si alguien te vigila, puede notar este paso. Hazlo cuando te sientas a salvo";
        OtraVia => "otra_via", "Si no tienes otro teléfono, pide prestado uno a alguien de confianza o ve a una agencia de tu banco o financiera";
        NoUsarElBanco => "no_usar_el_banco", "No uses apps bancarias ni escribas claves en este teléfono";
        SeguirSinConexion => "seguir_sin_conexion", "Mantén este teléfono sin conexión";
        Reconectar => "reconectar", "Vuelve a conectar este teléfono solo después de cambiar las claves";
        Cuelga => "cuelga", "Si hay alguien al teléfono contigo, o manejando tu pantalla, cuelga ahora";
        SiLaNecesitas => "si_la_necesitas", "Si usas esta app para leer la pantalla o manejar el teléfono, no la apagues: pide ayuda a Seguridad o elige conservarla";
        PodrasConservarla => "podras_conservarla", "Si la pusiste tú y la necesitas, como un control parental, díselo a Seguridad. Después podrás conservarla";
        ConfirmaConTuTrabajo => "confirma_con_tu_trabajo", "Pregunta en tu trabajo si es suya, por un contacto que ya tenías. No uses el que te dio quien te pidió instalarla";
        ClavesCompartidas => "claves_compartidas", "Si alguien conoce tus claves o comparte tus cuentas, puede notar el cambio. Decídelo antes con quien te ayuda";
        CambiarClaves => "cambiar_claves", "Cambia tus claves desde otro teléfono, aunque la app siga aquí";
        EvidenciaSePierde => "evidencia_se_pierde", "Si lo saltas y desinstalas, Seguridad no podrá ver esos datos";
        SeGuardaAqui => "se_guarda_aqui", "Para continuar después, Qhawak guarda en este teléfono el nombre de la app, su firma, su versión, sus accesos, los avisos y por dónde vas. Quien use este teléfono podría verlo. Puedes seguir sin guardarlo o borrarlo cuando quieras";
        NoPuedesDesinstalarla => "no_puedes_desinstalarla", "Venía con el teléfono: intenta desactivarla en su ficha";
    }
}

enumeracion! {
    /// Preguntas que van junto al paso y no impiden seguir.
    PreguntaPlan {
        Teme => "teme", "¿Temes por tu seguridad si alguien nota lo que haces en este teléfono? Si dices que sí, no queda guardado aquí";
        HayAlguien => "hay_alguien", "¿Hay alguien al teléfono contigo, o manejando tu pantalla, ahora mismo?";
    }
}

enumeracion! {
    /// Lo último que queda si la app no se deja quitar. Siempre con Seguridad acompañando.
    UltimoRecurso {
        ModoSeguro => "modo_seguro", "Arrancar en modo seguro. Cambia en cada fabricante: Seguridad te dirá cómo";
        Restablecer => "restablecer", "Restablecer el teléfono. Borra todo lo que tiene: fotos, mensajes y apps. Restaurar después una copia puede traer la app de vuelta";
    }
}

/// Qué enseñar ahora. Se calcula: no se guarda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// Paso pendiente.
    pub paso: Paso,
    /// Los que se pueden dar también ahora, sin esperar al pendiente.
    pub tambien: Vec<Paso>,
    /// Lo que hay que decir junto al paso, y antes de él.
    pub avisos: BTreeSet<AvisoPlan>,
    /// Preguntar si teme por su seguridad. No impide seguir: sin respuesta se actúa como si temiera. Si contesta que sí, la
    /// interfaz deja de preguntar mientras siga abierta, sin guardarlo.
    pub preguntar_si_teme: bool,
    /// Falta preguntar si hay alguien al teléfono o manejando la pantalla ahora. Tampoco impide seguir.
    pub preguntar_si_hay_alguien: bool,
    /// Ya se puede elegir conservarla.
    pub puede_conservarla: bool,
    /// No se puede seguir en el teléfono, y por qué.
    pub bloqueo: Option<MotivoBloqueo>,
    /// Solo con el caso bloqueado y la ayuda ya recibida.
    pub ultimo_recurso: &'static [UltimoRecurso],
}

/// Cómo está cada acceso que se retira, según lo último que se miró.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccesosVistos {
    /// Servicio de accesibilidad autorizado.
    pub accesibilidad: Valor,
    /// Administradora del teléfono.
    pub administrador: Valor,
    /// Lee las notificaciones.
    pub notificaciones: Valor,
    /// Se muestra sobre otras apps.
    pub superposicion: Valor,
}

impl AccesosVistos {
    /// Cómo está uno.
    pub const fn valor(&self, acceso: AccesoRetirable) -> Valor {
        match acceso {
            AccesoRetirable::Accesibilidad => self.accesibilidad,
            AccesoRetirable::Administrador => self.administrador,
            AccesoRetirable::Notificaciones => self.notificaciones,
            AccesoRetirable::Superposicion => self.superposicion,
        }
    }

    fn obligatorios(&self) -> impl Iterator<Item = Valor> + '_ {
        let hacen_falta = AccesoRetirable::TODOS.iter().filter(|a| a.obligatorio());
        hacen_falta.map(|&a| self.valor(a))
    }
}

/// Acceso que hay que retirar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccesoPorQuitar {
    /// Cuál.
    pub acceso: AccesoRetirable,
    /// `false`: no se pudo leer. Hay que decir «compruébalo tú».
    pub comprobado: bool,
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

/// Datos que la persona acepta guardar para Seguridad. Lo mínimo para que identifique la app aunque ya no esté. Sin nombre visible, contenido, uso ni otras apps.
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

/// Lo imprescindible para continuar y para saber si cambió después de cerrar el caso. La evidencia no sirve para eso:
/// guarda cómo estaba antes de quitarle nada, y puede no haberla.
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
    /// Certificados que tuvo antes. Cambiar de firma no puede borrar de quién era.
    pub anteriores: BTreeSet<HuellaSha256>,
    /// Alguna versión pedía instalar apps, aunque la de ahora no.
    pub pudo_instalar: bool,
}

/// Certificados anteriores que se recuerdan.
const ANTERIORES: usize = 16;

impl Observado {
    /// Añade reglas que la señalaron antes. De cada una se conserva la versión que ya estaba.
    pub fn sumar_reglas(&mut self, otras: impl IntoIterator<Item = ReferenciaRegla>) {
        for regla in otras {
            if !self.reglas.iter().any(|r| r.id == regla.id) {
                self.reglas.insert(regla);
            }
        }
    }

    /// Conserva lo que ya se sabía de sus firmas y de si podía instalar.
    pub fn recordar(&mut self, antes: &Self) {
        let mut todo = antes.clone();
        todo.actualizar(self.clone());
        self.anteriores = todo.anteriores;
        self.pudo_instalar = todo.pudo_instalar;
    }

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
        let pedia = |p: &Permisos| {
            let instalar = p.get(&Capacidad::InstalarApps);
            instalar.is_some_and(|p| p.declarado == Some(true) || p.concedido == Some(true))
        };
        self.pudo_instalar |=
            ahora.pudo_instalar || pedia(&self.permisos) || pedia(&ahora.permisos);
        self.anteriores.extend(ahora.anteriores);
        if let (Some(antes), Some(hoy)) = (&self.certificados, &ahora.certificados) {
            self.anteriores.extend(antes.difference(hoy).cloned());
        }
        while self.anteriores.len() > ANTERIORES {
            self.anteriores.pop_last();
        }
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
    /// La persona la reconoce y la necesita. Todavía no cierra nada.
    LaReconoce,
    /// Dijo quién le pidió instalarla.
    LaPidio(Quien),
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
    /// No tiene otro teléfono.
    SinOtroTelefono,
    /// Si teme por su seguridad. Se puede contestar en cualquier paso, y cambiar. Solo se guarda que no teme: que sí, nunca
    /// queda escrito, porque quien vigila podría leerlo.
    Teme(bool),
    /// Si hay alguien al teléfono, o manejando la pantalla, ahora mismo.
    HayAlguien(bool),
    /// Sabe que el caso queda guardado en el teléfono y lo acepta.
    AceptaGuardar,
    /// Seguridad tiene los datos de la app. Antes hay que guardarlos.
    EvidenciaEntregada,
    /// No quiere guardar ni entregar los datos. Los que hubiera se borran.
    EvidenciaOmitida,
    /// Se leyó si la app conserva sus accesos.
    AccesosObservados {
        /// Los cuatro.
        vistos: AccesosVistos,
        /// La persona dice haberlos quitado. Solo cuenta para lo que Android no dejó comprobar.
        segun_la_persona: bool,
    },
    /// El diálogo de Android se cerró. No dice si la desinstaló.
    DialogoCerrado,
    /// Se comprobó si sigue instalada: `Presente` significa que sí.
    PresenciaObservada(Valor),
    /// No se puede comprobar si sigue, y la persona dice que la desinstaló. Permite seguir, no darla por retirada.
    DiceQueNoEsta,
    /// Venía con el teléfono, y Android dice que está desactivada.
    ConstaDesactivada,
    /// Se sabe que no se podrá quitar desde aquí.
    NoSePuede(MotivoBloqueo),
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
    evidencia: Option<Evidencia>,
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
    /// Dijo que la reconoce, o quiere conservarla, y falta saber quién se la pidió.
    pub reconocida: bool,
    /// Un desconocido la guio, o hubo alguien conectado. No se olvida: con eso no se puede conservar la app.
    pub guiada: bool,
    /// Hay alguien conectado, o un desconocido la guio: cortar la conexión va antes que la ayuda. `None` si no contestó.
    pub conectado: Option<bool>,
    /// Dijo que se la pidió su trabajo.
    pub del_trabajo: bool,
    /// Dijo que no teme por su seguridad. `false` si teme o no contestó: no se distinguen a propósito.
    pub sin_temor: bool,
    /// No tiene otro teléfono.
    pub sin_otro_telefono: bool,
    /// Por qué no se puede seguir en el teléfono. No se olvida al recibir ayuda.
    pub bloqueo: Option<MotivoBloqueo>,
    /// La persona dice que la desinstaló, y no se pudo comprobar.
    pub retirada_sin_comprobar: bool,
    /// Venía con el teléfono. Que falte en la lista no significa que ya no esté.
    pub del_sistema: bool,
    /// No se pudo saber si venía con el teléfono.
    pub sistema_sin_saber: bool,
    /// Venía con el teléfono y consta desactivada.
    pub desactivada: bool,
    /// Puede haber alguien vigilando, y hay que decir que el caso queda guardado.
    pub avisar_guardado: bool,
    /// Sabe que el caso queda guardado.
    pub acepta_guardar: bool,
}

/// Intentos fallidos antes de volver a pedir ayuda.
const INTENTOS: u8 = 3;

impl Progreso {
    /// Sin nada hecho.
    pub const fn nuevo(camino: Camino) -> Self {
        Self {
            camino,
            hechos: BTreeSet::new(),
            cierre: None,
            retirada: false,
            accesos_sin_comprobar: false,
            intentos: 0,
            reconocida: false,
            guiada: false,
            conectado: None,
            del_trabajo: false,
            sin_temor: false,
            sin_otro_telefono: false,
            bloqueo: None,
            retirada_sin_comprobar: false,
            del_sistema: false,
            sistema_sin_saber: false,
            desactivada: false,
            avisar_guardado: false,
            acepta_guardar: false,
        }
    }

    /// Puede haber alguien que note lo que haga: todo menos un troyano sin más.
    fn pueden_notarlo(&self) -> bool {
        self.camino.ruta != Ruta::Troyano
    }

    /// Ayuda, banco y conexión que faltan, en el orden en que conviene darlos. El temor solo cambia el orden: los tres se
    /// pueden dar siempre, sin esperar a los otros.
    fn proteccion(&self) -> Vec<Paso> {
        use Paso::{CortarConexion, LlamarAlBanco, PedirAyuda};
        let orden = if !self.pueden_notarlo() {
            [CortarConexion, LlamarAlBanco, PedirAyuda]
        } else if !self.sin_temor {
            // Cortar la conexión es lo que más se nota.
            [PedirAyuda, LlamarAlBanco, CortarConexion]
        } else if self.conectado == Some(true) {
            [CortarConexion, LlamarAlBanco, PedirAyuda]
        } else {
            [PedirAyuda, CortarConexion, LlamarAlBanco]
        };
        let hace_falta = |p: &Paso| match p {
            PedirAyuda => self.pueden_notarlo(),
            _ => self.camino.troyano,
        };
        (orden.into_iter())
            .filter(|p| hace_falta(p) && !self.hecho(*p))
            .collect()
    }

    /// Lo que falta para proteger a la persona si hay varias apps. Un paso está hecho solo si lo está en todas las que lo
    /// piden: una llamada al banco de hace semanas, por otra app, no vale para esta.
    pub(crate) fn proteccion_de_varias(todos: &[&Self]) -> Vec<Paso> {
        let faltan: BTreeSet<Paso> = todos.iter().flat_map(|p| p.proteccion()).collect();
        let mut junto = Self::nuevo(Ruta::Troyano.into());
        for p in todos {
            junto.camino = junto.camino.unir(p.camino);
        }
        // Basta con que en una tema, o no haya contestado.
        junto.sin_temor = todos.iter().all(|p| p.sin_temor || !p.pueden_notarlo());
        junto.conectado = todos.iter().filter_map(|p| p.conectado).max();
        let orden = junto.proteccion().into_iter();
        orden.filter(|p| faltan.contains(p)).collect()
    }

    /// Después de la ayuda y del banco, si el caso los pide.
    fn se_puede_conservar(&self, paso: Paso) -> bool {
        !self.retirada
            && matches!(
                paso,
                Paso::UsarOtroTelefono
                    | Paso::GuardarEvidencia
                    | Paso::QuitarAccesos
                    | Paso::Desinstalar
                    | Paso::Comprobar
            )
    }

    fn motivo_de_bloqueo(&self) -> Option<MotivoBloqueo> {
        // Los casos guardados antes de que existiera el motivo solo cuentan los intentos.
        (self.bloqueo).or((self.intentos >= INTENTOS).then_some(MotivoBloqueo::Intentos))
    }

    fn hecho(&self, paso: Paso) -> bool {
        self.hechos.contains(&paso)
    }

    /// Primer paso que falta. El orden es el de la prudencia: ayuda y banco, evidencia y solo entonces tocar la app.
    fn pendiente(&self) -> Paso {
        if self.reconocida {
            Paso::QuienLaPidio
        } else {
            self.por_hacer()
        }
    }

    fn por_hacer(&self) -> Paso {
        if self.camino.ruta == Ruta::Reconocer && !self.hecho(Paso::Reconocer) {
            return Paso::Reconocer;
        }
        if let Some(paso) = self.proteccion().first() {
            return *paso;
        }
        let quitar = !self.retirada;
        [
            (Paso::UsarOtroTelefono, self.pueden_notarlo()),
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
        let pendiente = self.por_hacer();
        let admitidos = self.hechos.iter().all(|p| {
            !matches!(
                p,
                Paso::QuienLaPidio | Paso::Comprobar | Paso::RecuperarCuentas | Paso::Cerrado
            )
        });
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
            && (!self.reconocida || self.cierre.is_none())
            && (self.bloqueo.is_none() || self.camino.ruta == Ruta::PedirAyuda)
            && (!self.retirada_sin_comprobar || self.retirada)
            && (!self.desactivada || self.del_sistema && self.retirada_sin_comprobar)
            && (!self.del_sistema || !self.retirada || self.retirada_sin_comprobar)
            && match self.cierre {
                None => true,
                Some(Cierre::Retirada) => self.retirada && !self.retirada_sin_comprobar,
                Some(Cierre::SinComprobar) => self.retirada_sin_comprobar && !self.desactivada,
                Some(Cierre::Desactivada) => self.desactivada,
                Some(Cierre::Conservada) => !self.retirada,
                Some(Cierre::Derivada) => self.hecho(Paso::PedirAyuda),
            }
    }

    fn sin_bloqueo(&mut self) {
        self.bloqueo = None;
        self.intentos = 0;
    }

    /// Hay que volver a mirar los accesos y a desinstalar.
    fn repetir_retirada(&mut self) {
        self.hechos.remove(&Paso::QuitarAccesos);
        self.hechos.remove(&Paso::Desinstalar);
    }

    /// Cómo termina una app que ya no se ve.
    const fn cierre_sin_ella(&self) -> Cierre {
        if self.desactivada {
            Cierre::Desactivada
        } else if self.retirada_sin_comprobar {
            Cierre::SinComprobar
        } else {
            Cierre::Retirada
        }
    }

    fn pedir_ayuda(&mut self) {
        self.reconocida = false;
        // Pide ayuda: va lo primero. Cortar la conexión sigue a la vista.
        self.conectado = self.conectado.map(|_| false);
        self.camino = self.camino.unir(Ruta::PedirAyuda.into());
        self.hechos.remove(&Paso::PedirAyuda);
        self.repetir_retirada();
    }

    /// No se pudo quitar. Si se repite, algo lo impide: hace falta alguien que mire el teléfono.
    fn fallo(&mut self) {
        self.repetir_retirada();
        self.intentos += 1;
        if self.intentos >= INTENTOS {
            self.bloqueo.get_or_insert(MotivoBloqueo::Intentos);
            self.pedir_ayuda();
        }
    }

    fn accesos(&mut self, paso: Paso, vistos: &AccesosVistos, segun_la_persona: bool) {
        let comprobados = vistos.obligatorios().all(|v| v == Lectura::Ausente);
        if vistos.obligatorios().any(|v| v == Lectura::Presente(())) {
            self.accesos_sin_comprobar = false;
            // Los recuperó, o la persona no consigue quitárselos. Solo mirar no cuenta.
            if paso == Paso::Desinstalar || segun_la_persona {
                self.fallo();
            }
        } else if paso == Paso::QuitarAccesos {
            // Mostrarse sobre otras apps no impide desinstalarla: se pide quitarlo, y la persona puede seguir sin eso.
            let encima = vistos.superposicion == Lectura::Presente(());
            if segun_la_persona || comprobados && !encima {
                self.accesos_sin_comprobar = !comprobados;
                self.hechos.insert(paso);
            }
        }
    }

    fn presencia(&mut self, paso: Paso, presencia: Valor) {
        match presencia {
            // Una app que venía con el teléfono puede faltar en la lista y seguir ahí.
            Lectura::Ausente if self.del_sistema => {}
            // Sigue pendiente: no saberlo no equivale a que ya no esté.
            Lectura::NoComprobable(_) => {}
            Lectura::Ausente => {
                self.retirada = true;
                self.retirada_sin_comprobar = false;
                self.sin_bloqueo();
                self.repetir_retirada();
            }
            // Sigue en la lista, como se esperaba.
            Lectura::Presente(()) if self.desactivada => {}
            Lectura::Presente(()) => {
                self.retirada = false;
                self.retirada_sin_comprobar = false;
                // Sigue ahí después de desinstalarla, o ha vuelto.
                if matches!(paso, Paso::Comprobar | Paso::RecuperarCuentas) {
                    self.fallo();
                }
            }
        }
    }
}

impl Caso {
    /// Abre un caso en el primer paso de su camino. Sin evidencia: solo se crea si la persona la acepta.
    pub fn abrir(paquete: Paquete, camino: Camino, visto: Observado, hoy: Fecha) -> Self {
        Self {
            paquete,
            abierto: hoy,
            actualizado: hoy,
            evidencia: None,
            visto,
            progreso: Progreso::nuevo(camino),
        }
    }

    /// Anota si venía con el teléfono y si puede haber alguien vigilando. Lo que ya constaba no se olvida.
    pub fn anotar_contexto(&mut self, del_sistema: Valor, puede_haber_alguien: bool) {
        let p = &mut self.progreso;
        p.avisar_guardado |= puede_haber_alguien;
        if p.cierre.is_some() || p.retirada {
            return;
        }
        p.del_sistema |= del_sistema == Lectura::Presente(());
        p.sistema_sin_saber = matches!(del_sistema, Lectura::NoComprobable(_)) && !p.del_sistema;
    }

    /// La persona ya sabe que el caso queda guardado.
    #[must_use]
    pub const fn guardado_aceptado(mut self) -> Self {
        self.progreso.acepta_guardar = true;
        self
    }

    /// Recupera un caso guardado. `None` si sus partes no son coherentes entre sí.
    pub fn restaurar(
        paquete: Paquete,
        (abierto, actualizado): (Fecha, Fecha),
        (evidencia, visto): (Option<Evidencia>, Observado),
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

    /// Datos guardados para Seguridad. `None` si todavía no se decidió, o si la persona prefirió no guardarlos.
    pub const fn evidencia(&self) -> Option<&Evidencia> {
        self.evidencia.as_ref()
    }

    /// Guarda los datos para Seguridad. Solo en su paso, que va antes de quitarle nada, y solo si la persona quiere.
    pub fn guardar_evidencia(
        &mut self,
        evidencia: Evidencia,
        hoy: Fecha,
    ) -> Result<(), EventoFueraDeLugar> {
        if self.paso() != Paso::GuardarEvidencia {
            return Err(EventoFueraDeLugar);
        }
        self.evidencia.get_or_insert(evidencia);
        self.actualizado = hoy;
        Ok(())
    }

    /// Accesos por quitar, en orden. Los que consta que no tiene se omiten.
    pub fn accesos_por_quitar(&self) -> Vec<AccesoPorQuitar> {
        (AccesoRetirable::TODOS.iter())
            .filter_map(|&acceso| {
                let p = self.visto.permisos.get(&acceso.capacidad());
                let p = p.copied().unwrap_or_default();
                let comprobado = match (p.concedido, p.declarado) {
                    (Some(concedido), _) => concedido.then_some(true)?,
                    (None, Some(false)) => return None,
                    (None, _) => false,
                };
                Some(AccesoPorQuitar { acceso, comprobado })
            })
            .collect()
    }

    /// Qué enseñar ahora.
    pub fn plan(&self) -> Plan {
        let (p, paso) = (&self.progreso, self.paso());
        let abierto = paso != Paso::Cerrado;
        let proteccion = p.proteccion();
        let tambien = if proteccion.first() == Some(&paso) {
            proteccion.into_iter().skip(1).collect()
        } else {
            Vec::new()
        };
        let bloqueo = p
            .motivo_de_bloqueo()
            .filter(|_| p.cierre != Some(Cierre::Conservada));
        let mut avisos = BTreeSet::new();
        let mut avisar = |si: bool, aviso| {
            if si {
                avisos.insert(aviso);
            }
        };
        let (troyano, cortada) = (p.camino.troyano, p.hecho(Paso::CortarConexion));
        let protegiendo = matches!(
            paso,
            Paso::PedirAyuda | Paso::CortarConexion | Paso::LlamarAlBanco
        );
        let se_nota = |p: &Paso| {
            matches!(
                p,
                Paso::CortarConexion | Paso::QuitarAccesos | Paso::Desinstalar
            )
        };
        let se_nota = se_nota(&paso) || tambien.iter().any(se_nota);
        avisar(p.pueden_notarlo() && se_nota, AvisoPlan::PodrianNotarlo);
        avisar(protegiendo && troyano, AvisoPlan::Cuelga);
        avisar(abierto && p.sin_otro_telefono, AvisoPlan::OtraVia);
        avisar(
            protegiendo && p.del_trabajo,
            AvisoPlan::ConfirmaConTuTrabajo,
        );
        // Con un posible troyano podría servirle a quien la está guiando.
        avisar(
            paso == Paso::PedirAyuda && !troyano && bloqueo.is_none(),
            AvisoPlan::PodrasConservarla,
        );
        let quita_accesibilidad =
            (self.accesos_por_quitar().iter()).any(|a| a.acceso == AccesoRetirable::Accesibilidad);
        avisar(
            paso == Paso::QuitarAccesos && quita_accesibilidad,
            AvisoPlan::SiLaNecesitas,
        );
        // Mientras la app siga ahí, cerrar el caso no cambia nada.
        let sigue = !p.retirada && matches!(p.cierre, Some(Cierre::Conservada | Cierre::Derivada));
        avisar(
            bloqueo.is_some() || troyano && (abierto || sigue),
            AvisoPlan::NoUsarElBanco,
        );
        let sin_ella = p.retirada || p.cierre == Some(Cierre::Conservada);
        avisar(
            troyano && cortada && !sin_ella,
            AvisoPlan::SeguirSinConexion,
        );
        avisar(
            paso == Paso::RecuperarCuentas && cortada,
            AvisoPlan::Reconectar,
        );
        // Si Seguridad se encarga, o no se puede quitar, no se llega al paso que lo pide.
        let sin_llegar = bloqueo.is_some() || p.cierre == Some(Cierre::Derivada);
        avisar(sin_llegar, AvisoPlan::CambiarClaves);
        avisar(
            p.pueden_notarlo() && (sin_llegar || paso == Paso::RecuperarCuentas),
            AvisoPlan::ClavesCompartidas,
        );
        avisar(paso == Paso::GuardarEvidencia, AvisoPlan::EvidenciaSePierde);
        avisar(self.falta_aceptar_guardar(), AvisoPlan::SeGuardaAqui);
        avisar(
            p.del_sistema && matches!(paso, Paso::Desinstalar | Paso::Comprobar),
            AvisoPlan::NoPuedesDesinstalarla,
        );
        let responde = matches!(paso, Paso::Reconocer | Paso::QuienLaPidio);
        // En otro perfil, borrar este teléfono sería perderlo todo sin saber si hacía falta.
        let ultimo = abierto
            && !p.retirada
            && bloqueo.is_some_and(|b| b != MotivoBloqueo::OtroPerfil)
            && p.hecho(Paso::PedirAyuda);
        Plan {
            paso,
            tambien,
            avisos,
            preguntar_si_teme: abierto && p.pueden_notarlo() && !p.sin_temor && !responde,
            preguntar_si_hay_alguien: protegiendo && troyano && p.conectado.is_none(),
            puede_conservarla: p.se_puede_conservar(paso),
            bloqueo,
            ultimo_recurso: if ultimo { UltimoRecurso::TODOS } else { &[] },
        }
    }

    /// Pasó a pedir ayuda y nadie dijo que el caso se guarda aquí. Hay que decirlo, y dejar borrarlo, antes de seguir.
    pub fn falta_aceptar_guardar(&self) -> bool {
        let p = &self.progreso;
        (p.camino.ruta == Ruta::PedirAyuda || p.avisar_guardado) && !p.acepta_guardar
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
            Some(Cierre::Retirada | Cierre::SinComprobar) => true,
            Some(Cierre::Conservada | Cierre::Derivada | Cierre::Desactivada) => {
                let cerrado = self.progreso.camino;
                self.visto.difiere(ahora) || cerrado.unir(camino) != cerrado
            }
        }
    }

    /// Añade lo que otra revisión supo después: reglas nuevas y datos que faltaban. No reemplaza nada. Si Seguridad ya
    /// tenía la evidencia, hay que volver a entregarla. Si la persona no quiso guardarla, no se vuelve a pedir.
    pub fn completar_evidencia(&mut self, otra: Evidencia, hoy: Fecha) {
        let Some(mut nueva) = self.evidencia.clone() else {
            return;
        };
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
        if Some(&nueva) != self.evidencia.as_ref() {
            self.evidencia = Some(nueva);
            self.actualizado = hoy;
            if self.progreso.cierre.is_none() {
                self.progreso.hechos.remove(&Paso::GuardarEvidencia);
                self.progreso.repetir_retirada();
            }
        }
    }

    /// Aplica un evento. Si no corresponde al paso, el caso queda igual.
    pub fn aplicar(&mut self, evento: Evento, hoy: Fecha) -> Result<(), EventoFueraDeLugar> {
        if evento == Evento::EvidenciaEntregada && self.evidencia.is_none() {
            return Err(EventoFueraDeLugar);
        }
        let mut nuevo = self.progreso.clone();
        transitar(&mut nuevo, self.paso(), evento)?;
        match evento {
            Evento::EvidenciaOmitida => self.evidencia = None,
            Evento::AccesosObservados {
                vistos,
                segun_la_persona,
            } => {
                // Si el paso no sale, lo que no se pudo leer sigue siendo «compruébalo tú».
                let vale = segun_la_persona && nuevo.hecho(Paso::QuitarAccesos);
                for &acceso in AccesoRetirable::TODOS {
                    let visto = vistos.valor(acceso);
                    (self.visto).acceso_visto(acceso.capacidad(), visto, vale);
                }
            }
            _ => {}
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
        nuevo.reconocida = false;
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
        (_, Evento::Teme(teme)) => p.sin_temor = !teme,
        (_, Evento::HayAlguien(si)) => {
            p.conectado = Some(si);
            p.guiada |= si;
        }
        (_, Evento::AceptaGuardar) => p.acepta_guardar = true,
        (_, Evento::SinOtroTelefono) => {
            p.sin_otro_telefono = true;
            // La ayuda ya se recibió: no tenerlo no puede dejarla sin seguir. El consejo no se quita.
            if paso == Paso::UsarOtroTelefono {
                p.hechos.insert(paso);
            }
        }
        (Paso::Reconocer, Evento::LaReconoce) => p.reconocida = true,
        (Paso::QuienLaPidio, Evento::LaPidio(quien)) => {
            p.reconocida = false;
            p.hechos.insert(Paso::Reconocer);
            match quien {
                Quien::Nadie if !p.guiada => {
                    p.hechos.remove(&Paso::Reconocer);
                    p.cierre = Some(if p.retirada {
                        p.cierre_sin_ella()
                    } else {
                        Cierre::Conservada
                    });
                }
                Quien::AlguienConocido | Quien::MiTrabajo => {
                    // Un estafador también puede decir que es del trabajo: no basta para conservarla.
                    p.del_trabajo = quien == Quien::MiTrabajo;
                    // Ya tuvo ayuda y sabe quién fue: decide ella.
                    if p.se_puede_conservar(p.por_hacer()) && p.hecho(Paso::PedirAyuda) && !p.guiada
                    {
                        p.cierre = Some(Cierre::Conservada);
                    } else {
                        p.camino = p.camino.unir(Ruta::PedirAyuda.into());
                        p.repetir_retirada();
                    }
                }
                // «Nadie», con alguien conectado hace un momento, puede ser lo que le dictan.
                Quien::Nadie | Quien::Desconocido | Quien::NoEstaSegura => {
                    p.camino = Camino::nuevo(Ruta::PedirAyuda, true);
                    p.conectado = Some(true);
                    p.guiada = true;
                    p.repetir_retirada();
                }
            }
        }
        // Cambia de idea antes de decir quién.
        (Paso::QuienLaPidio, Evento::NoLaReconoce) => {
            p.reconocida = false;
            p.hechos.insert(Paso::Reconocer);
            if !p.hecho(Paso::PedirAyuda) {
                p.camino = p.camino.unir(Ruta::PedirAyuda.into());
                p.repetir_retirada();
            }
        }
        // Los tres se pueden dar en cualquier orden: nadie espera a la ayuda para cortar la conexión o llamar al banco.
        (
            Paso::PedirAyuda | Paso::CortarConexion | Paso::LlamarAlBanco,
            Evento::AyudaRecibida | Evento::ConexionCortada | Evento::BancoAvisado,
        ) => {
            let hecho = match evento {
                Evento::AyudaRecibida => Paso::PedirAyuda,
                Evento::ConexionCortada => Paso::CortarConexion,
                _ => Paso::LlamarAlBanco,
            };
            if !p.proteccion().contains(&hecho) {
                return Err(EventoFueraDeLugar);
            }
            if hecho == Paso::PedirAyuda {
                p.intentos = 0;
            }
            p.hechos.insert(hecho);
        }
        (Paso::UsarOtroTelefono, Evento::OtroTelefonoListo) => {
            p.sin_otro_telefono = false;
            p.hechos.insert(paso);
        }
        (Paso::Reconocer, Evento::NoLaReconoce)
        | (Paso::GuardarEvidencia, Evento::EvidenciaEntregada | Evento::EvidenciaOmitida)
        | (Paso::Desinstalar, Evento::DialogoCerrado) => {
            p.hechos.insert(paso);
        }
        (
            Paso::QuitarAccesos | Paso::Desinstalar,
            Evento::AccesosObservados {
                vistos,
                segun_la_persona,
            },
        ) => p.accesos(paso, &vistos, segun_la_persona),
        // Si no se puede comprobar, no hay que dejar a nadie sin llegar a cambiar sus claves.
        (Paso::Comprobar, Evento::DiceQueNoEsta) => {
            p.retirada = true;
            p.retirada_sin_comprobar = true;
            p.sin_bloqueo();
            p.repetir_retirada();
        }
        (Paso::QuitarAccesos | Paso::Desinstalar | Paso::Comprobar, Evento::ConstaDesactivada)
            if p.del_sistema =>
        {
            p.retirada = true;
            p.retirada_sin_comprobar = true;
            p.desactivada = true;
            p.sin_bloqueo();
            p.repetir_retirada();
        }
        (Paso::QuitarAccesos | Paso::Desinstalar | Paso::Comprobar, Evento::NoSePuede(motivo))
            if motivo != MotivoBloqueo::Intentos =>
        {
            p.bloqueo = Some(motivo);
            p.pedir_ayuda();
        }
        (Paso::RecuperarCuentas, Evento::CuentasRevisadas) => p.cierre = Some(p.cierre_sin_ella()),
        (_, Evento::Conservar) if p.se_puede_conservar(paso) => {
            // Quien la guía por teléfono podría dictarle también esto. Con Seguridad, el caso se cierra de otra forma.
            if p.guiada {
                return Err(EventoFueraDeLugar);
            }
            p.reconocida = true;
        }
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
