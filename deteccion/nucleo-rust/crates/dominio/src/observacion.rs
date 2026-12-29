//! Lo que el recolector vio de una app o del dispositivo.

use std::collections::BTreeSet;

use crate::{
    Coincidencias, DetalleAccesos, Fecha, HuellaSha1, HuellaSha256, IdSenal, Identidad, Instante,
    Lectura, Motivo, Origen, Paquete, Rasgo, SenalDispositivo, Senales, Valor,
};

/// Paquete de Google Play Store como instalador.
pub const INSTALADOR_PLAY: &str = "com.android.vending";

/// Cuándo se instaló y se actualizó una app, según el reloj del teléfono, y si puede abrirse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstalacionApp {
    /// Primera instalación.
    pub instalada: Lectura<Instante>,
    /// Última instalación o actualización.
    pub actualizada: Lectura<Instante>,
    /// `false` si está desactivada en Ajustes. Entonces tampoco muestra su icono.
    pub habilitada: Lectura<bool>,
}

impl Default for InstalacionApp {
    fn default() -> Self {
        Self {
            instalada: Lectura::NoComprobable(Motivo::NoInformada),
            actualizada: Lectura::NoComprobable(Motivo::NoInformada),
            habilitada: Lectura::NoComprobable(Motivo::NoInformada),
        }
    }
}

/// Observación de una app instalada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservacionApp {
    /// Identificador.
    pub paquete: Paquete,
    /// `longVersionCode`.
    pub version_codigo: Lectura<u64>,
    /// Nombre visible. Lo elige la app observada: es texto hostil.
    pub etiqueta: Lectura<String>,
    /// Instalador registrado. `Ausente` significa que Android respondió que no hay ninguno. Una instalación por
    /// ADB puede declarar otro.
    pub instalador: Lectura<Paquete>,
    /// App que pidió la instalación, según el sistema. Sirve para detectar un instalador falseado.
    pub iniciador: Lectura<Paquete>,
    /// Certificados del iniciador, según el sistema.
    pub iniciador_certificados_sha256: Lectura<BTreeSet<HuellaSha256>>,
    /// Certificados de firma vigentes.
    pub certificados_sha256: Lectura<BTreeSet<HuellaSha256>>,
    /// Certificados que tuvo antes y que autorizaron el cambio, según Android. No incluye los vigentes.
    pub certificados_anteriores: Lectura<BTreeSet<HuellaSha256>>,
    /// Los vigentes en SHA-1, solo para comparar con indicadores externos.
    pub certificados_sha1: Lectura<BTreeSet<HuellaSha1>>,
    /// Señales recolectadas.
    pub senales: Senales,
    /// Detalle de algunos accesos. Las reglas no lo usan.
    pub detalle: DetalleAccesos,
    /// Cuándo se instaló y se actualizó, y si puede abrirse.
    pub instalacion: InstalacionApp,
    /// Cómo se ve en el lanzador. Solo se lee si hay apps protegidas con las que comparar.
    pub visible: Visible,
}

impl ObservacionApp {
    /// Interpreta quién instaló la app. El instalador registrado puede falsearse, así que solo se cree a Google Play
    /// si el sistema confirma que lo pidió ella y que viene preinstalada. Sin esa confirmación queda la duda. Una
    /// tienda que no se pudo verificar cuenta como otro origen.
    pub fn origen(&self, tienda_verificada: Valor) -> Origen {
        self.origen_y_duda(tienda_verificada).0
    }

    /// Origen y, si no se pudo determinar, el motivo.
    fn origen_y_duda(&self, tienda_verificada: Valor) -> (Origen, Option<Motivo>) {
        let es_play = |p: &Paquete| p.texto() == INSTALADOR_PLAY;
        let iniciador_ajeno = self.iniciador.dato().is_some_and(|p| !es_play(p));
        match &self.instalador {
            Lectura::Presente(p) if es_play(p) && !iniciador_ajeno => {
                let del_sistema = IdSenal::Rasgo(Rasgo::IniciadorDelSistema);
                match (&self.iniciador, self.senales.valor(del_sistema)) {
                    (Lectura::Presente(_), Lectura::Presente(())) => (Origen::Play, None),
                    // Otra app ocupa el nombre de Google Play.
                    (Lectura::Presente(_), Lectura::Ausente) => (Origen::Otro, None),
                    (Lectura::NoComprobable(m), _) => (Origen::NoComprobable, Some(*m)),
                    (Lectura::Presente(_), Lectura::NoComprobable(m)) => {
                        (Origen::NoComprobable, Some(m))
                    }
                    (Lectura::Ausente, _) => {
                        (Origen::NoComprobable, Some(Motivo::InstaladorNoRegistrado))
                    }
                }
            }
            Lectura::Presente(p) if !es_play(p) && tienda_verificada == Lectura::Presente(()) => {
                (Origen::TiendaFabricante, None)
            }
            Lectura::Presente(_) => (Origen::Otro, None),
            _ if iniciador_ajeno => (Origen::Otro, None),
            Lectura::Ausente => (Origen::Desconocido, Some(Motivo::InstaladorNoRegistrado)),
            Lectura::NoComprobable(m) => (Origen::NoComprobable, Some(*m)),
        }
    }

