use crate::Hallazgo;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExplicacionHallazgo {
    pub que_hacer: String,
    pub por_que_importa: String,
    pub evidencia: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiaHallazgo {
    pub titulo: String,
    pub pasos: Vec<String>,
    pub fabricante_sin_verificar: bool,
}

pub fn explicar(hallazgo: &Hallazgo) -> ExplicacionHallazgo {
    if let Some(consejo) = &hallazgo.consejo {
        return ExplicacionHallazgo {
            que_hacer: consejo.que_hacer.clone(),
            por_que_importa: consejo.por_que_importa.clone(),
            evidencia: hallazgo.detalle.clone(),
        };
    }
    let (que_hacer, por_que) = textos(&hallazgo.id);
    ExplicacionHallazgo {
        que_hacer: que_hacer.into(),
        por_que_importa: por_que.into(),
        evidencia: hallazgo.detalle.clone(),
    }
}

pub fn guia(hallazgo: &Hallazgo, fabricante: &str) -> GuiaHallazgo {
    if let Some(consejo) = &hallazgo.consejo {
        return GuiaHallazgo {
            titulo: "Qué hacer ahora".into(),
            pasos: consejo.pasos.clone(),
            fabricante_sin_verificar: false,
        };
    }
    let marca = fabricante.to_ascii_lowercase();
    let samsung = marca.contains("samsung");
    let xiaomi = marca.contains("xiaomi") || marca.contains("redmi") || marca.contains("poco");
    let (titulo, pasos) = pasos_guia(&hallazgo.id, samsung, xiaomi);
    GuiaHallazgo {
        titulo: titulo.into(),
        pasos: pasos.into_iter().map(str::to_string).collect(),
        fabricante_sin_verificar: samsung || xiaomi,
    }
}

fn textos(id: &str) -> (&'static str, &'static str) {
    if id.starts_with("origen:") {
        (
            "Abre la ficha de la app y comprueba si reconoces quién la instaló.",
            "Una app instalada fuera de Google Play puede no haber pasado esa revisión. Eso no prueba que sea maliciosa.",
        )
    } else if id.starts_with("depuracion-") {
        (
            "Si no estás depurando el teléfono, desactiva este ajuste en Opciones de desarrollador.",
            "La depuración permite controlar el teléfono desde un equipo conectado.",
        )
    } else if id.starts_with("accesibilidad:") {
        (
            "Abre Accesibilidad y confirma si autorizaste este servicio.",
            "Un servicio de accesibilidad puede leer la pantalla y pulsar en tu nombre.",
        )
    } else if id.starts_with("admin:") {
        (
            "Abre las apps de administración y confirma si autorizaste esta app.",
            "Un administrador puede cambiar bloqueos y dificultar la desinstalación.",
        )
    } else if id.starts_with("remoto:") {
        (
            "Comprueba si instalaste esta app de control remoto y si todavía la usas.",
            "Una app de control remoto del catálogo puede permitir que otra persona vea o maneje el teléfono.",
        )
    } else {
        (
            "Revisa este resultado y decide si lo reconoces.",
            "Este resultado describe lo que Android dejó comprobar en esta revisión.",
        )
    }
}

fn pasos_guia(id: &str, samsung: bool, xiaomi: bool) -> (&'static str, Vec<&'static str>) {
    if id.starts_with("depuracion-") {
        (
            "Desactivar la depuración",
            vec![
                "Abre Ajustes en tu teléfono.",
                "Entra en Opciones de desarrollador.",
                "Desactiva Depuración USB o Depuración inalámbrica.",
                "Vuelve a Qhawak y realiza una nueva comprobación.",
            ],
        )
    } else if id.starts_with("accesibilidad:") {
        (
            "Revisar el servicio de accesibilidad",
            vec![
                "Abre Ajustes en tu teléfono.",
                "Entra en Accesibilidad.",
                "Abre el servicio y desactívalo si no lo reconoces.",
                "Vuelve a Qhawak y realiza una nueva comprobación.",
            ],
        )
    } else if id.starts_with("admin:") {
        (
            "Revisar la administración del dispositivo",
            vec![
                "Abre Ajustes en tu teléfono.",
                "Entra en Seguridad y en Aplicaciones de administración.",
                "Desactiva la app si no la reconoces.",
                "Vuelve a Qhawak y realiza una nueva comprobación.",
            ],
        )
    } else {
        let apps = if samsung {
            "Ve a Aplicaciones."
        } else if xiaomi {
            "Ve a Aplicaciones y luego a Administrar aplicaciones."
        } else {
            "Ve a Apps o Aplicaciones."
        };
        (
            "Revisar la aplicación",
            vec![
                "Abre Ajustes en tu teléfono.",
                apps,
                "Busca la app y comprueba si la reconoces. No la desinstales como primer paso.",
                "Si decides quitarla, hazlo desde esa ficha y confirma.",
            ],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EstadoHallazgo, Gravedad, Hallazgo, TipoHallazgo};

    fn hallazgo(id: &str) -> Hallazgo {
        Hallazgo::nuevo(
            id,
            TipoHallazgo::App,
            EstadoHallazgo::PorRevisar,
            Gravedad::Alta,
            "App",
            "evidencia técnica",
            Some("pe.ejemplo".into()),
            Some("App".into()),
        )
    }

    #[test]
    fn la_guia_de_origen_no_empieza_por_desinstalar() {
        let guia = guia(&hallazgo("origen:pe.ejemplo"), "Google");
        assert!(guia.pasos[0].contains("Ajustes"));
        assert!(!guia.pasos[0].to_lowercase().contains("desinstal"));
        assert!(guia
            .pasos
            .iter()
            .any(|paso| paso.contains("No la desinstales como primer paso")));
    }

    #[test]
    fn samsung_y_xiaomi_quedan_sin_verificar() {
        assert!(guia(&hallazgo("origen:pe.ejemplo"), "samsung").fabricante_sin_verificar);
        assert!(guia(&hallazgo("origen:pe.ejemplo"), "Xiaomi").fabricante_sin_verificar);
        assert!(!guia(&hallazgo("origen:pe.ejemplo"), "Google").fabricante_sin_verificar);
    }
}
