# S09 · Diseño

**En breve.** Tres piezas en `aplicacion`: un plan que decide y ordena, una caché con llave completa y un ejecutor que avanza app a app. Rust decide; Kotlin lee.

```mermaid
stateDiagram-v2
    accTitle: Estados de una revisión
    accDescr: La revisión rápida da un primer resultado. Después la profunda analiza archivos. Si se cancela o se agota el tiempo queda sin terminar y no reemplaza el último resultado válido.
    [*] --> Rapida
    Rapida --> Profunda: hay apps por analizar
    Rapida --> Completa: ninguna
    Profunda --> Completa: terminó la lista
    Rapida --> SinTerminar: cancelada o sin tiempo
    Profunda --> SinTerminar: cancelada o sin tiempo
    Completa --> [*]
    SinTerminar --> [*]
```

*Qué mirar: solo «Completa» reemplaza el último resultado válido.*

## Tipos

```rust
pub struct ArchivosDeApp { pub version: u64, pub actualizada: Instante, pub archivos: Vec<(String, Option<u64>)> }
pub struct IdentidadApp { pub version: u64, pub actualizada: Instante, pub certificados: BTreeSet<HuellaSha256>, pub archivos: HuellaSha256 }
pub struct Versiones { pub reglas: u64, pub indicadores: u64, pub motor: u32 }
pub enum MotivoProfunda { Hallazgo(Gravedad), SinComprobar(Gravedad), Nueva, Modificada, SinAnalisis }
pub struct PlanProfunda { pub orden: Vec<(Paquete, MotivoProfunda)>, pub guardados: BTreeMap<Paquete, AnalisisGuardado> }
pub struct Revision { pub informe: InformeRevision, pub fin: FinRevision, pub sin_senales: BTreeSet<Paquete>, pub sin_archivo: BTreeSet<Paquete>, /* … */ }

pub fn revisar_senales(..) -> Result<RevisionRapida, ErrorRevision>;   // la rápida
pub fn profundizar(rapida: RevisionRapida, ..) -> Revision;            // la profunda
pub trait AlmacenCache { fn leer(..); fn guardar(..); fn borrar(..); }
pub trait AppsInstaladas { fn app(&self, paquete: &Paquete) -> Self::App; }
pub struct UltimoValido(..);   // registrar, informe, desfase, olvidar
```

La caché guarda rutas y tamaños como una sola huella SHA-256, y vive donde Android no hace copias de seguridad (`noBackupFilesDir`). El resultado válido vive en memoria: guardarlo en el teléfono dejaría escrito qué se encontró. Si Android cierra la app, hay que revisar otra vez.

## Algoritmo

1. `revisar` con las señales de todas las apps: primer resultado.
2. `planificar` cruza ese resultado y la caché, que sabe cuál fue el último análisis terminado de cada app.
3. Las del plan con análisis vigente lo reutilizan. Por cada una de las demás, `analizar_app`, con su límite de tiempo. Se entrega el avance.
4. El perfil y el respaldo se rehacen app por app; el grafo, una vez al final. Las reglas no.
5. Al terminar, se guarda la caché y el resultado pasa a ser el último válido.

## Límites de recursos

| Parámetro | Valor |
| --- | --- |
| Tamaño de la caché | 8 MiB. Propuesta. Ver [rendimiento](../../docs/rendimiento.md). Si no cabe, no se guarda y solo se tarda más |
| Tiempo por app y total | *Por medir* en un teléfono. Los fija quien llama |

`CacheAnalisis.agotadas` recuerda los paquetes que gastaron su tiempo sin terminar. No guarda ningún resultado suyo.

`Completa` significa que se leyeron todas las apps y se intentó con todos los archivos. Los que no se terminaron siguen en `sin_archivo`.

`Versiones.motor` es `AnalizadorApk::version()`. **Hay que subirlo cada vez que los mismos bytes puedan dar otro análisis.** Ninguna prueba lo detecta si se olvida.

## Alternativas descartadas

| Alternativa | Motivo |
| --- | --- |
| Guardar también las señales | Un acceso concedido ayer puede no estar hoy: es justo lo que hay que mirar |
| Guardar el último informe en el teléfono | Quien lo controle sabría qué se encontró |
| Servicio permanente | Gasta batería, muestra una notificación fija y promete lo que no puede cumplir |
| Llevar la identidad de la app en la línea base | Una revisión cancelada la dejaría como ya vista |
| Huella SHA-256 del archivo como identidad | Exige leerlo entero, que es lo que se quiere evitar |