    /// Android ya no dice quién la instaló, y otras veces sí lo dice. Hasta Android 10 nunca confirma a Google Play: ahí
    /// la duda es de siempre y no significa que haya desaparecido nada.
    pub fn origen_perdido(&self, tienda_verificada: Valor) -> bool {
        let duda = self.origen_y_duda(tienda_verificada).1;
        duda.is_some_and(|motivo| motivo != Motivo::VersionAndroid)
    }

    /// Señales recolectadas más las que calcula el motor. `adverso` indica que una revisión anterior vio que venía de
    /// fuera de Google Play y que ahora ese dato se perdió.
    pub fn senales_completas(&self, coincidencias: &Coincidencias, adverso: bool) -> Senales {
        let (origen, duda) = if adverso {
            (Origen::Otro, None)
        } else {
            self.origen_y_duda(coincidencias.tienda_verificada)
        };
        let si = |condicion| {
            if condicion {
                Lectura::Presente(())
            } else {
                Lectura::Ausente
            }
        };
        let (play, fuera) = match duda {
            Some(motivo) => (
                Lectura::NoComprobable(motivo),
                Lectura::NoComprobable(motivo),
            ),
            None => (si(origen == Origen::Play), si(origen != Origen::Play)),
        };
        // Hasta Android 10 el sistema no lo confirma de ninguna app: avisar de todas no ayudaría a nadie.
        let sin_confirmar = match duda {
            // Si falta nuestro permiso, la duda es nuestra y también afectaría a todas.
            Some(motivo @ (Motivo::VersionAndroid | Motivo::PermisoFaltante)) => {
                Lectura::NoComprobable(motivo)
            }
            otra => si(otra.is_some()),
        };
        let mut senales = self.senales.clone();
        for (id, valor) in [
            (IdSenal::Rasgo(Rasgo::InstaladorFueraDePlay), fuera),
            (IdSenal::Rasgo(Rasgo::OrigenPlay), play),
            (IdSenal::Rasgo(Rasgo::OrigenSinConfirmar), sin_confirmar),
            (
                IdSenal::Rasgo(Rasgo::TiendaVerificada),
                match coincidencias.tienda_verificada {
                    Lectura::Presente(()) => si(origen == Origen::TiendaFabricante),
                    otra => otra,
                },
            ),
            (
                IdSenal::Identidad(Identidad::EspionajeConfirmado),
                coincidencias.espionaje,
            ),
            (
                IdSenal::Identidad(Identidad::SupervisionConfirmada),
                coincidencias.supervision,
            ),
            (
                IdSenal::Identidad(Identidad::DobleUsoConfirmado),
                coincidencias.doble_uso,
            ),
            (
                IdSenal::Identidad(Identidad::SoloPaqueteNoEspia),
                coincidencias.solo_paquete_no_espia,
            ),
            (
                IdSenal::Identidad(Identidad::FirmaDistintaNoEspia),
                coincidencias.firma_distinta_no_espia,
            ),
            (
                IdSenal::Identidad(Identidad::SoloCertificadoDobleUso),
                coincidencias.solo_certificado_doble_uso,
            ),
            (
                IdSenal::Identidad(Identidad::SoloCertificado),
                coincidencias.solo_certificado,
            ),
            (
                IdSenal::Identidad(Identidad::SoloPaquete),
                coincidencias.solo_paquete,
            ),
            (
                IdSenal::Rasgo(Rasgo::PagoPredeterminado),
                self.detalle.nfc.elegida_para_pagar,
            ),
            (
                IdSenal::Rasgo(Rasgo::NombreParecido),
                coincidencias.apariencia.nombre,
            ),
            (
                IdSenal::Rasgo(Rasgo::IconoParecido),
                coincidencias.apariencia.icono,
            ),
            (
                IdSenal::Rasgo(Rasgo::PaqueteDeProtegida),
                coincidencias.apariencia.paquete,
            ),
        ] {
            senales.fijar(id, valor);
        }
        senales
    }
}

