//! Un teléfono de mentira con las reglas del repositorio.
#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::LazyLock;

use aplicacion::contrato::{escribir_linea_base, leer_linea_base};
use aplicacion::*;
use dominio::*;
use reglas::compilador::{Causa, Fuentes};
use reglas::{Canal, ConjuntoReglas};

pub(crate) const SI: Valor = Lectura::Presente(());
pub(crate) const NO: Valor = Lectura::Ausente;
pub(crate) const DUDA: Motivo = Motivo::RestringidoPorSistema;
pub(crate) const PLAY: &str = "com.android.vending";
pub(crate) const DIA: i64 = 86_400;

pub(crate) fn carpeta() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../reglas")
}

pub(crate) fn archivos() -> Vec<(String, Vec<u8>)> {
    let mut todos = Vec::new();
    for dir in [carpeta(), carpeta().join("cadenas")] {
        for entrada in std::fs::read_dir(dir).unwrap() {
            let ruta = entrada.unwrap().path();
            if ruta.extension().is_some_and(|e| e == "yaml") {
                let nombre = ruta.file_name().unwrap().to_str().unwrap().to_owned();
                todos.push((nombre, std::fs::read(&ruta).unwrap()));
            }
        }
    }
    todos
}

pub(crate) fn compilar(archivos: &[(String, Vec<u8>)]) -> Result<Fuentes, Causa> {
    let todos = archivos.iter().map(|(n, b)| (n.as_str(), b.as_slice()));
    Fuentes::nuevas(1, todos).map_err(|e| e.causa)
}

pub(crate) fn laboratorio() -> ConjuntoReglas {
    // Una sola vez: las pruebas de propiedades lo piden en cada uno de sus miles de casos.
    static REGLAS: LazyLock<ConjuntoReglas> = LazyLock::new(|| {
        let conjunto = compilar(&archivos()).unwrap().para(Canal::Laboratorio);
        conjunto.unwrap()
    });
    REGLAS.clone()
}

/// Compila con un cambio en CAD-01.
pub(crate) fn con_cad_01(cambiar: impl Fn(&str) -> String) -> Causa {
    let mut todos = archivos();
    let cadena = todos.iter_mut().find(|(n, _)| n == "CAD-01.yaml").unwrap();
    let texto = String::from_utf8(cadena.1.clone())
        .unwrap()
        .replace("\r\n", "\n");
    let otro = cambiar(&texto);
    assert_ne!(otro, texto);
    cadena.1 = otro.into_bytes();
    compilar(&todos).err().unwrap()
}

pub(crate) fn paquete(texto: &str) -> Paquete {
    Paquete::nuevo(texto).unwrap()
}

/// Un certificado distinto por app.
pub(crate) fn certificado(de: &str) -> BTreeSet<HuellaSha256> {
    let suma = de
        .bytes()
        .fold(7u8, |a, b| a.wrapping_mul(31).wrapping_add(b));
    BTreeSet::from([HuellaSha256::desde_hex(&format!("{suma:02x}").repeat(32)).unwrap()])
}

pub(crate) fn senal(nombre: &str) -> IdSenal {
    IdSenal::desde_nombre(nombre).unwrap()
}

/// Mediodía de un día de diciembre de 2026, en UTC.
pub(crate) fn mediodia(dia: i64) -> Instante {
    Instante::nuevo(1_796_083_200 + (dia - 1) * DIA + DIA / 2).unwrap()
}

/// App de Google Play, instalada el día 1, con todo leído y con estos accesos.
pub(crate) fn app(nombre: &str, presentes: &[&str]) -> ObservacionApp {
    let mut senales = Senales::default();
    for id in IdSenal::todas().filter(|s| s.ambito() == Ambito::App && !s.es_derivada()) {
        senales.fijar(id, NO);
    }
    let play = Lectura::Presente(paquete(PLAY));
    let mut app = ObservacionApp {
        paquete: paquete(nombre),
        version_codigo: Lectura::Presente(1),
        etiqueta: Lectura::Ausente,
        instalador: play.clone(),
        iniciador: play,
        certificados_anteriores: Lectura::Ausente,
        iniciador_certificados_sha256: Lectura::Presente(certificado(PLAY)),
        certificados_sha256: Lectura::Presente(certificado(nombre)),
        certificados_sha1: Lectura::NoComprobable(Motivo::ErrorLectura),
        senales,
        detalle: DetalleAccesos::default(),
        instalacion: InstalacionApp {
            instalada: Lectura::Presente(mediodia(1)),
            actualizada: Lectura::Presente(mediodia(1)),
            habilitada: Lectura::Presente(true),
        },
        visible: Visible::default(),
    };
    app.senales.fijar(senal("app.iniciador_del_sistema"), SI);
    con(app, presentes)
}

