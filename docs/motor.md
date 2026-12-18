# Compilación y medición del motor

Instala el NDK **28.2.13676358** desde SDK Manager, prepara Rust con rustup y ejecuta desde la raíz del proyecto los siguientes comandos.

```sh
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
cargo install cargo-ndk --version 4.1.2 --locked
cargo fmt --manifest-path native/Cargo.toml --check
cargo clippy --locked --manifest-path native/Cargo.toml --all-targets -- -D warnings
cargo clippy --locked --manifest-path native/Cargo.toml --target aarch64-linux-android -- -D warnings
cargo test --locked --manifest-path native/Cargo.toml
cargo bench --locked --manifest-path native/Cargo.toml --bench inventario
```

Los tres primeros comandos son los mismos que ejecuta el flujo de integración antes de compilar la app. El segundo `clippy` revisa el módulo JNI, que solo se compila para Android. Si falta el componente, instálalo con `rustup component add rustfmt clippy`.

Android Studio debe heredar un PATH que incluya Cargo. Gradle toma la ruta del SDK de `local.properties` o de `ANDROID_HOME`. La tarea `:app:compilarMotor` produce `libqhawak.so` en `app/build/generated/rustJni/<abi>/`. Al ensamblar la aplicación, Gradle incorpora las cuatro bibliotecas en el APK.

## Interfaz pública y marcas

La biblioteca expone `clasificar`, que devuelve la marca de un identificador, y `clasificar_lote`, que procesa el lote separado por bytes cero y devuelve una marca por entrada en el mismo orden. La función JNI `Java_pe_qapaq_qhawak_Motor_procesar` solo existe al compilar para Android y delega en `clasificar_lote`.

Las marcas son las constantes `NINGUNA` (0), `CONTROL_REMOTO` (1) y `ACCESIBILIDAD` (2). Kotlin declara los mismos nombres y valores en `object Marca` de `Reglas.kt`. Para añadir una marca sigue el contrato. [ADR 0005](adr/0005-contrato-de-marcas.md)

## Pruebas

`cargo test` ejecuta ocho pruebas en el equipo de compilación:

| Prueba | Qué comprueba |
| --- | --- |
| `identifica_todos_los_paquetes_de_control_remoto` | Cada identificador de control remoto del catálogo devuelve `CONTROL_REMOTO`. |
| `reconoce_los_identificadores_de_accesibilidad_catalogados` | Cada identificador de accesibilidad devuelve `ACCESIBILIDAD`. |
| `exige_coincidencia_completa_y_respeta_mayusculas` | Prefijos, sufijos, otra capitalización y la cadena vacía devuelven `NINGUNA`. |
| `conserva_posiciones_duplicados_y_desconocidos_en_el_lote_jni` | El lote conserva el orden, los duplicados y los desconocidos. |
| `las_marcas_son_bits_disjuntos` | `NINGUNA` vale cero y las otras marcas son potencias de dos distintas. |
| `un_lote_de_un_elemento_devuelve_una_marca` | Un lote sin separador devuelve una sola marca. |
| `un_separador_final_produce_una_entrada_vacia_sin_coincidencia` | Un separador al final cuenta como una entrada vacía sin coincidencia. |
| `acepta_bytes_no_ascii_sin_coincidir` | Bytes UTF-8 fuera de ASCII se procesan sin error y sin coincidencia. |

El formato del lote del lado Kotlin se prueba en la JVM y la biblioteca cargada en Android se prueba con instrumentación. [Plan de pruebas](pruebas.md)

## Benchmark

El benchmark usa un inventario sintético de 1000 identificadores: un 10 % de control remoto, un 10 % de accesibilidad y el resto desconocido. Mide dos cosas:

- Diez millones de llamadas a `clasificar`, una por identificador.
- Diez mil llamadas a `clasificar_lote` con el lote completo, en el mismo formato que envía Kotlin. Incluye la separación por bytes cero y la creación del vector de marcas, pero no la copia de la frontera JNI.

Registra equipo, sistema, versión de Rust y duración para comparar revisiones. Como ejemplo, una ejecución local en Windows x86_64 con rustc 1.100 y cargo 1.100.1 informó unos 17 ms para los diez millones de clasificaciones y unos 74 ms para los diez mil lotes. Son valores de una sola ejecución en un equipo concreto y no sirven como referencia ni como umbral.

Los tiempos de PackageManager, la copia JNI y el dibujado de la lista requieren mediciones independientes en Android.
