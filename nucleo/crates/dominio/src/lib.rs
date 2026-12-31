//! Entidades, reglas de gravedad y errores del núcleo. Sin dependencias del proyecto.

mod catalogo;
mod error;
mod explicacion;
mod hallazgo;
mod resumen;
mod texto;

pub use catalogo::{
    clasificar, clasificar_lote, MARCA_ACCESIBILIDAD_CONOCIDA, MARCA_CONTROL_REMOTO,
};
pub use error::ErrorDominio;
pub use explicacion::{explicar, guia, ExplicacionHallazgo, GuiaHallazgo};
pub use hallazgo::{Consejo, EstadoHallazgo, Gravedad, Hallazgo, TipoHallazgo};
pub use resumen::{construir_resumen, ResumenRevision, SIN_COMPROBAR_ACCESOS};
pub use texto::{sanitizar_etiqueta, MAX_ETIQUETA, MAX_PAQUETE};

/// Evalúa las observaciones ya sanitizadas y produce hallazgos.
pub fn evaluar(observacion: &ObservacionDispositivo) -> Result<Vec<Hallazgo>, ErrorDominio> {
    observacion.validar()?;
    let mut hallazgos = Vec::new();
    hallazgos.extend(depuracion(observacion));
    hallazgos.extend(accesibilidad(observacion)?);
    hallazgos.extend(administradores(observacion)?);
    hallazgos.extend(control_remoto(observacion)?);
    hallazgos.extend(origen(observacion)?);
    Ok(hallazgos)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObservacionDispositivo {
    pub instante_epoch_ms: i64,
    pub paquete_propio: String,
    pub certificado_propio_sha256: String,
    pub apps: Vec<AppObservada>,
    pub accesibilidad: Vec<ServicioObservado>,
    pub administradores: Vec<AdminObservado>,
    pub depuracion_usb: LecturaAjuste,
    pub depuracion_inalambrica: LecturaAjuste,
    pub api: u32,
}

impl ObservacionDispositivo {
    pub fn validar(&self) -> Result<(), ErrorDominio> {
        texto::validar_paquete(&self.paquete_propio)?;
        texto::validar_huella(&self.certificado_propio_sha256)?;
        if self.apps.len() > 4_000 {
            return Err(ErrorDominio::InventarioDemasiadoGrande);
        }
        for app in &self.apps {
            app.validar()?;
        }
        for servicio in &self.accesibilidad {
            servicio.validar()?;
        }
        for admin in &self.administradores {
            admin.validar()?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppObservada {
    pub paquete: String,
    pub etiqueta: String,
    pub sistema: bool,
    pub instalador: Option<String>,
    pub certificado_sha256: Option<String>,
}

impl AppObservada {
    fn validar(&self) -> Result<(), ErrorDominio> {
        texto::validar_paquete(&self.paquete)?;
        if let Some(instalador) = &self.instalador {
            texto::validar_paquete(instalador)?;
        }
        if let Some(huella) = &self.certificado_sha256 {
            texto::validar_huella(huella)?;
        }
        Ok(())
    }

    fn es_propia(&self, observacion: &ObservacionDispositivo) -> bool {
        self.paquete == observacion.paquete_propio
            && self
                .certificado_sha256
                .as_deref()
                .is_some_and(|h| h.eq_ignore_ascii_case(&observacion.certificado_propio_sha256))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServicioObservado {
    pub paquete: String,
    pub componente: String,
    pub etiqueta: String,
}

impl ServicioObservado {
    fn validar(&self) -> Result<(), ErrorDominio> {
        texto::validar_paquete(&self.paquete)?;
        texto::validar_componente(&self.componente)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdminObservado {
    pub paquete: String,
    pub componente: String,
    pub etiqueta: String,
}

impl AdminObservado {
    fn validar(&self) -> Result<(), ErrorDominio> {
        texto::validar_paquete(&self.paquete)?;
        texto::validar_componente(&self.componente)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LecturaAjuste {
    Activada,
    Desactivada,
    NoComprobable,
    NoAplica,
}

fn depuracion(obs: &ObservacionDispositivo) -> Vec<Hallazgo> {
    let mut out = Vec::new();
    out.push(hallazgo_interruptor(
        "depuracion-usb",
        "Depuración USB",
        obs.depuracion_usb,
        obs.api < 37,
    ));
    if obs.api >= 30 {
        out.push(hallazgo_interruptor(
            "depuracion-inalambrica",
            "Depuración inalámbrica",
            obs.depuracion_inalambrica,
            true,
        ));
    } else {
        out.push(Hallazgo::nuevo(
            "depuracion-inalambrica",
            TipoHallazgo::Configuracion,
            EstadoHallazgo::Informativo,
            Gravedad::Informativa,
            "Depuración inalámbrica",
            "El ajuste de vinculación por Wi-Fi requiere Android 11 o posterior.",
            None,
            None,
        ));
    }
    out
}

fn hallazgo_interruptor(
    id: &str,
    titulo: &str,
    lectura: LecturaAjuste,
    cero_visible: bool,
) -> Hallazgo {
    match lectura {
        LecturaAjuste::Activada => Hallazgo::nuevo(
            id,
            TipoHallazgo::Configuracion,
            EstadoHallazgo::PorRevisar,
            Gravedad::Alta,
            titulo,
            "Activada. Puedes desactivarla en Opciones de desarrollador.",
            None,
            None,
        ),
        LecturaAjuste::Desactivada if cero_visible => Hallazgo::nuevo(
            id,
            TipoHallazgo::Configuracion,
            EstadoHallazgo::Correcto,
            Gravedad::Informativa,
            titulo,
            "Desactivada según el ajuste del sistema.",
            None,
            None,
        ),
        _ => Hallazgo::nuevo(
            id,
            TipoHallazgo::Configuracion,
            EstadoHallazgo::NoComprobable,
            Gravedad::Media,
            titulo,
            "Android limita la lectura de este ajuste. Comprueba el interruptor en Opciones de desarrollador.",
            None,
            None,
        ),
    }
}

fn accesibilidad(obs: &ObservacionDispositivo) -> Result<Vec<Hallazgo>, ErrorDominio> {
    if obs.accesibilidad.is_empty() {
        return Ok(vec![Hallazgo::nuevo(
            "accesibilidad-vacia",
            TipoHallazgo::Acceso,
            EstadoHallazgo::Correcto,
            Gravedad::Informativa,
            "Servicios de accesibilidad",
            "Android no informó servicios activos en este perfil.",
            None,
            None,
        )]);
    }
    let mut out = Vec::new();
    for servicio in &obs.accesibilidad {
        let marca = clasificar(servicio.paquete.as_bytes());
        let (estado, gravedad, detalle) = if marca & MARCA_ACCESIBILIDAD_CONOCIDA != 0 {
            (
                EstadoHallazgo::Informativo,
                Gravedad::Informativa,
                "Identificador incluido en el catálogo. Confirma que reconoces este servicio.",
            )
        } else {
            (
                EstadoHallazgo::PorRevisar,
                Gravedad::Media,
                "Identificador fuera del catálogo. Revisa si autorizaste este servicio.",
            )
        };
        let etiqueta = sanitizar_etiqueta(&servicio.etiqueta, &servicio.paquete);
        out.push(Hallazgo::nuevo(
            &format!("accesibilidad:{}", servicio.componente),
            TipoHallazgo::Acceso,
            estado,
            gravedad,
            &etiqueta,
            &format!("{}/{}\n{detalle}", servicio.paquete, servicio.componente),
            Some(servicio.paquete.clone()),
            Some(etiqueta.clone()),
        ));
    }
    Ok(out)
}

fn administradores(obs: &ObservacionDispositivo) -> Result<Vec<Hallazgo>, ErrorDominio> {
    if obs.administradores.is_empty() {
        return Ok(vec![Hallazgo::nuevo(
            "admin-vacio",
            TipoHallazgo::Acceso,
            EstadoHallazgo::Correcto,
            Gravedad::Informativa,
            "Administración del dispositivo",
            "Android no informó administradores activos en este perfil.",
            None,
            None,
        )]);
    }
    let mut out = Vec::new();
    for admin in &obs.administradores {
        let etiqueta = sanitizar_etiqueta(&admin.etiqueta, &admin.paquete);
        out.push(Hallazgo::nuevo(
            &format!("admin:{}", admin.componente),
            TipoHallazgo::Acceso,
            EstadoHallazgo::PorRevisar,
            Gravedad::Media,
            &etiqueta,
            &format!(
                "{}\nComprueba su autorización en Seguridad → Aplicaciones de administración.",
                admin.componente
            ),
            Some(admin.paquete.clone()),
            Some(etiqueta.clone()),
        ));
    }
    Ok(out)
}

fn control_remoto(obs: &ObservacionDispositivo) -> Result<Vec<Hallazgo>, ErrorDominio> {
    let mut out = Vec::new();
    for app in &obs.apps {
        if clasificar(app.paquete.as_bytes()) & MARCA_CONTROL_REMOTO != 0 {
            let etiqueta = sanitizar_etiqueta(&app.etiqueta, &app.paquete);
            out.push(Hallazgo::nuevo(
                &format!("remoto:{}", app.paquete),
                TipoHallazgo::App,
                EstadoHallazgo::PorRevisar,
                Gravedad::Media,
                &etiqueta,
                &format!(
                    "{}\nAplicación de control remoto del catálogo. Comprueba si la instalaste.",
                    app.paquete
                ),
                Some(app.paquete.clone()),
                Some(etiqueta.clone()),
            ));
        }
    }
    if out.is_empty() {
        out.push(Hallazgo::nuevo(
            "remoto-vacio",
            TipoHallazgo::App,
            EstadoHallazgo::Correcto,
            Gravedad::Informativa,
            "Control remoto",
            "Ningún identificador visible coincide con el catálogo de control remoto.",
            None,
            None,
        ));
    }
    Ok(out)
}

fn origen(obs: &ObservacionDispositivo) -> Result<Vec<Hallazgo>, ErrorDominio> {
    let mut out = Vec::new();
    let mut de_usuario = 0usize;
    for app in obs.apps.iter().filter(|a| !a.sistema) {
        de_usuario += 1;
        if app.es_propia(obs) {
            continue;
        }
        match app.instalador.as_deref() {
            Some("com.android.vending") => {}
            None => {
                let etiqueta = sanitizar_etiqueta(&app.etiqueta, &app.paquete);
                out.push(Hallazgo::nuevo(
                    &format!("origen:{}", app.paquete),
                    TipoHallazgo::App,
                    EstadoHallazgo::NoComprobable,
                    Gravedad::Media,
                    &etiqueta,
                    &format!(
                        "{}\nAndroid no indica el instalador. El origen queda sin verificar.",
                        app.paquete
                    ),
                    Some(app.paquete.clone()),
                    Some(etiqueta.clone()),
                ));
            }
            Some(instalador) => {
                let etiqueta = sanitizar_etiqueta(&app.etiqueta, &app.paquete);
                out.push(Hallazgo::nuevo(
                    &format!("origen:{}", app.paquete),
                    TipoHallazgo::App,
                    EstadoHallazgo::PorRevisar,
                    Gravedad::Alta,
                    &etiqueta,
                    &format!(
                        "{}\nAndroid identifica a {instalador} como instalador registrado, fuera de Google Play.",
                        app.paquete
                    ),
                    Some(app.paquete.clone()),
                    Some(etiqueta.clone()),
                ));
            }
        }
    }
    if out.is_empty() {
        out.push(Hallazgo::nuevo(
            "origen-vacio",
            TipoHallazgo::App,
            EstadoHallazgo::Correcto,
            Gravedad::Informativa,
            "Origen de las aplicaciones",
            &format!(
                "Aplicaciones de usuario visibles: {de_usuario}. Todas las consultadas indican Google Play como instalador."
            ),
            None,
            None,
        ));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> ObservacionDispositivo {
        ObservacionDispositivo {
            instante_epoch_ms: 1,
            paquete_propio: "pe.qapaq.qhawak.personal".into(),
            certificado_propio_sha256: "aa".repeat(32),
            apps: vec![AppObservada {
                paquete: "pe.qapaq.qhawak.personal".into(),
                etiqueta: "Qhawak".into(),
                sistema: false,
                instalador: None,
                certificado_sha256: Some("aa".repeat(32)),
            }],
            accesibilidad: vec![],
            administradores: vec![],
            depuracion_usb: LecturaAjuste::Desactivada,
            depuracion_inalambrica: LecturaAjuste::NoAplica,
            api: 28,
        }
    }

    #[test]
    fn qhawak_no_se_marca_si_coinciden_paquete_y_certificado() {
        let hallazgos = evaluar(&base()).expect("evaluar");
        assert!(hallazgos
            .iter()
            .all(|h| h.paquete.as_deref() != Some("pe.qapaq.qhawak.personal")));
    }

    #[test]
    fn mismo_paquete_con_otro_certificado_si_se_marca() {
        let mut obs = base();
        obs.apps[0].certificado_sha256 = Some("bb".repeat(32));
        let hallazgos = evaluar(&obs).expect("evaluar");
        assert!(hallazgos
            .iter()
            .any(|h| h.id == "origen:pe.qapaq.qhawak.personal"));
    }

    #[test]
    fn control_remoto_nunca_es_alerta_de_espia() {
        let mut obs = base();
        obs.apps.push(AppObservada {
            paquete: "com.anydesk.anydeskandroid".into(),
            etiqueta: "AnyDesk".into(),
            sistema: false,
            instalador: Some("com.android.vending".into()),
            certificado_sha256: Some("cc".repeat(32)),
        });
        let hallazgos = evaluar(&obs).expect("evaluar");
        let remoto = hallazgos
            .iter()
            .find(|h| h.id.starts_with("remoto:"))
            .expect("remoto");
        assert_eq!(remoto.estado, EstadoHallazgo::PorRevisar);
        assert!(!remoto.abre_alerta_espia);
    }

    #[test]
    fn lectura_usb_desconocida_no_es_cero_ni_segura() {
        let mut obs = base();
        obs.depuracion_usb = LecturaAjuste::NoComprobable;
        let hallazgos = evaluar(&obs).expect("evaluar");
        let usb = hallazgos
            .iter()
            .find(|h| h.id == "depuracion-usb")
            .expect("usb");
        assert_eq!(usb.estado, EstadoHallazgo::NoComprobable);
    }
}
