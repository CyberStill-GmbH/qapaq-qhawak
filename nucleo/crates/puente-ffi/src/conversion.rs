use dominio::{
    AdminObservado, AppObservada, Consejo, EstadoHallazgo, Gravedad, Hallazgo, LecturaAjuste,
    ObservacionDispositivo, ResumenRevision, ServicioObservado, TipoHallazgo,
};

#[derive(Clone, Debug, uniffi::Record)]
pub struct ObservacionFfi {
    pub instante_epoch_ms: i64,
    pub paquete_propio: String,
    pub certificado_propio_sha256: String,
    pub apps: Vec<AppFfi>,
    pub accesibilidad: Vec<ServicioFfi>,
    pub administradores: Vec<AdminFfi>,
    pub depuracion_usb: LecturaFfi,
    pub depuracion_inalambrica: LecturaFfi,
    pub api: u32,
}

#[derive(Clone, Debug, uniffi::Record)]
pub struct AppFfi {
    pub paquete: String,
    pub etiqueta: String,
    pub sistema: bool,
    pub instalador: Option<String>,
    pub certificado_sha256: Option<String>,
}

#[derive(Clone, Debug, uniffi::Record)]
pub struct ServicioFfi {
    pub paquete: String,
    pub componente: String,
    pub etiqueta: String,
}

#[derive(Clone, Debug, uniffi::Record)]
pub struct AdminFfi {
    pub paquete: String,
    pub componente: String,
    pub etiqueta: String,
}

#[derive(Clone, Copy, Debug, uniffi::Enum)]
pub enum LecturaFfi {
    Activada,
    Desactivada,
    NoComprobable,
    NoAplica,
}

#[derive(Clone, Debug, uniffi::Record)]
pub struct ResumenFfi {
    pub instante_epoch_ms: i64,
    pub hallazgos_por_revisar: u32,
    pub hallazgos_urgentes: u32,
    pub reconocidos: u32,
    pub informativos: u32,
    pub no_comprobables: u32,
    pub incompleta: bool,
    pub apps_con_accesos_sensibles: u32,
    pub categorias_accesos_comprobadas: Vec<String>,
}

#[derive(Clone, Debug, uniffi::Record)]
pub struct HallazgoFfi {
    pub id: String,
    pub tipo: String,
    pub estado: String,
    pub gravedad: String,
    pub titulo: String,
    pub detalle: String,
    pub paquete: Option<String>,
    pub nombre_app: Option<String>,
    pub abre_alerta_espia: bool,
    pub consejo: Option<ConsejoFfi>,
}

/// Lo que el motor nuevo aconseja. Tiene que guardarse con el hallazgo: sin él, la app daría consejos generales.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct ConsejoFfi {
    pub por_que_importa: String,
    pub que_hacer: String,
    pub pasos: Vec<String>,
    pub reconocible: bool,
    pub abre_ficha: bool,
}

#[derive(Clone, Debug, uniffi::Record)]
pub struct RevisionFfi {
    pub resumen: ResumenFfi,
    pub hallazgos: Vec<HallazgoFfi>,
}

impl ObservacionFfi {
    pub fn hacia_dominio(self) -> Result<ObservacionDispositivo, String> {
        Ok(ObservacionDispositivo {
            instante_epoch_ms: self.instante_epoch_ms,
            paquete_propio: self.paquete_propio,
            certificado_propio_sha256: self.certificado_propio_sha256,
            apps: self
                .apps
                .into_iter()
                .map(|app| AppObservada {
                    paquete: app.paquete,
                    etiqueta: app.etiqueta,
                    sistema: app.sistema,
                    instalador: app.instalador,
                    certificado_sha256: app.certificado_sha256,
                })
                .collect(),
            accesibilidad: self
                .accesibilidad
                .into_iter()
                .map(|s| ServicioObservado {
                    paquete: s.paquete,
                    componente: s.componente,
                    etiqueta: s.etiqueta,
                })
                .collect(),
            administradores: self
                .administradores
                .into_iter()
                .map(|a| AdminObservado {
                    paquete: a.paquete,
                    componente: a.componente,
                    etiqueta: a.etiqueta,
                })
                .collect(),
            depuracion_usb: lectura(self.depuracion_usb),
            depuracion_inalambrica: lectura(self.depuracion_inalambrica),
            api: self.api,
        })
    }
}

