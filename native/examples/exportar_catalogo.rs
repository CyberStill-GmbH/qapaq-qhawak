//! Exporta un TSV del mismo catálogo que usa el clasificador Android.
use qhawak::{ACCESIBILIDAD, CONTROL_REMOTO, catalogo::CATALOGO};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut salida = io::BufWriter::new(io::stdout().lock());
    writeln!(salida, "paquete\tcategoria\tproducto\tfuente")?;
    for entrada in CATALOGO {
        let categoria = match entrada.marca {
            CONTROL_REMOTO => "control_remoto",
            ACCESIBILIDAD => "accesibilidad",
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "marca no exportable",
                ));
            }
        };
        if [entrada.paquete, entrada.producto, entrada.fuente]
            .iter()
            .any(|campo| campo.chars().any(char::is_control))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "campo con caracteres de control",
            ));
        }
        writeln!(
            salida,
            "{}\t{}\t{}\t{}",
            entrada.paquete, categoria, entrada.producto, entrada.fuente
        )?;
    }
    salida.flush()
}