/// Nombre e icono de su actividad en el lanzador, que pueden no ser los de la app.
#[derive(Clone, PartialEq, Eq)]
pub struct Visible {
    /// Nombre.
    pub nombre: Lectura<String>,
    /// Icono reducido.
    pub icono: Lectura<Icono>,
}

impl Default for Visible {
    fn default() -> Self {
        Self {
            nombre: Lectura::NoComprobable(Motivo::NoInformada),
            icono: Lectura::NoComprobable(Motivo::NoInformada),
        }
    }
}

impl std::fmt::Debug for Visible {
    /// Sin el nombre: esto podría acabar en un registro.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Visible(..)")
    }
}

/// Icono de 32 × 32 en grises, sin la forma que le da el lanzador.
#[derive(Clone, PartialEq, Eq)]
pub struct Icono(Vec<u8>);

impl Icono {
    /// Puntos por lado.
    pub const LADO: usize = 32;

    /// `None` si no son exactamente sus puntos, por filas.
    pub fn nuevo(grises: Vec<u8>) -> Option<Self> {
        (grises.len() == Self::LADO * Self::LADO).then_some(Self(grises))
    }

    /// Gris de un punto. Fuera del icono, negro.
    pub fn punto(&self, x: usize, y: usize) -> u8 {
        let dentro = x < Self::LADO && y < Self::LADO;
        let punto = dentro.then(|| self.0.get(y * Self::LADO + x)).flatten();
        punto.copied().unwrap_or_default()
    }
}

impl std::fmt::Debug for Icono {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Icono(..)")
    }
}

/// Días desde el parche a partir de los que se dice que es antiguo. Es una propuesta sin medir: ver S08.
const PARCHE_ANTIGUO: i64 = 365;

impl ObservacionDispositivo {
    /// Señales recolectadas más la antigüedad del parche.
    pub fn senales_completas(&self, hoy: Fecha) -> Senales {
        let antiguo = match &self.parche_seguridad {
            Lectura::Presente(parche) => match hoy.dias_desde(*parche) {
                // El reloj está atrasado: no se sabe.
                ..0 => Lectura::NoComprobable(Motivo::ErrorLectura),
                dias if dias > PARCHE_ANTIGUO => Lectura::Presente(()),
                _ => Lectura::Ausente,
            },
            Lectura::Ausente => Lectura::NoComprobable(Motivo::ErrorLectura),
            Lectura::NoComprobable(motivo) => Lectura::NoComprobable(*motivo),
        };
        let mut senales = self.senales.clone();
        senales.fijar(
            IdSenal::Dispositivo(SenalDispositivo::ParcheAntiguo),
            antiguo,
        );
        // No encontrar indicios no prueba nada, lo diga quien lo diga.
        let root = IdSenal::Dispositivo(SenalDispositivo::IndiciosRoot);
        if senales.valor(root) == Lectura::Ausente {
            senales.fijar(root, Lectura::NoComprobable(Motivo::RestringidoPorSistema));
        }
        senales
    }
}

/// Observación del dispositivo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservacionDispositivo {
    /// Nivel de API de Android.
    pub nivel_api: u16,
    /// Fecha del parche de seguridad.
    pub parche_seguridad: Lectura<Fecha>,
    /// Señales recolectadas.
    pub senales: Senales,
}

#[cfg(test)]
mod tests {
    use super::{INSTALADOR_PLAY, ObservacionApp};
    use crate::{
        Coincidencias, DetalleAccesos, IdSenal, Lectura, Motivo, Origen, Paquete, Rasgo, Senales,
        Valor,
    };

    const SI: Valor = Lectura::Presente(());
    const NO: Valor = Lectura::Ausente;
    const TIENDA: &str = "pe.ejemplo.tienda";

