//! Lo que se encontró dentro del archivo de una app. Son hechos del archivo, nunca una conclusión sobre la app.

use std::collections::{BTreeMap, BTreeSet};

use crate::catalogo::enumeracion;
use crate::{Fuerza, HuellaSha256, Lectura, Motivo, Paquete};

enumeracion! {
    /// El archivo está construido de una forma que ninguna herramienta corriente produce.
    Anomalia {
        EntradaDuplicada => "entrada_duplicada", "Dos archivos internos tienen el mismo nombre";
        CabecerasDistintas => "cabeceras_distintas", "El índice y el contenido no describen lo mismo";
        MetodoDesconocido => "metodo_desconocido", "Declara una compresión que Android no usa";
        CifradoFalso => "cifrado_falso", "Se declara cifrado";
        TamanoFalso => "tamano_falso", "Un archivo interno no mide lo que declara";
        EntradasSolapadas => "entradas_solapadas", "Dos archivos internos ocupan el mismo sitio";
        ManifiestoMalformado => "manifiesto_malformado", "El manifiesto tiene partes imposibles";
        BytesSinDueno => "bytes_sin_dueno", "Hay datos que no pertenecen a ningún archivo interno";
        DexMalformado => "dex_malformado", "El código tiene tablas imposibles";
    }
}

enumeracion! {
    /// Lugares del archivo que algunas herramientas legítimas usan y donde también cabría algo escondido.
    Particularidad {
        ComentarioFinal => "comentario_final", "El archivo termina con un comentario";
        BloqueDeFirmaDesconocido => "bloque_de_firma_desconocido", "Lleva datos desconocidos junto a la firma";
    }
}

enumeracion! {
    /// Funciones de Android que se buscan en el código. La lista es cerrada.
    Referencia {
        CargaDinamica => "carga_dinamica", "El código puede cargar más código después de instalarse";
        Reflexion => "reflexion", "El código puede llamar a funciones por su nombre, sin que se vea a cuáles";
        CapturaDePantalla => "captura_de_pantalla", "El código puede capturar la pantalla";
        Gestos => "gestos", "El código puede hacer gestos por la persona";
        Sms => "sms", "El código puede usar los SMS";
        Instalacion => "instalacion", "El código puede instalar apps";
        OcultarIcono => "ocultar_icono", "El código puede ocultar partes de la app, como su icono";
    }
}

enumeracion! {
    /// Por qué el código visible no es todo el código.
    CausaOpaca {
        CargaDinamica => "carga_dinamica", "Puede cargar más código";
        Reflexion => "reflexion", "Puede llamar a funciones por su nombre";
        DexIncrustado => "dex_incrustado", "Trae código guardado en otro sitio";
        CodigoNativo => "codigo_nativo", "Trae código nativo, que no se analiza";
    }
}

enumeracion! {
    /// Por qué faltó algo por leer.
    MotivoParcial {
        Tiempo => "tiempo", "Se acabó el tiempo";
        Cancelado => "cancelado", "Se canceló la revisión";
        Memoria => "memoria", "Un archivo interno no cabe en la memoria permitida";
        Entradas => "entradas", "Tiene demasiados archivos internos";
        Descomprimido => "descomprimido", "Ocupa demasiado al descomprimirlo";
        Piezas => "piezas", "Está dividida en demasiados archivos";
        Tablas => "tablas", "El código tiene tablas demasiado grandes";
        Ilegible => "ilegible", "Una parte no se pudo leer";
    }
}

enumeracion! {
    /// En qué difiere el manifiesto del archivo de lo que informa Android.
    DiferenciaManifiesto {
        Paquete => "paquete", "El nombre de la app no coincide";
        Version => "version", "La versión no coincide";
        Permisos => "permisos", "Los permisos no coinciden";
        Componentes => "componentes", "Los servicios sensibles no coinciden";
    }
}

impl DiferenciaManifiesto {
    /// Android añade permisos implícitos y descarta otros según la versión: esas diferencias solo son contexto.
    pub const fn fuerza(self) -> Fuerza {
        match self {
            Self::Paquete | Self::Version => Fuerza::Apoyo,
            Self::Permisos | Self::Componentes => Fuerza::Contexto,
        }
    }
}

/// Archivo de la app. Las divisiones se numeran por su contenido: ni el orden ni el nombre influyen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Pieza {
    /// El APK base.
    Base,
    /// Una división.
    Division(u16),
}