/// Tener un acceso en marcha es también tenerlo concedido y declarado.
pub(crate) fn con(mut app: ObservacionApp, presentes: &[&str]) -> ObservacionApp {
    for nombre in presentes {
        app.senales.fijar(senal(nombre), SI);
        if let Some(base) = nombre.strip_suffix(".activo") {
            app.senales.fijar(senal(&format!("{base}.concedido")), SI);
        }
    }
    app
}

pub(crate) fn duda(mut app: ObservacionApp, nombre: &str) -> ObservacionApp {
    app.senales
        .fijar(senal(nombre), Lectura::NoComprobable(DUDA));
    app
}

pub(crate) fn por(mut app: ObservacionApp, quien: &str) -> ObservacionApp {
    app.instalador = Lectura::Presente(paquete(quien));
    app.iniciador = Lectura::Presente(paquete(quien));
    app.iniciador_certificados_sha256 = Lectura::Presente(certificado(quien));
    app.senales.fijar(senal("app.iniciador_del_sistema"), NO);
    app
}

/// Android no dice quién la instaló.
pub(crate) fn sin_origen(mut app: ObservacionApp, motivo: Motivo) -> ObservacionApp {
    app.instalador = Lectura::Ausente;
    app.iniciador = Lectura::NoComprobable(motivo);
    app.iniciador_certificados_sha256 = Lectura::NoComprobable(motivo);
    app.senales.fijar(
        senal("app.iniciador_del_sistema"),
        Lectura::NoComprobable(motivo),
    );
    app
}

pub(crate) fn instalada(mut app: ObservacionApp, dia: i64) -> ObservacionApp {
    app.instalacion.instalada = Lectura::Presente(mediodia(dia));
    app.instalacion.actualizada = Lectura::Presente(mediodia(dia));
    app
}

pub(crate) fn version(mut app: ObservacionApp, version: u64, dia: i64) -> ObservacionApp {
    app.version_codigo = Lectura::Presente(version);
    app.instalacion.actualizada = Lectura::Presente(mediodia(dia));
    app
}

/// Servicio de accesibilidad en marcha con estas capacidades.
pub(crate) fn servicio(
    mut app: ObservacionApp,
    capacidades: &[CapacidadServicio],
) -> ObservacionApp {
    let configuracion = ConfiguracionServicio {
        capacidades: capacidades.iter().copied().collect(),
        eventos: BTreeSet::from([EventoServicio::Ventana]),
        objetivo: Lectura::Presente(Objetivo::Todas),
        herramienta: NO,
    };
    app.detalle.accesibilidad = Lectura::Presente(DetalleAccesibilidad {
        servicios: vec![ServicioAccesibilidad {
            autorizado: SI,
            manifiesto: Lectura::Presente(configuracion.clone()),
            enlazada: Lectura::Presente(configuracion),
        }],
        omitidos: 0,
    });
    app
}

pub(crate) const TODO_EL_CONTROL: [CapacidadServicio; 2] =
    [CapacidadServicio::LeerVentana, CapacidadServicio::Gestos];
pub(crate) const DE_TROYANO: [&str; 3] = [
    "accesibilidad.activo",
    "superposicion.declarado",
    "sms.concedido",
];

/// TRO-01, instalada por otra app.
pub(crate) fn troyano(nombre: &str, quien: &str) -> ObservacionApp {
    servicio(por(app(nombre, &DE_TROYANO), quien), &TODO_EL_CONTROL)
}

/// Cumple una regla de identidad según su nombre.
pub(crate) struct Indicadores;
impl CatalogoIndicadores for Indicadores {
    fn version(&self) -> u64 {
        1
    }
    fn comparar(&self, app: &ObservacionApp) -> Coincidencias {
        let es = |texto| {
            if app.paquete.texto().starts_with(texto) {
                SI
            } else {
                NO
            }
        };
        Coincidencias {
            espionaje: es("espia."),
            supervision: es("supervision."),
            doble_uso: es("doble."),
            solo_certificado: es("familia."),
            solo_paquete: es("nombre."),
            solo_certificado_doble_uso: NO,
            firma_distinta_no_espia: NO,
            solo_paquete_no_espia: NO,
            tienda_verificada: NO,
            apariencia: Apariencia::SIN_LISTA,
        }
    }
    fn es_certificado_publico(&self, _: &HuellaSha256) -> bool {
        false
    }
}

