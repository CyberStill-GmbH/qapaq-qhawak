#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipoHallazgo {
    App,
    Configuracion,
    Acceso,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EstadoHallazgo {
    PorRevisar,
    Informativo,
    Reconocido,
    Correcto,
    NoComprobable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gravedad {
    Alta,
    Media,
    Informativa,
}

/// Lo que el motor aconseja ante un hallazgo. Sin él valen los textos generales de `explicar` y `guia`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Consejo {
    pub por_que_importa: String,
    pub que_hacer: String,
    pub pasos: Vec<String>,
    /// La persona puede marcarlo como reconocido. Lo grave no: quien la guía podría pedírselo.
    pub reconocible: bool,
    /// La guía puede abrir la ficha de la app, donde está el botón de desinstalar.
    pub abre_ficha: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hallazgo {
    pub id: String,
    pub tipo: TipoHallazgo,
    pub estado: EstadoHallazgo,
    pub gravedad: Gravedad,
    pub titulo: String,
    pub detalle: String,
    pub paquete: Option<String>,
    pub nombre_app: Option<String>,
    /// Solo la activa un software espía confirmado. El control remoto, nunca.
    pub abre_alerta_espia: bool,
    pub consejo: Option<Consejo>,
}

impl Hallazgo {
    #[allow(clippy::too_many_arguments)]
    pub fn nuevo(
        id: &str,
        tipo: TipoHallazgo,
        estado: EstadoHallazgo,
        gravedad: Gravedad,
        titulo: &str,
        detalle: &str,
        paquete: Option<String>,
        nombre_app: Option<String>,
    ) -> Self {
        Self {
            id: id.to_string(),
            tipo,
            estado,
            gravedad,
            titulo: titulo.to_string(),
            detalle: detalle.to_string(),
            paquete,
            nombre_app,
            abre_alerta_espia: false,
            consejo: None,
        }
    }
}