/// Resultado de buscar una referencia. No existe «ausente»: que no se vea no demuestra que no esté.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Aparicion {
    /// Figura en la tabla de métodos.
    Metodo,
    /// El nombre figura como texto, sin que se vea ninguna llamada.
    Texto,
    /// Se leyó todo el código visible y no figura.
    NoVista,
    /// No se leyó todo el archivo.
    AnalisisParcial,
    /// Parte del código no se ve.
    CodigoOpaco,
}

impl Aparicion {
    /// Figura en el código, sea como sea.
    pub const fn vista(self) -> bool {
        matches!(self, Self::Metodo | Self::Texto)
    }

    /// Nombre estable del contrato.
    pub const fn nombre(self) -> &'static str {
        match self {
            Self::Metodo => "metodo",
            Self::Texto => "texto",
            Self::NoVista => "no_vista",
            Self::AnalisisParcial => "analisis_parcial",
            Self::CodigoOpaco => "codigo_opaco",
        }
    }
}

/// Qué es un archivo escondido dentro de otro.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum TipoIncrustado {
    /// Otra app. Sin paquete si no se pudo leer.
    Apk(Option<Paquete>),
    /// Código de Android, suelto o dentro de un ZIP.
    Dex,
    /// Código nativo fuera de `lib/`.
    Elf,
    /// Un ZIP que no cupo en memoria: puede ser una app.
    ZipSinAbrir,
}

impl TipoIncrustado {
    /// Nombre estable del contrato.
    pub const fn nombre(&self) -> &'static str {
        match self {
            Self::Apk(_) => "apk",
            Self::Dex => "dex",
            Self::Elf => "elf",
            Self::ZipSinAbrir => "zip_sin_abrir",
        }
    }
}

/// Archivo incrustado. La ruta la elige la app: es texto hostil y recortado.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Incrustado {
    /// Dónde está.
    pub pieza: Pieza,
    /// Nombre dentro del archivo.
    pub ruta: String,
    /// Qué es.
    pub tipo: TipoIncrustado,
    /// Bytes, ya descomprimido.
    pub tamano: u64,
    /// Huella del contenido.
    pub sha256: HuellaSha256,
}

/// Qué parte se leyó.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Cobertura {
    /// Por qué faltó algo. Vacío si se leyó todo.
    pub motivos: BTreeSet<MotivoParcial>,
    /// Piezas con algo sin leer.
    pub piezas: BTreeSet<Pieza>,
}

impl Cobertura {
    /// Se leyó todo.
    pub fn completa(&self) -> bool {
        self.motivos.is_empty()
    }
}

/// Resultado del análisis de una app.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AnalisisApk {
    /// Qué se leyó.
    pub cobertura: Cobertura,
    /// Rarezas de construcción.
    pub anomalias: BTreeSet<Anomalia>,
    /// Lugares donde cabría algo más.
    pub particularidades: BTreeSet<Particularidad>,
    /// Archivos escondidos, en orden estable.
    pub incrustados: BTreeSet<Incrustado>,
    /// Lo visto en el código. Se consulta con [`Self::referencia`].
    pub vistas: BTreeMap<Referencia, Aparicion>,
    /// Por qué el código visible no es todo.
    pub opaco: BTreeSet<CausaOpaca>,
    /// Diferencias con lo que informa Android.
    pub diferencias: BTreeSet<DiferenciaManifiesto>,
    /// Hay archivos internos que parecen cifrados.
    pub datos_cifrados: bool,
}

impl AnalisisApk {
    /// Estado de una referencia. Lo que no se vio solo vale «no vista» si se leyó todo y nada oculta código.
    pub fn referencia(&self, referencia: Referencia) -> Aparicion {
        match self.vistas.get(&referencia) {
            Some(&aparicion) => aparicion,
            None if !self.cobertura.completa() => Aparicion::AnalisisParcial,
            None if !self.opaco.is_empty() => Aparicion::CodigoOpaco,
            None => Aparicion::NoVista,
        }
    }