    fn app(instalador: Lectura<&str>, iniciador: Lectura<&str>) -> ObservacionApp {
        let paquete = |lectura| match lectura {
            Lectura::Presente(t) => Lectura::Presente(Paquete::nuevo(t).unwrap()),
            Lectura::Ausente => Lectura::Ausente,
            Lectura::NoComprobable(m) => Lectura::NoComprobable(m),
        };
        let duda = Motivo::ErrorLectura;
        let mut senales = Senales::default();
        senales.fijar(IdSenal::Rasgo(Rasgo::IniciadorDelSistema), SI);
        ObservacionApp {
            paquete: Paquete::nuevo("pe.ejemplo.app").unwrap(),
            version_codigo: Lectura::NoComprobable(duda),
            etiqueta: Lectura::Ausente,
            instalador: paquete(instalador),
            iniciador: paquete(iniciador),
            certificados_anteriores: Lectura::Ausente,
            iniciador_certificados_sha256: Lectura::NoComprobable(duda),
            certificados_sha256: Lectura::NoComprobable(duda),
            certificados_sha1: Lectura::NoComprobable(duda),
            senales,
            detalle: DetalleAccesos::default(),
            instalacion: crate::InstalacionApp::default(),
            visible: Default::default(),
        }
    }

    #[test]
    fn distingue_los_cinco_origenes() {
        let duda = Lectura::NoComprobable(Motivo::ErrorLectura);
        let play = Lectura::Presente(INSTALADOR_PLAY);
        let tienda = Lectura::Presente(TIENDA);
        let adb = Lectura::Presente("com.android.shell");
        for (instalador, iniciador, verificada, esperado) in [
            (play, play, NO, Origen::Play),
            // Sin saber quién lo pidió, el instalador puede ser falso.
            (play, duda, NO, Origen::NoComprobable),
            (play, NO_PAQUETE, NO, Origen::NoComprobable),
            // ADB puede declarar Play como instalador, pero el sistema anota quién lo pidió.
            (play, adb, NO, Origen::Otro),
            (play, adb, SI, Origen::Otro),
            (tienda, tienda, SI, Origen::TiendaFabricante),
            (tienda, tienda, NO, Origen::Otro),
            (tienda, tienda, duda_valor(), Origen::Otro),
            (NO_PAQUETE, duda, NO, Origen::Desconocido),
            (NO_PAQUETE, play, NO, Origen::Desconocido),
            (NO_PAQUETE, adb, NO, Origen::Otro),
            (duda, duda, NO, Origen::NoComprobable),
            (duda, adb, NO, Origen::Otro),
        ] {
            assert_eq!(
                app(instalador, iniciador).origen(verificada),
                esperado,
                "{instalador:?} {iniciador:?} {verificada:?}"
            );
        }
    }

    #[test]
    fn google_play_se_confirma_con_el_sistema() {
        let play = Lectura::Presente(INSTALADOR_PLAY);
        for (del_sistema, esperado) in [
            (SI, Origen::Play),
            (NO, Origen::Otro),
            (duda_valor(), Origen::NoComprobable),
        ] {
            let mut app = app(play, play);
            app.senales
                .fijar(IdSenal::Rasgo(Rasgo::IniciadorDelSistema), del_sistema);
            assert_eq!(app.origen(NO), esperado);
        }
    }

    const NO_PAQUETE: Lectura<&str> = Lectura::Ausente;

    fn duda_valor() -> Valor {
        Lectura::NoComprobable(Motivo::ErrorLectura)
    }

    #[test]
    fn un_instalador_sin_registrar_no_demuestra_origen() {
        let coincidencias = Coincidencias {
            tienda_verificada: NO,
            ..Coincidencias::no_comprobables(Motivo::NoInformada)
        };
        let leer = |instalador| {
            let iniciador = match instalador {
                Lectura::Presente(_) => instalador,
                _ => Lectura::Ausente,
            };
            let senales = app(instalador, iniciador).senales_completas(&coincidencias, false);
            [
                Rasgo::InstaladorFueraDePlay,
                Rasgo::OrigenPlay,
                Rasgo::OrigenSinConfirmar,
            ]
            .map(|r| senales.valor(IdSenal::Rasgo(r)))
        };
        assert_eq!(leer(Lectura::Presente(INSTALADOR_PLAY)), [NO, SI, NO]);
        assert_eq!(leer(Lectura::Presente(TIENDA)), [SI, NO, NO]);
        assert_eq!(
            leer(Lectura::Ausente),
            [
                Lectura::NoComprobable(Motivo::InstaladorNoRegistrado),
                Lectura::NoComprobable(Motivo::InstaladorNoRegistrado),
                SI
            ]
        );
        assert_eq!(
            leer(Lectura::NoComprobable(Motivo::VersionAndroid)),
            [Lectura::NoComprobable(Motivo::VersionAndroid); 3]
        );
    }
}
