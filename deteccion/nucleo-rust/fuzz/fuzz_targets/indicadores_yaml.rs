//! Todo YAML de familias y de reclasificaciones que se importa produce un paquete que el teléfono acepta. Un byte 0
//! separa los dos archivos.
#![no_main]
use firmas::compilador::{Fuentes, contar, importar};
use firmas::{escribir_indicadores, leer_indicadores};
use libfuzzer_sys::fuzz_target;

const SUPERVISION: &[u8] = b"[{name: Parental, type: watchware, packages: [pe.ejemplo.parental]}]";
const FUENTE: &[u8] =
    b"{repositorio: 'https://a.test', commit: '0000000000000000000000000000000000000000', \
importado: 2026-12-26, licencia: CC-BY-4.0, atribucion: Prueba, en_las_dos_listas: [], \
paquetes_en_varias_familias: [], certificados_en_varias_familias: [], sitios_en_las_dos_listas: [], \
nombres_en_las_dos_listas: []}";

fuzz_target!(|bytes: &[u8]| {
    let mut partes = bytes.splitn(2, |&b| b == 0);
    let espionaje = partes.next().unwrap_or_default();
    let reclasificacion = partes.next().unwrap_or(b"reclasificaciones: []");
    let fuentes = Fuentes {
        espionaje,
        supervision: SUPERVISION,
        fuente: FUENTE,
        reclasificacion,
        tiendas: b"tiendas: []",
    };
    if let Ok(indicadores) = importar(1, fuentes) {
        assert!(contar(fuentes).is_ok());
        let paquete = escribir_indicadores(&indicadores).unwrap();
        assert_eq!(leer_indicadores(&paquete).unwrap(), indicadores);
    }
});
