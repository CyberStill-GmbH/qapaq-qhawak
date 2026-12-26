#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ErrorDominio {
    PaqueteInvalido,
    ComponenteInvalido,
    HuellaInvalida,
    InventarioDemasiadoGrande,
    RelojInvalido,
}

impl ErrorDominio {
    pub fn mensaje(self) -> &'static str {
        match self {
            Self::PaqueteInvalido => "Hay un identificador de aplicación que no se puede usar.",
            Self::ComponenteInvalido => "Hay un componente de sistema que no se puede usar.",
            Self::HuellaInvalida => "Hay un certificado de firma que no se puede usar.",
            Self::InventarioDemasiadoGrande => "El inventario de aplicaciones es demasiado grande.",
            Self::RelojInvalido => "La hora de la revisión no es válida.",
        }
    }
}