    /// Lo encontrado que también deja un protector comercial. Cuenta una sola vez por app y nunca basta.
    pub fn contenido_oculto(&self) -> Option<Fuerza> {
        let apoyo = !self.anomalias.is_empty()
            || !self.incrustados.is_empty()
            || self.referencia(Referencia::CargaDinamica) == Aparicion::Metodo
            || self.diferencias.iter().any(|d| d.fuerza() == Fuerza::Apoyo);
        let contexto = self.datos_cifrados
            || !self.particularidades.is_empty()
            || self.opaco.contains(&CausaOpaca::Reflexion)
            || self.referencia(Referencia::CargaDinamica) == Aparicion::Texto;
        match (apoyo, contexto) {
            (true, _) => Some(Fuerza::Apoyo),
            (false, true) => Some(Fuerza::Contexto),
            (false, false) => None,
        }
    }

    /// Qué se revisó y qué no, en español. Nunca dice que la app sea buena.
    pub fn resumen(&self) -> Vec<String> {
        let mut lineas = vec![
            "Se revisó la construcción del archivo, su manifiesto, los nombres que usa su código y los archivos que lleva dentro.".to_owned(),
            "No se revisó qué hace el código al ejecutarse ni lo que descargue después.".to_owned(),
        ];
        if !self.cobertura.completa() {
            let motivos: Vec<_> = self
                .cobertura
                .motivos
                .iter()
                .map(|m| m.descripcion())
                .collect();
            lineas.push(format!("Revisión incompleta: {}.", motivos.join("; ")));
        }
        if !self.opaco.is_empty() {
            let causas: Vec<_> = self.opaco.iter().map(|c| c.descripcion()).collect();
            lineas.push(format!("Parte del código no se ve: {}.", causas.join("; ")));
        }
        lineas
    }
}

/// Lo que se sabe del archivo de una app, o por qué no se sabe.
pub type LecturaAnalisis = Lectura<AnalisisApk>;

/// Lo que informa Android de la app, para compararlo con el manifiesto del archivo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InformadoPorAndroid {
    /// Paquete.
    pub paquete: Paquete,
    /// `longVersionCode`.
    pub version: Lectura<u64>,
    /// Permisos pedidos.
    pub permisos: Lectura<BTreeSet<String>>,
    /// Clase y permiso de los componentes protegidos por un `BIND_*` vigilado.
    pub componentes: Lectura<BTreeSet<(String, String)>>,
}

impl InformadoPorAndroid {
    /// Solo el paquete: lo demás no se pudo leer.
    pub const fn solo_paquete(paquete: Paquete) -> Self {
        const DUDA: Motivo = Motivo::NoInformada;
        Self {
            paquete,
            version: Lectura::NoComprobable(DUDA),
            permisos: Lectura::NoComprobable(DUDA),
            componentes: Lectura::NoComprobable(DUDA),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s01_r10_muchas_anomalias_cuentan_una() {
        let analisis = AnalisisApk {
            anomalias: Anomalia::TODOS.iter().copied().collect(),
            ..AnalisisApk::default()
        };
        assert_eq!(analisis.contenido_oculto(), Some(Fuerza::Apoyo));
    }

    #[test]
    fn s01_r12_permiso_implicito_es_contexto() {
        let con = |d| AnalisisApk {
            diferencias: BTreeSet::from([d]),
            ..AnalisisApk::default()
        };
        for (d, fuerza, raiz) in [
            (
                DiferenciaManifiesto::Paquete,
                Fuerza::Apoyo,
                Some(Fuerza::Apoyo),
            ),
            (
                DiferenciaManifiesto::Version,
                Fuerza::Apoyo,
                Some(Fuerza::Apoyo),
            ),
            (DiferenciaManifiesto::Permisos, Fuerza::Contexto, None),
            (DiferenciaManifiesto::Componentes, Fuerza::Contexto, None),
        ] {
            assert_eq!(d.fuerza(), fuerza);
            assert_eq!(con(d).contenido_oculto(), raiz);
        }
    }

    #[test]
    fn s01_r19_textos_no_afirman_uso() {
        for r in Referencia::TODOS {
            assert!(r.descripcion().starts_with("El código puede "), "{r:?}");
        }
    }

    #[test]
    fn s01_r24_no_dice_limpia() {
        let texto = AnalisisApk::default().resumen().join(" ").to_lowercase();
        assert!(texto.contains("se revisó") && texto.contains("no se revisó"));
        for mala in ["limpi", "segur", "sin hallazgos"] {
            assert!(!texto.contains(mala), "{mala}");
        }
    }
}
