//! Del informe del motor a los hallazgos de la app.

use std::collections::{BTreeMap, BTreeSet};

use aplicacion::SIN_VOLVER_A_COMPROBAR;
use deteccion::{InformeApp, InformeRevision, ReferenciaLineaBase, Vigencia};
use deteccion_dominio::{
    AccesosVistos, Clasificacion, DatoDelTelefono, Gravedad as GravedadMotor, Guia,
    Hallazgo as HallazgoMotor, Lectura, Paquete, SenalDispositivo, AVISO_AL_CAMBIAR,
    PUEDE_SER_DEL_TRABAJO,
};
use dominio::{
    sanitizar_etiqueta, Consejo, EstadoHallazgo, Gravedad, Hallazgo, TipoHallazgo,
    SIN_COMPROBAR_ACCESOS,
};

/// Nombres que se enseñan en un aviso que reúne varias apps.
const NOMBRES_A_LA_VISTA: usize = 10;

pub(crate) struct Contexto<'a> {
    pub(crate) informe: &'a InformeRevision,
    pub(crate) nombres: &'a BTreeMap<Paquete, String>,
    pub(crate) accesos: &'a BTreeMap<Paquete, AccesosVistos>,
    pub(crate) inventario: Option<&'a BTreeSet<Paquete>>,
    pub(crate) pendientes: &'a [String],
    pub(crate) ilegibles: usize,
    pub(crate) sin_describir: u32,
    pub(crate) atribucion: &'a str,
    pub(crate) previos: &'a [Hallazgo],
}

/// Nunca produce `Correcto`: que ninguna regla coincida no significa que el teléfono esté limpio.
pub(crate) fn traducir(c: &Contexto<'_>) -> Vec<Hallazgo> {
    let mut salida = Vec::new();
    for app in &c.informe.apps {
        salida.extend(c.de_app(app));
    }
    let conservados = c.conservados(&salida);
    let hubo = !conservados.is_empty();
    salida.extend(conservados);
    salida.extend(c.accesos_ilegibles());
    salida.extend(c.telefono());
    salida.extend(c.sin_comprobar(hubo));
    salida.push(c.reglas());
    salida
}

fn gravedad(g: GravedadMotor) -> Gravedad {
    match g {
        GravedadMotor::Critica | GravedadMotor::Alta => Gravedad::Alta,
        GravedadMotor::Media | GravedadMotor::Baja => Gravedad::Media,
        GravedadMotor::Informativa => Gravedad::Informativa,
    }
}

fn consejo(guia: Guia, por_que: &str) -> Consejo {
    Consejo {
        por_que_importa: por_que.into(),
        que_hacer: format!("{}.", guia.descripcion()),
        pasos: guia.pasos().iter().map(|p| (*p).to_owned()).collect(),
        reconocible: matches!(guia, Guia::RevisarEnAjustes | Guia::ConfirmarSiLaReconoces),
        abre_ficha: guia == Guia::RevisarEnAjustes,
    }
}

/// Fila que no trata de una app.
fn general(id: String, titulo: &str, lineas: &[String], consejo: Consejo) -> Hallazgo {
    let mut h = Hallazgo::nuevo(
        &id,
        TipoHallazgo::Configuracion,
        EstadoHallazgo::Informativo,
        Gravedad::Informativa,
        titulo,
        &lineas.join("\n"),
        None,
        None,
    );
    h.consejo = Some(consejo);
    h
}

