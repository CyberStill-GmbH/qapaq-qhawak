# ADR 0007 · Endurecimiento del motor nativo

**Estado** Reemplazado en parte. `panic = "unwind"` sigue; la frontera JNI y el catálogo con fuentes de esa rama no están en `nucleo/`.

**Fuente** Rama `dotcita/qhawak-backend-ci`, commit `be2b984848349b311d76c3e6b21b1d44efad71aa` (introducido en `fefd6b8a33b0e75ef18774cba38b552d9a3edd99`). El contenido siguiente se conserva; solo cambia el estado.

## Contexto

El motor Rust es pequeño, pero se ejecuta dentro del proceso de la aplicación. Tres riesgos quedaban abiertos en la versión inicial.

**Un pánico cierra la app.** La función JNI no contenía los pánicos. Desde Rust 1.81, un pánico que sale de una función con ABI sin propagación, como `extern "C"`, aborta el proceso. [Rust 1.81](https://blog.rust-lang.org/2024/09/05/Rust-1.81.0/) `extern "system"` tampoco admite propagación, de modo que deducimos el mismo efecto. Un aborto cierra la aplicación sin informe. El [ADR 0001](0001-inspeccion-local.md) pide lo contrario: una lectura fallida se muestra como incertidumbre.

**El catálogo carece de fuentes.** Los identificadores estaban en un `match` escrito a mano. La guía de contribución pedía documentar la fuente de cada paquete, pero el código no la guardaba. Las pruebas repetían la lista en otro sitio. Una entrada podía cambiar en un lado y no en el otro.

**El entorno de compilación no estaba fijado.** La versión de Rust dependía del equipo. Los lints se pasaban solo por línea de órdenes. El perfil de publicación usaba los valores por defecto.

## Decisión

### Contención de pánicos en la frontera JNI

Toda entrada JNI pasa por `proteger` en [lib.rs](../../native/src/lib.rs). La función ejecuta la operación dentro de `std::panic::catch_unwind` y devuelve `Result<T, Fallo<E>>`:

| Resultado | Qué significa | Respuesta a Kotlin |
| --- | --- | --- |
| `Ok(marcas)` | Lote leído y clasificado | `byte[]` con una marca por identificador |
| `Fallo::Error(e)` | Error de la máquina virtual, por ejemplo al copiar el `byte[]` | `null` e `IllegalStateException` «Error al leer el lote» |
| `Fallo::Panico` | Pánico dentro del clasificador | `null` e `IllegalStateException` «El clasificador nativo se detuvo de forma inesperada» |

Si la JVM ya tiene una excepción pendiente, no se lanza otra. La pendiente describe la causa original.

La carga del pánico se suelta dentro de otro `catch_unwind`. Su `Drop` podría entrar también en pánico. uniffi-rs sigue el mismo criterio. [rustcalls.rs](https://github.com/mozilla/uniffi-rs/blob/main/uniffi_core/src/ffi/rustcalls.rs)

En Kotlin, `Motor.clasificar` recibe la excepción y el inspector la captura como `RuntimeException`. Las comprobaciones que dependen del catálogo quedan «Sin verificar». El resto de la revisión continúa. [Inspector.kt](../../app/src/main/java/pe/qapaq/qhawak/Inspector.kt)

`catch_unwind` solo funciona con `panic = "unwind"`. El perfil de publicación lo declara de forma explícita con un comentario que remite a este ADR. Cambiarlo a `"abort"` desactiva la contención sin error de compilación.

### Catálogo declarado una sola vez

El catálogo vive en [catalogo.rs](../../native/src/catalogo.rs). Cada entrada se escribe una vez en la macro `catalogo!`:

```rust
b"com.sand.airdroid" => CONTROL_REMOTO, "AirDroid",
    "https://play.google.com/store/apps/details?id=com.sand.airdroid";
```

La macro genera tres elementos:

- `CATALOGO`, una tabla de `Entrada` con paquete, marca, producto y fuente pública.
- `marca`, un `match` sobre literales de bytes. Es la ruta que usa `clasificar`.
- `buscar`, que devuelve la entrada completa. Lo usan las pruebas.

La tabla y el `match` salen de la misma lista. No pueden divergir. Las pruebas comprueban el orden, la unicidad, la gramática de cada identificador, la marca, la fuente y que `buscar` y `marca` coinciden con la tabla.

El formato toma la práctica de [stalkerware-indicators](https://github.com/AssoEchap/stalkerware-indicators): cada indicador lleva el producto al que pertenece y una fuente. Esta decisión no incorpora esos datos al catálogo curado. [ADR 0008](0008-nuevas-comprobaciones.md#alternativas-consideradas)

### Criterio de inclusión de paquetes

Se incluyen identificadores que permiten controlar o asistir **este** teléfono. Son la parte que la persona tendría instalada si alguien accede a su equipo. Se excluyen los visores que controlan otros equipos: Chrome Remote Desktop, RealVNC Viewer, ISL Light y la app de técnico de Zoho Assist. Mobizen también queda fuera, porque hoy es un grabador de pantalla.

Con este criterio se añadieron cinco paquetes: `com.anydesk.adcontrol.ad1`, `com.logmein.rescuemobile`, `com.splashtop.sos`, `com.splashtop.streamer.addon.knox` y `com.zoho.assist.agent`. La lista completa, con producto y fuente, está en la [guía del motor](../motor.md#catálogo).

Las fuentes de Google Play se comprobaron el 2026-12-18 y respondieron con HTTP 200. RustDesk (`com.carriez.flutter_hbb`) ya no está en Google Play. Su fuente es el `applicationId` del `build.gradle` del repositorio oficial. También figura en [F-Droid](https://f-droid.org/en/packages/com.carriez.flutter_hbb/).

`com.teamviewer.teamviewer.market.mobile` es la app de TeamViewer que controla otros equipos. No cumple el criterio, pero está en el catálogo desde la versión inicial. Queda pendiente de revisión. Retirarla cambia lo que ve una persona que ya la tiene instalada.

### Edición 2024 y exportación del símbolo

El crate usa la edición 2024 y declara `rust-version = "1.85"`, la primera versión que la admite. En esta edición, `#[no_mangle]` se escribe `#[unsafe(no_mangle)]`. El atributo es inseguro porque un símbolo exportado puede chocar con otro del mismo nombre. La función JNI es el único punto que lo usa y lleva `#[allow(unsafe_code)]` local.

### Lints del crate

Los lints se declaran en la sección `[lints]` de [Cargo.toml](../../native/Cargo.toml). Así se aplican igual en el IDE, en Gradle y en el flujo de integración.

| Lint | Nivel | Motivo |
| --- | --- | --- |
| `unsafe_code` | deny | Todo código inseguro requiere una excepción local y visible. |
| `missing_docs` | warn | La interfaz pública documenta su contrato. |
| `unreachable_pub` | warn | Lo público debe ser alcanzable desde fuera del crate. |
| `clippy::undocumented_unsafe_blocks` | deny | Un bloque `unsafe` explica su invariante. |
| `clippy::dbg_macro` | deny | Sin trazas de depuración olvidadas. |
| `clippy::print_stdout` | warn | La biblioteca no escribe en la salida estándar. El benchmark lo permite de forma explícita. |
| `clippy::unwrap_used` | warn | Un `unwrap` es un pánico posible en la ruta de producción. |

El flujo ejecuta `clippy -D warnings`, de modo que los avisos también bloquean.

### Cadena de herramientas fija

[rust-toolchain.toml](../../rust-toolchain.toml) fija el canal `1.100.1`, los componentes `rustfmt` y `clippy` y los cuatro destinos Android. rustup lo lee al ejecutar Cargo dentro del repositorio. [Overrides de rustup](https://rust-lang.github.io/rustup/overrides.html) Android Studio, Gradle y el flujo de integración usan el mismo compilador. Un cambio de versión es un cambio revisable en Git.

### Perfil de publicación

| Opción | Valor | Motivo |
| --- | --- | --- |
| `opt-level` | 3 | Optimización completa. |
| `lto` | `"fat"` | Optimización entre crates. Reduce la biblioteca y permite optimizar el `match` junto a la llamada. |
| `codegen-units` | 1 | Una unidad de generación. Más lento de compilar, mejor código. |
| `panic` | `"unwind"` | Obligatorio para la contención de pánicos. |
| `debug` | false | Sin símbolos de depuración en la APK. |

Cargo ignora `panic` del perfil al compilar pruebas. [Perfiles de Cargo](https://doc.rust-lang.org/cargo/reference/profiles.html) Por eso la prueba `un_panico_se_contiene_y_un_error_se_conserva` verifica `proteger`, pero no el perfil. El comentario en `Cargo.toml` protege el valor.

### Pruebas de propiedades sin dependencias

Dos pruebas generan miles de casos con un generador congruencial lineal de semilla fija:

- `propiedad_solo_coincide_un_identificador_identico` crea 20 000 variantes cercanas a entradas reales: un byte cambiado, un recorte, una extensión o un cambio de mayúsculas. Solo un identificador idéntico a una entrada puede coincidir.
- `propiedad_el_lote_equivale_a_clasificar_cada_elemento` crea 2000 lotes de 1 a 40 elementos. La respuesta del lote es igual a clasificar cada elemento por separado.

La semilla es fija. Un fallo se reproduce en cualquier equipo sin guardar el caso.

## Alternativas consideradas

**Sin contención, confiando en que el clasificador no entra en pánico.** El código actual no tiene rutas de pánico conocidas. Pero un cambio futuro, una reserva de memoria fallida o un error de `jni` podrían añadir una. El coste de `catch_unwind` es pequeño frente a una llamada por revisión.

**`panic = "abort"` en publicación.** Reduce algo el tamaño. Convierte cualquier pánico en un cierre de la app. Descartado por el mismo motivo.

**Migrar a jni 0.22.5.** Esa versión añade `EnvUnowned::with_env`, el tipo `Outcome` con una variante `Panic` y políticas como `ThrowRuntimeExAndDefault`. Resolvería la contención dentro de la biblioteca. La 0.22.0 fue retirada y la vigente es la 0.22.5. [CHANGELOG de jni](https://raw.githubusercontent.com/jni-rs/jni-rs/v0.22.5/CHANGELOG.md) El cambio de API es amplio para una sola función. Seguimos en `=0.21.1`, que no documenta manejo de pánicos, con `catch_unwind` propio. La migración queda como opción futura.

**UniFFI o ffi-support.** UniFFI genera los enlaces y contiene los pánicos. ffi-support está archivado y remite a UniFFI. [ffi-support](https://github.com/mozilla/ffi-support) Para una función con un `byte[]` de entrada y otro de salida, un generador de enlaces añade más código del que sustituye. Tomamos su patrón, no la dependencia.

**Búsqueda por bisección sobre la tabla ordenada.** Mantiene una sola fuente de datos sin macro. Medido más lento que el `match`. Ver las cifras abajo.

**Filtro previo por longitud.** Descarta la mayoría de paquetes ajenos antes de comparar bytes. Mejora la bisección, pero sigue por detrás del `match` generado.

**`phf` o `HashMap`.** `phf` añade una dependencia y un paso de generación para quince entradas. `HashMap` calcula un hash de cada identificador, más caro que el árbol de decisión del `match` para este tamaño. Descartados.

**`build.rs` con un archivo de datos.** Separaría el catálogo en un archivo YAML o CSV. Añade un script de compilación y un analizador. La macro da la misma fuente única dentro de Rust y el compilador valida cada literal.

### Cifras de la comparación

Benchmark local en Windows x86_64 con rustc 1.100.1. Es un ejemplo de una ejecución, no una referencia ni un umbral.

| Variante | 10 M clasificaciones | 10 000 lotes de 1000 |
| --- | --- | --- |
| Bisección sobre la tabla | ~370 ms | — |
| Bisección con filtro de longitud | ~240 ms | — |
| `match` generado por la macro | ~57 ms | ~380 ms |

La versión inicial con `match` escrito a mano dio unos 17 ms en otra ejecución, sin LTO `"fat"` y con cinco paquetes menos. Las cifras no son estrictamente comparables. Elegimos el `match` de literales generado desde una única tabla. [Procedimiento de medición](../motor.md#benchmark)

## Consecuencias

Un pánico o un error en la frontera nativa no cierra la app. La revisión degrada las comprobaciones del catálogo a «Sin verificar» y las demás se completan. Lo verifica NFN-08. [Requisitos](../requisitos.md)

Cada entrada del catálogo tiene producto y fuente pública, verificados por prueba. Lo verifica NFN-09. Para añadir una entrada:

1. Escríbela en `catalogo!` respetando el orden por bytes del identificador.
2. Indica el producto y una fuente `https://`. Si es Google Play, la URL termina en `?id=` seguido del paquete.
3. Añade el paquete a la prueba de su marca en `lib.rs`.
4. Ejecuta `cargo test`. Las pruebas de orden, fuente y coincidencia fallan si falta algo.
5. Actualiza la tabla del catálogo en la [guía del motor](../motor.md#catálogo). [Guía de contribución](../../CONTRIBUTING.md)

Actualizar Rust requiere editar `rust-toolchain.toml` y revisar los lints nuevos. El flujo de integración usa el canal fijado.

El perfil de publicación tarda más en compilar por `lto = "fat"` y `codegen-units = 1`.

## Referencias

| Fuente | Qué se tomó |
| --- | --- |
| [Rust 1.81](https://blog.rust-lang.org/2024/09/05/Rust-1.81.0/) | Un pánico no capturado en una ABI sin propagación aborta el proceso. Motiva la contención. |
| [uniffi-rs, `rustcalls.rs`](https://github.com/mozilla/uniffi-rs/blob/main/uniffi_core/src/ffi/rustcalls.rs) | `catch_unwind` en cada llamada de la frontera y liberación protegida de la carga del pánico. |
| [ffi-support](https://github.com/mozilla/ffi-support) | Antecedente archivado del mismo patrón, sustituido por UniFFI. |
| [CHANGELOG de jni 0.22.5](https://raw.githubusercontent.com/jni-rs/jni-rs/v0.22.5/CHANGELOG.md) | API de contención de jni 0.22 y retirada de la 0.22.0. Base de la opción futura. |
| [cargo-ndk](https://github.com/bbqsrc/cargo-ndk) | `-o` deja cada `.so` en la estructura de `jniLibs` que empaqueta Gradle. |
| [Overrides de rustup](https://rust-lang.github.io/rustup/overrides.html) | `rust-toolchain.toml` con canal, componentes y destinos. |
| [Perfiles de Cargo](https://doc.rust-lang.org/cargo/reference/profiles.html) | Opciones del perfil de publicación y la exclusión de `panic` en pruebas. |
| [stalkerware-indicators](https://github.com/AssoEchap/stalkerware-indicators) | Formato de indicador con producto y fuente. Esta decisión no incorpora sus datos. |
