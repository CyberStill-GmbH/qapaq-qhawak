//! Preparar, sellar, instalar y abrir paquetes en el laboratorio. Nunca pide ni lee una clave privada.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use aplicacion::contrato::{ErrorContrato, escribir_marca, leer_marca, limites};
use aplicacion::{
    AlmacenPaquetes, ErrorAlmacen, EstadoMarca, EstadoPaquete, LectorContenido, Marca,
    PaqueteReglas, abrir_paquete, instalar_paquete,
};
use dominio::Fecha;
use firmas::{
    APROBADORES_DE_SALTOS, Aprobacion, Clave, ClavesDeConfianza, Verificador, comprobar_salto,
    mensaje_de_salto,
};
use motor::Contenido;
use reglas::Canal;

use crate::{Resultado, abrir_indicadores, abrir_reglas, leer};

/// Dos archivos en una carpeta. El de Android debe reemplazarlos de forma atómica, igual que la línea base.
#[derive(Clone)]
struct AlmacenEnCarpeta(PathBuf);

impl AlmacenEnCarpeta {
    fn leer(&self, nombre: &str, limite: usize) -> Result<Option<Vec<u8>>, ErrorAlmacen> {
        match leer(&self.0.join(nombre), limite) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(_) => Err(ErrorAlmacen::Lectura),
        }
    }

    fn guardar(&self, nombre: &str, bytes: &[u8]) -> Result<(), ErrorAlmacen> {
        let temporal = self.0.join(format!("{nombre}.tmp"));
        fs::write(&temporal, bytes)
            .and_then(|()| fs::rename(&temporal, self.0.join(nombre)))
            .map_err(|_| ErrorAlmacen::Escritura)
    }
}

impl AlmacenPaquetes for AlmacenEnCarpeta {
    fn leer_paquete(&self) -> Result<Option<Vec<u8>>, ErrorAlmacen> {
        self.leer("paquete.bin", firmas::limites::PAQUETE_FIRMADO_BYTES)
    }

    fn guardar_paquete(&mut self, bytes: &[u8]) -> Result<(), ErrorAlmacen> {
        self.guardar("paquete.bin", bytes)
    }

    fn leer_marca(&self) -> Result<EstadoMarca, ErrorAlmacen> {
        let Some(bytes) = self.leer("marca.json", limites::MARCA_BYTES)? else {
            return Ok(EstadoMarca::Ninguna);
        };
        match leer_marca(&bytes) {
            Ok(marca) => Ok(EstadoMarca::Disponible(marca)),
            // La escribió otra versión: tratarla como dañada permitiría volver atrás.
            Err(ErrorContrato::VersionDesconocida(_)) => Err(ErrorAlmacen::Lectura),
            Err(_) => Ok(EstadoMarca::Danada),
        }
    }

    fn guardar_marca(&mut self, marca: Marca) -> Result<(), ErrorAlmacen> {
        let bytes = escribir_marca(&marca).map_err(|_| ErrorAlmacen::Escritura)?;
        self.guardar("marca.json", &bytes)
    }
}

/// Une reglas e indicadores ya válidos y de la misma versión, y muestra la huella que la app debe llevar compilada.
pub(crate) fn empaquetar(
    reglas: &str,
    indicadores: &str,
    emitido: &str,
    vence: &str,
    salida: &str,
) -> Resultado<()> {
    let (reglas, indicadores) = (Path::new(reglas), Path::new(indicadores));
    let conjunto = abrir_reglas(reglas)?;
    abrir_indicadores(indicadores)?;
    let paquete = PaqueteReglas {
        version: conjunto.version(),
        emitido: Fecha::desde_texto(emitido)?,
        vence: Fecha::desde_texto(vence)?,
        reglas: leer(reglas, reglas::limites::PAQUETE_BYTES)?,
        indicadores: leer(indicadores, firmas::limites::PAQUETE_BYTES)?,
    };
    // Lo mismo que hará el teléfono, para que nunca se publique algo que no va a aceptar.
    Contenido(conjunto.canal()).leer(&paquete)?;
    let bytes = firmas::escribir_paquete(&paquete)?;
    fs::write(salida, &bytes)?;
    println!("{}", firmas::huella(&bytes));
    Ok(())
}

/// Lee el paquete por firmar y comprueba que sigue al anterior. `aprobaciones` son parejas de clave pública y firma.
fn por_firmar(cuerpo: &str, anterior: &str, aprobaciones: &[&str]) -> Resultado<Vec<u8>> {
    let cuerpo = leer(Path::new(cuerpo), firmas::limites::PAQUETE_COMPLETO_BYTES)?;
    let anterior = leer(Path::new(anterior), firmas::limites::PAQUETE_FIRMADO_BYTES)?;
    let (parejas, sueltas) = aprobaciones.as_chunks::<2>();
    if !sueltas.is_empty() {
        return Err("cada aprobación lleva una clave pública y una firma".into());
    }
    let aprobaciones = parejas
        .iter()
        .map(|[clave, firma]| {
            Ok(Aprobacion {
                publica: clave_publica(clave)?,
                firma: leer_firma(firma)?,
            })
        })
        .collect::<Resultado<Vec<_>>>()?;
    comprobar_salto(&anterior, &cuerpo, &aprobaciones, APROBADORES_DE_SALTOS)?;
    Ok(cuerpo)
}