fn lectura(valor: LecturaFfi) -> LecturaAjuste {
    match valor {
        LecturaFfi::Activada => LecturaAjuste::Activada,
        LecturaFfi::Desactivada => LecturaAjuste::Desactivada,
        LecturaFfi::NoComprobable => LecturaAjuste::NoComprobable,
        LecturaFfi::NoAplica => LecturaAjuste::NoAplica,
    }
}

impl ResumenFfi {
    pub fn desde(resumen: &ResumenRevision) -> Self {
        Self {
            instante_epoch_ms: resumen.instante_epoch_ms,
            hallazgos_por_revisar: resumen.hallazgos_por_revisar,
            hallazgos_urgentes: resumen.hallazgos_urgentes,
            reconocidos: resumen.reconocidos,
            informativos: resumen.informativos,
            no_comprobables: resumen.no_comprobables,
            incompleta: resumen.incompleta,
            apps_con_accesos_sensibles: resumen.apps_con_accesos_sensibles,
            categorias_accesos_comprobadas: resumen.categorias_accesos_comprobadas.clone(),
        }
    }
}

#[derive(Clone, Debug, uniffi::Record)]
pub struct DetalleFfi {
    pub hallazgo: HallazgoFfi,
    pub que_hacer: String,
    pub por_que_importa: String,
    pub evidencia: String,
}

#[derive(Clone, Debug, uniffi::Record)]
pub struct GuiaFfi {
    pub titulo: String,
    pub pasos: Vec<String>,
    pub fabricante_sin_verificar: bool,
    pub paquete: Option<String>,
}

impl HallazgoFfi {
    pub fn hacia_dominio(self) -> Result<Hallazgo, String> {
        Ok(Hallazgo {
            id: self.id,
            tipo: match self.tipo.as_str() {
                "app" => TipoHallazgo::App,
                "configuracion" => TipoHallazgo::Configuracion,
                "acceso" => TipoHallazgo::Acceso,
                _ => return Err("Tipo de hallazgo desconocido.".into()),
            },
            estado: match self.estado.as_str() {
                "por_revisar" => EstadoHallazgo::PorRevisar,
                "informativo" => EstadoHallazgo::Informativo,
                "reconocido" => EstadoHallazgo::Reconocido,
                "correcto" => EstadoHallazgo::Correcto,
                "no_comprobable" => EstadoHallazgo::NoComprobable,
                _ => return Err("Estado de hallazgo desconocido.".into()),
            },
            gravedad: match self.gravedad.as_str() {
                "alta" => Gravedad::Alta,
                "media" => Gravedad::Media,
                "informativa" => Gravedad::Informativa,
                _ => return Err("Gravedad de hallazgo desconocida.".into()),
            },
            titulo: self.titulo,
            detalle: self.detalle,
            paquete: self.paquete,
            nombre_app: self.nombre_app,
            abre_alerta_espia: self.abre_alerta_espia,
            consejo: self.consejo.map(|c| Consejo {
                por_que_importa: c.por_que_importa,
                que_hacer: c.que_hacer,
                pasos: c.pasos,
                reconocible: c.reconocible,
                abre_ficha: c.abre_ficha,
            }),
        })
    }

    pub fn desde(hallazgo: &Hallazgo) -> Self {
        Self {
            id: hallazgo.id.clone(),
            tipo: match hallazgo.tipo {
                TipoHallazgo::App => "app",
                TipoHallazgo::Configuracion => "configuracion",
                TipoHallazgo::Acceso => "acceso",
            }
            .into(),
            estado: match hallazgo.estado {
                EstadoHallazgo::PorRevisar => "por_revisar",
                EstadoHallazgo::Informativo => "informativo",
                EstadoHallazgo::Reconocido => "reconocido",
                EstadoHallazgo::Correcto => "correcto",
                EstadoHallazgo::NoComprobable => "no_comprobable",
            }
            .into(),
            gravedad: match hallazgo.gravedad {
                Gravedad::Alta => "alta",
                Gravedad::Media => "media",
                Gravedad::Informativa => "informativa",
            }
            .into(),
            titulo: hallazgo.titulo.clone(),
            detalle: hallazgo.detalle.clone(),
            paquete: hallazgo.paquete.clone(),
            nombre_app: hallazgo.nombre_app.clone(),
            abre_alerta_espia: hallazgo.abre_alerta_espia,
            consejo: hallazgo.consejo.as_ref().map(|c| ConsejoFfi {
                por_que_importa: c.por_que_importa.clone(),
                que_hacer: c.que_hacer.clone(),
                pasos: c.pasos.clone(),
                reconocible: c.reconocible,
                abre_ficha: c.abre_ficha,
            }),
        }
    }
}
