//! La entrada de la app con las reglas de verdad: solo acepta el paquete incluido.
#![allow(missing_docs, clippy::unwrap_used)]

use std::path::Path;

use aplicacion::{
    AlmacenPaquetes, ErrorAlmacen, ErrorInstalar, ErrorPaquete, EstadoMarca, EvaluadorReglas,
    Marca, PaqueteReglas, Procedencia,
};
use dominio::Fecha;
use firmas::{escribir_paquete, huella};
use reglas::Canal;

#[derive(Default)]
struct Memoria(Option<Vec<u8>>);

impl AlmacenPaquetes for Memoria {
    fn leer_paquete(&self) -> Result<Option<Vec<u8>>, ErrorAlmacen> {
        Ok(self.0.clone())
    }
    fn guardar_paquete(&mut self, _: &[u8]) -> Result<(), ErrorAlmacen> {
        unreachable!("nada de fuera debe llegar al almacén")
    }
    fn leer_marca(&self) -> Result<EstadoMarca, ErrorAlmacen> {
        Ok(EstadoMarca::Ninguna)
    }
    fn guardar_marca(&mut self, _: Marca) -> Result<(), ErrorAlmacen> {
        unreachable!("nada de fuera debe llegar al almacén")
    }
}

fn hoy() -> Fecha {
    Fecha::desde_texto("2026-12-26").unwrap()
}

/// Paquete con las reglas del repositorio y sin familias: las versiones de cada parte se eligen por separado.
fn paquete(version: u64, de_reglas: u64, canal: Canal) -> Vec<u8> {
    let carpeta = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../reglas");
    let mut archivos: Vec<_> = std::fs::read_dir(carpeta)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|r| r.extension().is_some_and(|e| e == "yaml"))
        .map(|r| {
            let nombre = r.file_name().unwrap().to_str().unwrap().to_owned();
            (nombre, std::fs::read(&r).unwrap())
        })
        .collect();
    archivos.sort();
    let archivos = archivos.iter().map(|(n, b)| (n.as_str(), b.as_slice()));
    let conjunto = reglas::compilador::compilar(de_reglas, canal, archivos).unwrap();
    let firmas = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../firmas");
    let leer = |ruta: &str| std::fs::read(firmas.join(ruta)).unwrap();
    let indicadores = firmas::compilador::importar(
        version,
        firmas::compilador::Fuentes {
            espionaje: &leer("stalkerware-indicators/ioc.yaml"),
            supervision: &leer("stalkerware-indicators/watchware.yaml"),
            fuente: &leer("stalkerware-indicators/fuente.yaml"),
            reclasificacion: &leer("reclasificacion.yaml"),
            tiendas: &leer("tiendas.yaml"),
        },
    )
    .unwrap();
    escribir_paquete(&PaqueteReglas {
        version,
        emitido: hoy(),
        vence: Fecha::desde_texto("2027-03-26").unwrap(),
        reglas: reglas::escribir_paquete(&conjunto).unwrap(),
        indicadores: firmas::escribir_indicadores(&indicadores).unwrap(),
    })
    .unwrap()
}

#[test]
fn la_app_solo_acepta_el_paquete_incluido() {
    let incluido = paquete(1, 1, Canal::Publicacion);
    let externo = paquete(2, 2, Canal::Publicacion);
    let en_uso =
        motor::abrir(&incluido, huella(&incluido), &mut Memoria::default(), hoy()).unwrap();
    assert_eq!(en_uso.estado.version, 1);
    assert!(!en_uso.reglas.sin_activar().is_empty());

    // En lugar del incluido, en el almacén o recibido: nunca se usa.
    let cambiado = motor::abrir(&externo, huella(&incluido), &mut Memoria::default(), hoy());
    assert_eq!(cambiado.unwrap_err(), ErrorPaquete::NoEsElIncluido);
    let mut guardado = Memoria(Some(externo.clone()));
    let en_uso = motor::abrir(&incluido, huella(&incluido), &mut guardado, hoy()).unwrap();
    assert_eq!(en_uso.estado.procedencia, Procedencia::Incluido);
    assert!(en_uso.estado.guardado_descartado);
    let mut almacen = Memoria::default();
    let recibido = motor::instalar(&incluido, huella(&incluido), &mut almacen, &externo, hoy());
    assert_eq!(
        recibido,
        Err(ErrorInstalar::Paquete(ErrorPaquete::Estructura))
    );
}

#[test]
fn las_partes_deben_ser_de_la_misma_version_y_de_publicacion() {
    for mal in [
        paquete(2, 1, Canal::Publicacion),
        paquete(1, 1, Canal::Laboratorio),
    ] {
        let abierto = motor::abrir(&mal, huella(&mal), &mut Memoria::default(), hoy());
        assert_eq!(abierto.unwrap_err(), ErrorPaquete::Contenido);
    }
}
