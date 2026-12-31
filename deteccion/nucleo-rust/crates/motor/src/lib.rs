//! Entrada única de la app. Une las reglas y los indicadores, y solo los entrega si su origen está comprobado.
//!
//! La app no debe llamar a `reglas::leer_paquete` ni a `firmas::leer_indicadores`: validan la forma, no el origen.
#![forbid(unsafe_code)]

use aplicacion::{
    AlmacenPaquetes, CatalogoIndicadores, ErrorInstalar, ErrorPaquete, LectorContenido,
    PaqueteEnUso, PaqueteReglas, abrir_paquete, instalar_paquete,
};
use correlacion::{Grafo, LimitesGrafo};
use dominio::{Fecha, HuellaSha256};
use firmas::{CLAVES_DE_PRODUCCION, ClavesDeConfianza, Indicadores, Verificador, leer_indicadores};
use reglas::{Canal, ConjuntoReglas, leer_paquete};

/// Correlador de la app, con topes medidos con 2000 apps. Ver `docs/rendimiento.md`.
pub const GRAFO: Grafo = Grafo(LimitesGrafo {
    nodos: 10_000,
    relaciones: 20_000,
    saltos: 2,
});

/// Reglas e indicadores listos para `aplicacion::revisar`.
pub type EnUso = PaqueteEnUso<ConjuntoReglas, Indicadores>;

/// Lee las reglas de un canal y los indicadores. Los dos deben llevar la versión del paquete.
#[derive(Debug, Clone, Copy)]
pub struct Contenido(pub Canal);

impl LectorContenido for Contenido {
    type Reglas = ConjuntoReglas;
    type Indicadores = Indicadores;

    fn leer(&self, paquete: &PaqueteReglas) -> Result<(ConjuntoReglas, Indicadores), ErrorPaquete> {
        const MAL: ErrorPaquete = ErrorPaquete::Contenido;
        let reglas = leer_paquete(&paquete.reglas, self.0).map_err(|_| MAL)?;
        let indicadores = leer_indicadores(&paquete.indicadores).map_err(|_| MAL)?;
        if [reglas.version(), indicadores.version()] != [paquete.version; 2] {
            return Err(MAL);
        }
        Ok((reglas, indicadores))
    }
}

/// Abre las reglas de la app publicada. `incluido` y `huella` se fijan al compilar la app: nunca llegan de fuera.
pub fn abrir(
    incluido: &[u8],
    huella: HuellaSha256,
    almacen: &mut impl AlmacenPaquetes,
    hoy: Fecha,
) -> Result<EnUso, ErrorPaquete> {
    let verificador = de_produccion(incluido, huella)?;
    abrir_paquete(&verificador, &Contenido(Canal::Publicacion), almacen, hoy)
}

/// Instala un paquete recibido. Mientras no haya una clave de producción, los rechaza todos.
pub fn instalar(
    incluido: &[u8],
    huella: HuellaSha256,
    almacen: &mut impl AlmacenPaquetes,
    recibido: &[u8],
    hoy: Fecha,
) -> Result<u64, ErrorInstalar> {
    let verificador = de_produccion(incluido, huella)?;
    let contenido = Contenido(Canal::Publicacion);
    instalar_paquete(&verificador, &contenido, almacen, recibido, hoy)
}

fn de_produccion(incluido: &[u8], huella: HuellaSha256) -> Result<Verificador<'_>, ErrorPaquete> {
    Ok(Verificador {
        incluido,
        huella,
        claves: ClavesDeConfianza::nuevas(CLAVES_DE_PRODUCCION)
            .ok_or(ErrorPaquete::ClaveDesconocida)?,
    })
}
