# S01 · Diseño

**En breve.** Kotlin entrega rutas e identidad; Rust abre los archivos y los lee por partes con lectores propios de ZIP, manifiesto y DEX. Cada lector anota lo raro y sigue. Los límites son parámetros. *Implementado en `analisis-apk`, sin enlazar con la app.*

## Dónde vive

Un crate nuevo, `analisis-apk`, que depende de `dominio` y `aplicacion`. Es el único que lee formatos hostiles, así que conviene poder probarlo, limitarlo y desactivarlo por separado. El encargo solo prevé tres crates nuevos: este cuarto es una [decisión aprobada](../../docs/decisiones/0013-lector-de-apk-propio.md).

## Tipos

```rust
// dominio
pub struct AnalisisApk {
    pub cobertura: Cobertura,                    // motivos y piezas con algo sin leer
    pub anomalias: BTreeSet<Anomalia>,
    pub particularidades: BTreeSet<Particularidad>,   // comentario final y bloque de firma desconocido
    pub incrustados: BTreeSet<Incrustado>,
    pub vistas: BTreeMap<Referencia, Aparicion>,
    pub opaco: BTreeSet<CausaOpaca>,             // solo afecta a las referencias
    pub diferencias: BTreeSet<DiferenciaManifiesto>,
    pub datos_cifrados: bool,
}
pub enum Aparicion { Metodo, Texto, NoVista, AnalisisParcial, CodigoOpaco }   // sin «ausente»
pub enum Pieza { Base, Division(u16) }       // número según el contenido del índice: ni el orden ni el nombre influyen

// aplicacion
pub trait FuenteApk {                        // la implementa `analisis-apk` sobre `std::fs::File`
    fn tamano(&self) -> Result<u64, ErrorLectura>;
    fn leer(&self, desde: u64, destino: &mut [u8]) -> Result<usize, ErrorLectura>;
}
pub trait AnalizadorApk {
    fn analizar(&self, solicitud: &SolicitudAnalisis<'_>, limites: &LimitesAnalisis, control: &dyn Control)
        -> Result<AnalisisApk, ErrorAnalisis>;
}
pub trait Control { fn continuar(&self) -> Continuar; }   // sigue, cancelado o sin tiempo
```

`Control` lo aporta quien llama: el núcleo sigue sin consultar el reloj. `AnalisisApk::referencia` es la única forma de preguntar por una referencia: así nadie puede leer un hueco como un «no».

Las divisiones se ordenan por el SHA-256 de su índice, sin leerlas enteras. Solo si dos comparten índice se calcula el del archivo completo. Si hay más de `piezas`, se lee solo el base, porque elegir cuáles dependería de su orden.

## Algoritmo

```mermaid
flowchart TB
    accTitle: Análisis de una app
    accDescr: Se toma la identidad, se lee cada pieza y se compara la identidad al final. Si cambió se repite una vez.
    A["Tomar identidad"] --> B["Leer directorio central"]
    B --> C["Comparar con cabeceras locales"]
    C --> D["Leer manifiesto"]
    D --> E["Leer cada DEX"]
    E --> F["Buscar contenido incrustado"]
    F --> G{"¿Misma identidad?"}
    G -->|"Sí"| H["Resultado"]
    G -->|"No, primera vez"| A
    G -->|"No, segunda vez"| I["No comprobable"]
```

*Qué mirar: la identidad se comprueba al final, y solo hay un reintento.*

1. **Identidad.** Kotlin entrega versión, `lastUpdateTime`, rutas y tamaños. Los repite al terminar, con una lectura nueva de `PackageManager`.
2. **ZIP.** Se busca el final del directorio central en los últimos 64 KiB más 22 bytes, el máximo que permite el formato. Se recorre el directorio y se compara cada entrada con su cabecera local. ZIP64 no se admite: si es el base, el análisis no empieza; si es una división, queda `ilegible`.
3. **Orden.** Manifiesto, DEX y después el resto, de menor a mayor: si se acaba el tiempo, ya está leído lo más útil.
4. **Descompresión.** Por bloques, contando bytes reales. Nunca se reserva memoria según el tamaño declarado.
5. **Manifiesto.** Solo la tabla de textos y los elementos `manifest`, `uses-permission*`, `service`, `receiver` y `activity`. Cada atributo se identifica por su recurso, no por su nombre, porque el nombre se puede vaciar.
6. **DEX.** Cabecera y tablas `string_ids`, `type_ids` y `method_ids`. No se lee el código. En DEX 041 se recorre cada archivo lógico.
7. **Incrustados.** Se miran los primeros bytes de cada entrada ya descomprimida: `PK\x03\x04`, `dex\n` y `\x7fELF`. El SHA-256 se calcula al vuelo. El índice de un APK está al final, así que saber si es un APK y su paquete exige tenerlo entero: solo se hace si cabe en `max_incrustado`. Si no cabe, se anota como «ZIP incrustado» y el resultado es parcial.

