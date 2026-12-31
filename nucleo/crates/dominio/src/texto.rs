use crate::ErrorDominio;

pub const MAX_PAQUETE: usize = 256;
pub const MAX_ETIQUETA: usize = 100;
const MAX_COMPONENTE: usize = 512;

pub fn validar_paquete(paquete: &str) -> Result<(), ErrorDominio> {
    if paquete.is_empty() || paquete.len() > MAX_PAQUETE {
        return Err(ErrorDominio::PaqueteInvalido);
    }
    if !paquete
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_')
    {
        return Err(ErrorDominio::PaqueteInvalido);
    }
    Ok(())
}

pub fn validar_componente(componente: &str) -> Result<(), ErrorDominio> {
    if componente.is_empty() || componente.len() > MAX_COMPONENTE {
        return Err(ErrorDominio::ComponenteInvalido);
    }
    if componente.chars().any(|c| c.is_control()) {
        return Err(ErrorDominio::ComponenteInvalido);
    }
    Ok(())
}

pub fn validar_huella(huella: &str) -> Result<(), ErrorDominio> {
    if huella.len() != 64 || !huella.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(ErrorDominio::HuellaInvalida);
    }
    Ok(())
}

/// Quita controles y marcas de dirección. Si no queda ninguna letra ni cifra, usa el paquete.
pub fn sanitizar_etiqueta(etiqueta: &str, paquete: &str) -> String {
    let primera = etiqueta.lines().next().unwrap_or("");
    let limpia: String = primera
        .chars()
        .filter(|c| !c.is_control() && !es_bidi(*c))
        .take(MAX_ETIQUETA)
        .collect();
    let recorte = limpia.trim();
    if !recorte.chars().any(char::is_alphanumeric) {
        paquete.to_string()
    } else {
        recorte.to_string()
    }
}

fn es_bidi(c: char) -> bool {
    matches!(
        c,
        '\u{061C}'
            | '\u{200E}'
            | '\u{200F}'
            | '\u{202A}'
            | '\u{202B}'
            | '\u{202C}'
            | '\u{202D}'
            | '\u{202E}'
            | '\u{2066}'
            | '\u{2067}'
            | '\u{2068}'
            | '\u{2069}'
    )
}

#[cfg(test)]
mod tests {
    use super::sanitizar_etiqueta;

    #[test]
    fn conserva_letras_y_quita_controles_de_direccion() {
        let controles = "\u{061c}\u{200e}\u{200f}\u{202a}\u{202b}\u{202c}\u{202d}\u{202e}\u{2066}\u{2067}\u{2068}\u{2069}";
        assert_eq!(
            sanitizar_etiqueta(
                &format!("Árbol {controles}العربية\nOtro título"),
                "pe.qapaq.prueba"
            ),
            "Árbol العربية"
        );
        assert_eq!(
            sanitizar_etiqueta(controles, "pe.qapaq.prueba"),
            "pe.qapaq.prueba"
        );
        for invisible in ["\u{2800}\u{2800}", "\u{200b}", " . "] {
            assert_eq!(sanitizar_etiqueta(invisible, "pe.ejemplo"), "pe.ejemplo");
        }
    }
}
