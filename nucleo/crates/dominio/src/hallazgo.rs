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
    /// P11 no se abre en esta fase. El control remoto nunca activa esta marca.
    pub abre_alerta_espia: bool,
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
        }
    }
}