pub(crate) struct Telefono {
    pub(crate) reglas: ConjuntoReglas,
    pub(crate) base: Option<Vec<u8>>,
}

impl AlmacenLineaBase for Telefono {
    fn leer(&self) -> Result<EstadoLineaBase, ErrorAlmacen> {
        Ok(self.base.as_ref().map_or(EstadoLineaBase::NoCreada, |b| {
            EstadoLineaBase::Disponible(leer_linea_base(b).unwrap())
        }))
    }
    fn guardar(&mut self, b: &LineaBase) -> Result<(), ErrorAlmacen> {
        self.base = Some(escribir_linea_base(b).unwrap());
        Ok(())
    }
    fn borrar(&mut self) -> Result<(), ErrorAlmacen> {
        self.base = None;
        Ok(())
    }
}

impl Telefono {
    pub(crate) fn nuevo() -> Self {
        Self {
            reglas: laboratorio(),
            base: None,
        }
    }

    pub(crate) fn intentar(
        &mut self,
        hoy: &str,
        ahora: Option<Instante>,
        apps: Vec<ObservacionApp>,
    ) -> Result<InformeRevision, ErrorRevision> {
        let reglas = self.reglas.clone();
        revisar(
            &reglas,
            &Indicadores,
            self,
            &motor::GRAFO,
            solicitud(hoy, ahora, apps),
        )
    }

    pub(crate) fn en(
        &mut self,
        hoy: &str,
        ahora: Option<Instante>,
        apps: Vec<ObservacionApp>,
    ) -> InformeRevision {
        self.intentar(hoy, ahora, apps).unwrap()
    }

    pub(crate) fn dia(&mut self, dia: i64, apps: Vec<ObservacionApp>) -> InformeRevision {
        self.en(&format!("2026-12-{dia:02}"), Some(mediodia(dia)), apps)
    }
}

pub(crate) fn solicitud(
    hoy: &str,
    ahora: Option<Instante>,
    apps: Vec<ObservacionApp>,
) -> SolicitudRevision {
    SolicitudRevision {
        inventario: Some(apps.iter().map(|a| a.paquete.clone()).collect()),
        apps,
        dispositivo: None,
        hoy: Fecha::desde_texto(hoy).unwrap(),
        instante: ahora,
        analisis: BTreeMap::new(),
        paquete: None,
    }
}

pub(crate) fn una_vez(apps: Vec<ObservacionApp>) -> InformeRevision {
    Telefono::nuevo().dia(20, apps)
}

pub(crate) fn historias(informe: &InformeRevision) -> &Historias {
    informe.correlacion.historias.as_ref().unwrap()
}

/// `CAD-0N paquete` de cada cadena, por grupos.
pub(crate) fn cadenas(informe: &InformeRevision) -> Vec<Vec<String>> {
    let grupos = historias(informe).grupos.iter();
    grupos
        .map(|g| {
            let todas = g.cadenas.iter();
            todas
                .map(|c| format!("{} {}", c.id, c.paquete.texto()))
                .collect()
        })
        .collect()
}

pub(crate) fn cadena<'a>(informe: &'a InformeRevision, id: &str) -> Option<&'a CadenaReconocida> {
    let grupos = historias(informe).grupos.iter();
    grupos.flat_map(|g| &g.cadenas).find(|c| c.id.texto() == id)
}

pub(crate) fn etapa<'a>(informe: &'a InformeRevision, id: &str, etapa: Etapa) -> &'a EstadoEtapa {
    &cadena(informe, id).unwrap().etapas[&etapa]
}

pub(crate) fn reglas_de(informe: &InformeRevision, nombre: &str) -> Vec<String> {
    let app = informe.apps.iter().find(|a| a.paquete.texto() == nombre);
    let hallazgos = &app.unwrap().resultado.hallazgos;
    hallazgos.iter().map(|h| h.regla.id.to_string()).collect()
}

/// El informe sin lo que añaden las cadenas.
pub(crate) fn sin_historias(informe: &InformeRevision) -> InformeRevision {
    let mut otro = informe.clone();
    otro.correlacion.historias = None;
    otro
}

pub(crate) fn acc_03(nombre: &str, quien: &str) -> ObservacionApp {
    let accesos = ["accesibilidad.activo", "administrador.activo"];
    servicio(por(app(nombre, &accesos), quien), &TODO_EL_CONTROL)
}