impl Contexto<'_> {
    /// Saneado. Si esta vez no se leyó, el que ya se conocía.
    fn nombre(&self, paquete: &Paquete) -> String {
        let texto = paquete.texto();
        let previo = || {
            (self.previos.iter())
                .find(|h| h.paquete.as_deref() == Some(texto))
                .and_then(|h| h.nombre_app.clone())
        };
        let etiqueta = (self.nombres.get(paquete).cloned()).or_else(previo);
        sanitizar_etiqueta(etiqueta.as_deref().unwrap_or_default(), texto)
    }

    fn fila_de_app(
        &self,
        id: String,
        tipo: TipoHallazgo,
        titulo: &str,
        paquete: &Paquete,
        mut lineas: Vec<String>,
        resumen: &str,
    ) -> Hallazgo {
        let nombre = self.nombre(paquete);
        lineas.push(format!("Paquete: {paquete}", paquete = paquete.texto()));
        // La lista enseña solo la última línea.
        lineas.push(format!("{nombre}: {resumen}"));
        Hallazgo::nuevo(
            &id,
            tipo,
            EstadoHallazgo::PorRevisar,
            Gravedad::Media,
            titulo,
            &lineas.join("\n"),
            Some(paquete.texto().to_owned()),
            Some(nombre),
        )
    }

    fn de_app(&self, app: &InformeApp) -> Vec<Hallazgo> {
        // La más prudente de todas las reglas, también de las que no se pudieron comprobar.
        let guia = app.resultado.guia();
        let mut filas: Vec<_> = (app.resultado.hallazgos.iter())
            .map(|h| self.hallazgo(app, h, guia.unwrap_or(h.guia)))
            .collect();
        let Some(accesos) = self.accesos.get(&app.paquete) else {
            return filas;
        };
        let guia = guia.map_or(Guia::ConfirmarSiLaReconoces, |g| {
            g.combinar(Guia::ConfirmarSiLaReconoces)
        });
        for (valor, prefijo, titulo, puede) in [
            (
                accesos.accesibilidad,
                "accesibilidad",
                "Servicio de accesibilidad",
                "Puede leer la pantalla y pulsar en tu nombre. Los lectores de pantalla y otras ayudas lo necesitan.",
            ),
            (
                accesos.administrador,
                "admin",
                "Administradora del teléfono",
                "Puede cambiar bloqueos y dificultar que la desinstalen. Las apps del trabajo suelen tenerlo.",
            ),
        ] {
            if valor != Lectura::Presente(()) {
                continue;
            }
            let mut fila = self.fila_de_app(
                format!("{prefijo}:{}", app.paquete.texto()),
                TipoHallazgo::Acceso,
                titulo,
                &app.paquete,
                Vec::new(),
                puede,
            );
            fila.estado = EstadoHallazgo::Informativo;
            fila.gravedad = Gravedad::Informativa;
            fila.consejo = Some(consejo(guia, puede));
            filas.push(fila);
        }
        filas
    }

    fn hallazgo(&self, app: &InformeApp, h: &HallazgoMotor, guia: Guia) -> Hallazgo {
        let lista = |textos: Vec<String>| textos.join("; ");
        let mut lineas = vec![format!(
            "Qué se vio: {}.",
            lista(h.causas.iter().map(|c| c.descripcion()).collect())
        )];
        if !h.sin_comprobar.is_empty() {
            let faltan = (h.sin_comprobar.iter())
                .map(|s| format!("{} ({})", s.senal.descripcion(), s.motivo.descripcion()))
                .collect();
            lineas.push(format!("No se pudo comprobar: {}.", lista(faltan)));
        }
        if !h.falsos_positivos.is_empty() {
            lineas.push(format!(
                "También puede ser: {}",
                h.falsos_positivos.join(" ")
            ));
        }
        lineas.push(format!("Regla {}, versión {}", h.regla.id, h.regla.version));
        let mut fila = self.fila_de_app(
            format!("{}:{}", h.regla.id, app.paquete.texto()),
            TipoHallazgo::App,
            &h.titulo,
            &app.paquete,
            lineas,
            &h.explicacion,
        );
        fila.gravedad = gravedad(h.gravedad);
        if fila.gravedad == Gravedad::Informativa {
            fila.estado = EstadoHallazgo::Informativo;
        }
        fila.abre_alerta_espia = h.clasificacion == Clasificacion::SoftwareEspia;
        fila.consejo = Some(consejo(guia, &h.explicacion));
        fila
    }

    /// Hallazgos anteriores que esta vez no se pudieron comprobar. Siguen igual de graves.
    fn conservados(&self, nuevos: &[Hallazgo]) -> Vec<Hallazgo> {
        let observadas: BTreeMap<_, _> = (self.informe.apps.iter())
            .map(|a| (a.paquete.texto(), a))
            .collect();
        let sigue_en_duda = |previo: &Hallazgo| {
            if previo.id.starts_with(TELEFONO) {
                return self.informe.telefono.is_empty();
            }
            let (Some(paquete), Some((regla, _))) = (&previo.paquete, previo.id.split_once(':'))
            else {
                return false;
            };
            if previo.tipo != TipoHallazgo::App {
                return false;
            }
            match observadas.get(paquete.as_str()) {
                Some(app) => {
                    (app.resultado.sin_comprobar.iter()).any(|r| r.regla.id.to_string() == regla)
                }
                None => self
                    .inventario
                    .is_none_or(|i| i.iter().any(|p| p.texto() == paquete)),
            }
        };
        (self.previos.iter())
            // Los del motor anterior no llevan consejo, y sus reglas no son estas.
            .filter(|p| p.consejo.is_some() && !nuevos.iter().any(|n| n.id == p.id))
            .filter(|p| sigue_en_duda(p))
            .cloned()
            .map(|mut p| {
                if !p.detalle.starts_with(SIN_VOLVER_A_COMPROBAR) {
                    p.detalle.insert_str(0, SIN_VOLVER_A_COMPROBAR);
                }
                p
            })
            .collect()
    }

    /// Sin ninguna app con el acceso y con alguna duda, decir «ninguna» sería falso.
    fn accesos_ilegibles(&self) -> Vec<Hallazgo> {
        let falta_alguna =
            self.inventario.is_none() || !self.pendientes.is_empty() || self.ilegibles > 0;
        let lecturas: [fn(&AccesosVistos) -> Lectura<()>; 2] =
            [|a| a.accesibilidad, |a| a.administrador];
        (lecturas.iter().zip(SIN_COMPROBAR_ACCESOS))
            .filter(|(leer, _)| {
                let valores = || self.accesos.values().map(leer);
                !valores().any(|v| v == Lectura::Presente(()))
                    && (falta_alguna || valores().any(|v| v != Lectura::Ausente))
            })
            .map(|(_, (_, id))| {
                let texto = "No se pudo saber qué apps tienen este acceso.";
                let mut h = general(
                    id.to_owned(),
                    if id.starts_with("admin") {
                        "Apps que administran el teléfono"
                    } else {
                        "Servicios de accesibilidad"
                    },
                    &[texto.to_owned()],
                    consejo(Guia::RevisarEnAjustes, texto),
                );
                h.tipo = TipoHallazgo::Acceso;
                h
            })
            .collect()
    }

    fn telefono(&self) -> Vec<Hallazgo> {
        let datos = &self.informe.telefono;
        let administrado = (datos.iter())
            .any(|d| d.dato == SenalDispositivo::ConAdministracion && d.valor != Lectura::Ausente);
        datos.iter().map(|d| dato(d, administrado)).collect()
    }

    fn sin_comprobar(&self, hubo_conservados: bool) -> Option<Hallazgo> {
        let informe = self.informe;
        let con_reglas: Vec<_> = (informe.apps.iter())
            .filter(|a| a.resultado.incompleto())
            .map(|a| self.nombre(&a.paquete))
            .collect();
        let pendientes: Vec<_> = (self.pendientes.iter())
            .map(|p| sanitizar_etiqueta(p, "una app"))
            .collect();
        let mut lineas = Vec::new();
        let mut decir = |si: bool, texto: String| {
            if si {
                lineas.push(texto);
            }
        };
        decir(
            !con_reglas.is_empty(),
            format!("Faltó algún dato de {}.", contar(&con_reglas)),
        );
        decir(
            !pendientes.is_empty(),
            format!("No dio tiempo a revisar {}.", contar(&pendientes)),
        );
        decir(
            self.ilegibles > 0,
            format!("Apps que no se pudieron leer: {}.", self.ilegibles),
        );
        decir(
            self.sin_describir > 0,
            format!(
                "Apps con un nombre interno que no es normal: {}. Puede ser a propósito.",
                self.sin_describir
            ),
        );
        decir(
            self.inventario.is_none(),
            "Android no dio la lista completa de apps.".into(),
        );
        decir(
            informe.telefono.is_empty(),
            "No se pudo leer el estado del teléfono.".into(),
        );
        decir(
            hubo_conservados,
            "Algún aviso anterior no se pudo volver a comprobar.".into(),
        );
        decir(
            informe.linea_base == ReferenciaLineaBase::Ilegible || !informe.linea_base_guardada,
            "No se pudo comparar con la revisión anterior, o guardar esta.".into(),
        );
        if lineas.is_empty() {
            return None;
        }
        const RESUMEN: &str = "Lo que no se comprobó no cuenta como seguro.";
        lineas.push(RESUMEN.into());
        let mut h = general(
            "sin-comprobar".into(),
            "Parte de la revisión quedó sin comprobar",
            &lineas,
            Consejo {
                por_que_importa: RESUMEN.into(),
                que_hacer: "Vuelve a revisar. Si se repite, no des esas apps por limpias.".into(),
                pasos: vec![
                    "Vuelve a hacer la revisión con el teléfono desbloqueado.".into(),
                    "Si se repite, no significa que haya algo malo, pero sigue sin saberse.".into(),
                    "Si te preocupa alguna app, pide ayuda a Seguridad desde otro teléfono.".into(),
                ],
                reconocible: false,
                abre_ficha: false,
            },
        );
        h.estado = EstadoHallazgo::NoComprobable;
        h.gravedad = Gravedad::Media;
        Some(h)
    }

    /// Qué reglas hay y cuáles no. Que no se busque algo no es un resultado limpio.
    fn reglas(&self) -> Hallazgo {
        let informe = self.informe;
        // Lo del teléfono ya consta dato por dato.
        let apagadas: Vec<_> = (informe.sin_activar.iter())
            .filter(|d| !d.regla.id.to_string().starts_with("DIS-"))
            .map(|d| d.titulo.clone())
            .collect();
        let mut lineas = Vec::new();
        if !apagadas.is_empty() {
            lineas.push(format!("Todavía no se aplica: {}.", apagadas.join("; ")));
        }
        lineas.push(
            "No avisa por sí solo de una app de control remoto ni de una instalada fuera de Google Play."
                .into(),
        );
        if let Some(paquete) = &informe.paquete {
            lineas.push(format!(
                "Reglas versión {}, válidas hasta el {}.",
                paquete.version, paquete.vence
            ));
        }
        lineas.push(self.atribucion.to_owned());
        let al_dia = (informe.paquete.as_ref()).is_some_and(|p| p.vigencia == Vigencia::Vigente);
        lineas.push(
            if al_dia {
                "Esta versión todavía no busca todo. Toca para ver qué falta."
            } else {
                "Las reglas vencieron o la fecha del teléfono no es correcta. La revisión sigue valiendo, pero puede no conocer amenazas nuevas."
            }
            .into(),
        );
        let mut consejo = consejo(
            Guia::RevisarEnAjustes,
            "Que no haya avisos no significa que el teléfono esté limpio.",
        );
        consejo.que_hacer = "No tienes que hacer nada. Mantén Qhawak actualizada.".into();
        consejo.pasos = vec!["Mantén Qhawak actualizada desde la tienda oficial.".into()];
        general("reglas".into(), "Qué busca esta versión", &lineas, consejo)
    }
}