**Desde la entrega 3**, para [S09](../S09-revision-inteligente/diseno.md): `AnalizadorApk::version` cambia cuando los mismos bytes puedan dar otro resultado, y `analizar_app` recibe la instalación esperada. Si la app ya es otra, no la abre.

## Bytes explicados

Lista cerrada: entradas con su cabecera local y su descriptor de datos, directorio central, registro final, bloque de firma y relleno de ceros. También cuentan como relleno las cabeceras locales sin nombre ni contenido y con el extra a cero, que es como rellena los huecos [`zipflinger`](https://android.googlesource.com/platform/tools/base/+/refs/heads/mirror-goog-studio-main/zipflinger/src/com/android/zipflinger/LocalFileHeader.java), de Android. Comprobado con los APK de laboratorio, compilados y firmados: ninguna anomalía falsa. *Falta medirlo con apps de tienda.*

Un comentario final no vacío y un identificador desconocido dentro del bloque de firma se anotan aparte, con fuerza `contexto`: algunos canales de distribución guardan ahí sus datos, y también cabría código escondido.

## Referencias vigiladas

Lista cerrada en `dominio::Referencia`. Cada una apunta a la capacidad de [S02](../S02-perfil-de-capacidades/spec.md) que apoya, para no contar dos veces lo mismo.

| Referencia | Qué se busca | Apoya |
| --- | --- | --- |
| `carga_dinamica` | `DexClassLoader`, `InMemoryDexClassLoader`, `DelegateLastClassLoader`, `BaseDexClassLoader`, `PathClassLoader`, `DexFile`, `AppComponentFactory.instantiateClassLoader` | Ninguna: raíz `contenido_oculto` |
| `reflexion` | `Method.invoke`, `Class.forName` | Ninguna: solo marca el código como opaco |
| `captura_de_pantalla` | `MediaProjection`, `AccessibilityService.takeScreenshot` | Leer pantalla |
| `gestos` | `AccessibilityService.dispatchGesture`, `performGlobalAction` | Tocar por la persona |
| `sms` | `SmsManager`, `Telephony.Sms` y `Telephony.Sms.Intents` | Interceptar códigos |
| `instalacion` | `PackageInstaller.Session`, `createSession`, `openSession` | Instalar apps |
| `ocultar_icono` | `PackageManager.setComponentEnabledSetting` | Ocultarse |

Una llamada hecha desde el servicio de la propia app figura con el nombre de su clase, no con el de Android. Por eso `takeScreenshot`, `dispatchGesture`, `performGlobalAction` e `instantiateClassLoader` se reconocen por su nombre y su forma, si el código conoce la clase de Android.

`PathClassLoader` y la reflexión aparecen en muchas bibliotecas corrientes. Es probable que casi toda app quede con código opaco: es lo honesto, y la medición dirá si alguna referencia sobra.

## Límites de recursos

| Parámetro | Qué limita | Valor |
| --- | --- | --- |
| `piezas` | Archivos de la app | *Por medir* |
| `entradas` | Archivos internos por pieza | Como mucho 65 534: más exige ZIP64 |
| `bloque` | Bytes por lectura | 64 KiB en laboratorio |
| `descomprimido`, `por_entrada` | Bytes que salen de verdad, en toda la app y por archivo | *Por medir* |
| `en_memoria` | Un índice, un manifiesto, un DEX o un APK incrustado | *Por medir* |
| `filas_dex` | Suma de las tablas de un archivo DEX. Impide que muchas cabeceras 041 repitan la misma tabla | *Por medir* |
| `incrustados` | Archivos escondidos que se anotan | *Por medir* |
| `entropia_desde`, `entropia_minima` | Tamaño y umbral para «parece cifrado» | *Por medir* |
| El tiempo | Lo pone quien llama con `Control` | — |

No hay valores por defecto en publicación hasta medirlos. `LimitesAnalisis` se construye siempre de forma explícita.

## Errores

`ErrorAnalisis` solo existe para lo que impide empezar: `SinAcceso` y `NoEsZip`. Los dos, y el cambio durante la lectura, se convierten en `no_comprobable`. Todo lo demás es una `Anomalia` o un `MotivoParcial`.

## Alternativas descartadas

| Alternativa | Motivo |
| --- | --- |
| `zip` 9.10.1 | Corrige u oculta las inconsistencias que aquí son la evidencia. 53 paquetes con sus funciones por defecto y más de cien líneas con `unsafe` |
| `apk-info` 1.1.1 | Cubre ZIP y manifiesto con licencia Apache-2.0, pero trae 49 paquetes. Sirve para contrastar resultados en laboratorio |
| `getPackageArchiveInfo` de Android | Devuelve lo que Android entiende, no lo que el archivo esconde. No lee DEX |
| Leer en Kotlin | Pondría formatos hostiles fuera del fuzzing y de `forbid(unsafe_code)` |
| Desensamblar los métodos | Coste alto y no prueba el uso. Se reconsidera si las tablas no distinguen bien |
