//! Enumeraciones cerradas con nombre estable. El nombre forma parte del contrato.

macro_rules! enumeracion {
    ($(#[$meta:meta])* $tipo:ident { $($variante:ident => $nombre:literal, $descripcion:literal;)+ }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $tipo {
            $(#[doc = $descripcion] $variante,)+
        }

        impl $tipo {
            /// Todos los valores, en orden de declaración.
            pub const TODOS: &'static [Self] = &[$(Self::$variante,)+];

            /// Nombre estable usado en el contrato y en las reglas.
            pub const fn nombre(self) -> &'static str {
                match self { $(Self::$variante => $nombre,)+ }
            }

            /// Descripción en español para las personas.
            pub const fn descripcion(self) -> &'static str {
                match self { $(Self::$variante => $descripcion,)+ }
            }

            /// Busca por nombre exacto.
            pub fn desde_nombre(nombre: &str) -> Option<Self> {
                match nombre { $($nombre => Some(Self::$variante),)+ _ => None }
            }
        }
    };
}

pub(crate) use enumeracion;