const TELEFONO: &str = "telefono:";

fn dato(d: &DatoDelTelefono, administrado: bool) -> Hallazgo {
    // Con otro identificador, la guía sabe que el ajuste cambió. Una duda no cuenta como corregida, y de root nunca se
    // puede decir que no lo hay.
    let bien = d.valor == Lectura::Ausente && d.dato != SenalDispositivo::IndiciosRoot;
    let id = format!(
        "{TELEFONO}{}{}",
        d.dato.nombre(),
        if bien { ":bien" } else { "" }
    );
    let mut pasos = vec![format!("{AVISO_AL_CAMBIAR}.")];
    if administrado {
        pasos.push(format!("{PUEDE_SER_DEL_TRABAJO}."));
    }
    pasos.push(format!("Es normal: {}.", d.cuando_es_normal()));
    pasos.push("Míralo en Ajustes y decide si quieres cambiarlo.".into());
    let mut consejo = consejo(Guia::RevisarEnAjustes, &format!("{}.", d.por_que()));
    consejo.pasos = pasos;
    general(id, d.frase(), &[format!("{}.", d.por_que())], consejo)
}

/// «3 apps: A, B, C», o las primeras y cuántas más hay.
fn contar(nombres: &[String]) -> String {
    let total = nombres.len();
    let vistos = nombres
        .iter()
        .take(NOMBRES_A_LA_VISTA)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    let apps = if total == 1 { "app" } else { "apps" };
    match total.saturating_sub(NOMBRES_A_LA_VISTA) {
        0 => format!("{total} {apps}: {vistos}"),
        resto => format!("{total} {apps}: {vistos} y {resto} más"),
    }
}
