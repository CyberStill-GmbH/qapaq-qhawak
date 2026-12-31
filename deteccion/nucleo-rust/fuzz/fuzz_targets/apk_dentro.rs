//! Mete los bytes en un ZIP correcto, para que el fuzzing llegue al manifiesto, al código y a lo incrustado. El primer
//! byte elige dónde.
#![no_main]
use analisis_apk::Analizador;
use aplicacion::{
    AnalizadorApk, Continuar, Control, ErrorLectura, FuenteApk, LimitesAnalisis, SolicitudAnalisis,
};
use dominio::{InformadoPorAndroid, Paquete};
use libfuzzer_sys::fuzz_target;

struct Archivo(Vec<u8>);
impl FuenteApk for Archivo {
    fn tamano(&self) -> Result<u64, ErrorLectura> {
        Ok(self.0.len() as u64)
    }
    fn leer(&self, desde: u64, destino: &mut [u8]) -> Result<usize, ErrorLectura> {
        let resto = self.0.get(desde as usize..).unwrap_or(&[]);
        let n = resto.len().min(destino.len());
        destino[..n].copy_from_slice(&resto[..n]);
        Ok(n)
    }
}

struct Siempre;
impl Control for Siempre {
    fn continuar(&self) -> Continuar {
        Continuar::Si
    }
}

fn zip(nombre: &[u8], datos: &[u8]) -> Vec<u8> {
    let largo = (datos.len() as u32).to_le_bytes();
    let medidas = [[0; 4], largo, largo].concat();
    let nombre_largo = (nombre.len() as u32).to_le_bytes();
    let local = [b"PK\x03\x04\0\0\0\0\0\0\0\0\0\0", &medidas[..], &nombre_largo, nombre, datos].concat();
    let central = [
        b"PK\x01\x02\0\0\0\0\0\0\0\0\0\0\0\0",
        &medidas[..],
        &nombre_largo,
        &[0; 14],
        nombre,
    ]
    .concat();
    let fin = [
        b"PK\x05\x06\0\0\0\0\x01\0\x01\0",
        &(central.len() as u32).to_le_bytes()[..],
        &(local.len() as u32).to_le_bytes(),
        &[0; 2],
    ]
    .concat();
    [local, central, fin].concat()
}

fuzz_target!(|bytes: &[u8]| {
    let Some((&donde, datos)) = bytes.split_first() else {
        return;
    };
    let nombre: &[u8] = [&b"AndroidManifest.xml"[..], b"classes.dex", b"assets/x"][usize::from(donde % 3)];
    let informado = InformadoPorAndroid::solo_paquete(Paquete::nuevo("pe.ejemplo.app").unwrap());
    let base = Archivo(zip(nombre, datos));
    let solicitud = SolicitudAnalisis {
        base: &base,
        divisiones: vec![],
        informado: &informado,
    };
    let limites = LimitesAnalisis {
        piezas: 1,
        entradas: 500,
        bloque: 1024,
        descomprimido: 4 << 20,
        por_entrada: 1 << 20,
        en_memoria: 256 << 10,
        filas_dex: 50_000,
        incrustados: 8,
        entropia_desde: 1024,
        entropia_minima: 7900,
    };
    // El envoltorio es válido: siempre se abre.
    let analisis = Analizador.analizar(&solicitud, &limites, &Siempre).unwrap();
    assert!(!analisis.anomalias.contains(&dominio::Anomalia::CabecerasDistintas));
});