fn leer_firma(ruta: &str) -> Resultado<[u8; 64]> {
    Ok(leer(Path::new(ruta), 64)?
        .try_into()
        .map_err(|_| "la firma debe tener 64 bytes")?)
}

/// Escribe lo que cada persona firma para aprobar un salto de versión.
pub(crate) fn excepcion(cuerpo: &str, anterior: &str, salida: &str) -> Resultado<()> {
    let cuerpo = leer(Path::new(cuerpo), firmas::limites::PAQUETE_COMPLETO_BYTES)?;
    let anterior = leer(Path::new(anterior), firmas::limites::PAQUETE_FIRMADO_BYTES)?;
    fs::write(salida, mensaje_de_salto(&anterior, &cuerpo))?;
    Ok(())
}

/// Escribe los bytes que hay que firmar fuera de aquí.
pub(crate) fn mensaje(
    cuerpo: &str,
    anterior: &str,
    salida: &str,
    aprobaciones: &[&str],
) -> Resultado<()> {
    let cuerpo = por_firmar(cuerpo, anterior, aprobaciones)?;
    fs::write(salida, firmas::mensaje(&cuerpo))?;
    Ok(())
}

/// Une el paquete con su firma, después de comprobar la firma y otra vez la versión.
pub(crate) fn sellar(
    [cuerpo, anterior, clave, firma, salida]: [&str; 5],
    aprobaciones: &[&str],
) -> Resultado<()> {
    let cuerpo = por_firmar(cuerpo, anterior, aprobaciones)?;
    let firma = leer_firma(firma)?;
    fs::write(
        salida,
        firmas::sellar(&cuerpo, clave_publica(clave)?, firma)?,
    )?;
    Ok(())
}

fn clave_publica(ruta: &str) -> Resultado<[u8; 32]> {
    Ok(leer(Path::new(ruta), 32)?
        .try_into()
        .map_err(|_| "la clave pública debe tener 32 bytes, sin cabecera")?)
}

/// Lo que en la app queda fijado al compilar. Aquí se toma de los archivos, así que solo sirve para probar.
pub(crate) struct Telefono {
    incluido: Vec<u8>,
    claves: Vec<Clave>,
    almacen: AlmacenEnCarpeta,
    hoy: Fecha,
}

impl Telefono {
    /// `claves` es una lista separada por comas de archivos, cada uno con `:versión` si se está retirando, o `ninguna`.
    pub(crate) fn nuevo(incluido: &str, claves: &str, carpeta: &str, hoy: &str) -> Resultado<Self> {
        let clave = |texto: &str| -> Resultado<Clave> {
            let (ruta, hasta) = match texto.rsplit_once(':') {
                Some((ruta, version)) if version.bytes().all(|b| b.is_ascii_digit()) => {
                    (ruta, Some(version.parse()?))
                }
                _ => (texto, None),
            };
            Ok(Clave {
                publica: clave_publica(ruta)?,
                hasta_version: hasta,
            })
        };
        let claves = match claves {
            "ninguna" => firmas::CLAVES_DE_PRODUCCION.to_vec(),
            lista => lista.split(',').map(clave).collect::<Resultado<_>>()?,
        };
        Ok(Self {
            incluido: leer(Path::new(incluido), firmas::limites::PAQUETE_COMPLETO_BYTES)?,
            claves,
            almacen: AlmacenEnCarpeta(carpeta.into()),
            hoy: Fecha::desde_texto(hoy)?,
        })
    }

    fn verificador(&self) -> Resultado<Verificador<'_>> {
        Ok(Verificador {
            incluido: &self.incluido,
            huella: firmas::huella(&self.incluido),
            claves: ClavesDeConfianza::nuevas(&self.claves).ok_or("claves no admitidas")?,
        })
    }

    pub(crate) fn instalar(self, paquete: &str) -> Resultado<()> {
        let bytes = leer(Path::new(paquete), firmas::limites::PAQUETE_FIRMADO_BYTES)?;
        let mut almacen = self.almacen.clone();
        let contenido = Contenido(Canal::Publicacion);
        let version = instalar_paquete(
            &self.verificador()?,
            &contenido,
            &mut almacen,
            &bytes,
            self.hoy,
        )?;
        println!("Instalado el paquete {version}");
        Ok(())
    }

    pub(crate) fn abrir(self) -> Resultado<()> {
        let mut almacen = self.almacen.clone();
        let contenido = Contenido(Canal::Publicacion);
        let e: EstadoPaquete =
            abrir_paquete(&self.verificador()?, &contenido, &mut almacen, self.hoy)?.estado;
        println!(
            "version={} procedencia={} vigencia={} guardado_descartado={} marca_sin_comprobar={} version_perdida={}",
            e.version,
            e.procedencia.nombre(),
            e.vigencia.nombre(),
            e.guardado_descartado,
            e.marca_sin_comprobar,
            e.version_perdida
                .map_or("ninguna".to_owned(), |v| v.to_string()),
        );
        Ok(())
    }
}
