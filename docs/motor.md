# Compilación y medición del motor

Instala el NDK **28.2.13676358** desde SDK Manager y prepara Rust con rustup. El archivo [rust-toolchain.toml](../rust-toolchain.toml) fija el compilador `1.100.1`, los componentes `rustfmt` y `clippy` y los cuatro destinos Android. rustup lo aplica al ejecutar Cargo dentro del repositorio. [Overrides de rustup](https://rust-lang.github.io/rustup/overrides.html) Ejecuta desde la raíz del proyecto los siguientes comandos.

```sh
rustup toolchain install 1.100.1 --profile minimal -c rustfmt -c clippy -t aarch64-linux-android -t armv7-linux-androideabi -t i686-linux-android -t x86_64-linux-android
cargo install cargo-ndk --version 4.1.2 --locked
cargo fmt --manifest-path native/Cargo.toml --check
cargo clippy --locked --manifest-path native/Cargo.toml --all-targets -- -D warnings
cargo clippy --locked --manifest-path native/Cargo.toml --target aarch64-linux-android -- -D warnings
cargo test --locked --manifest-path native/Cargo.toml
cargo bench --locked --manifest-path native/Cargo.toml --bench inventario
```

El primer comando instala la cadena fijada con sus componentes y destinos. Los comandos de `fmt`, `clippy` y `test` son los mismos que ejecuta el flujo de integración antes de compilar la app. El segundo `clippy` revisa el módulo JNI, que solo se compila para Android.

Android Studio debe heredar un PATH que incluya Cargo. Gradle toma la ruta del SDK de `local.properties` o de `ANDROID_HOME`. La tarea `:app:compilarMotor` llama a [cargo-ndk](https://github.com/bbqsrc/cargo-ndk), que con `-o` deja cada `libqhawak.so` en la estructura de `jniLibs`, bajo `app/build/generated/rustJni/<abi>/`. Al ensamblar la aplicación, Gradle incorpora las cuatro bibliotecas en el APK.

## Configuración del crate

[Cargo.toml](../native/Cargo.toml) usa la edición 2024 con `rust-version = "1.85"`. Declara los lints en la sección `[lints]`, de modo que se aplican igual en el IDE, en Gradle y en el flujo de integración. El perfil de publicación usa `lto = "fat"`, `codegen-units = 1`, sin símbolos de depuración y `panic = "unwind"`. Este último valor es obligatorio: la frontera JNI contiene los pánicos con `catch_unwind`. [ADR 0007](adr/0007-endurecimiento-del-motor.md)

## Interfaz pública y marcas

La biblioteca expone `clasificar`, que devuelve la marca de un identificador, y `clasificar_lote`, que procesa el lote separado por bytes cero y devuelve una marca por entrada en el mismo orden. La función JNI `Java_pe_qapaq_qhawak_Motor_procesar` solo existe al compilar para Android. Delega en `clasificar_lote` a través de `proteger`, que convierte un pánico o un error de la JVM en una `IllegalStateException`. La app degrada entonces el catálogo a «Sin verificar» y no se cierra (NFN-08).

Las marcas son las constantes `NINGUNA` (0), `CONTROL_REMOTO` (1) y `ACCESIBILIDAD` (2). Kotlin declara los mismos nombres y valores en `object Marca` de `Reglas.kt`. Para añadir una marca sigue el contrato. [ADR 0005](adr/0005-contrato-de-marcas.md)

## Catálogo

El catálogo está en [catalogo.rs](../native/src/catalogo.rs). Cada entrada se declara una sola vez en la macro `catalogo!`, que genera la tabla `CATALOGO` con producto y fuente y un `match` de literales que usa la clasificación. Esta tabla reproduce las 15 entradas actuales.

| Paquete | Marca | Producto | Fuente |
| --- | --- | --- | --- |
| `com.anydesk.adcontrol.ad1` | `CONTROL_REMOTO` | AnyDesk plugin ad1 | [Google Play](https://play.google.com/store/apps/details?id=com.anydesk.adcontrol.ad1) |
| `com.anydesk.anydeskandroid` | `CONTROL_REMOTO` | AnyDesk | [Google Play](https://play.google.com/store/apps/details?id=com.anydesk.anydeskandroid) |
| `com.carriez.flutter_hbb` | `CONTROL_REMOTO` | RustDesk | [GitHub, `build.gradle`](https://github.com/rustdesk/rustdesk/blob/master/flutter/android/app/build.gradle) · [F-Droid](https://f-droid.org/en/packages/com.carriez.flutter_hbb/) |
| `com.google.android.accessibility.switchaccess` | `ACCESIBILIDAD` | Accesibilidad con interruptores | [Google Play](https://play.google.com/store/apps/details?id=com.google.android.accessibility.switchaccess) |
| `com.google.android.apps.accessibility.voiceaccess` | `ACCESIBILIDAD` | Voice Access | [Google Play](https://play.google.com/store/apps/details?id=com.google.android.apps.accessibility.voiceaccess) |
| `com.google.android.marvin.talkback` | `ACCESIBILIDAD` | TalkBack (Android Accessibility Suite) | [Google Play](https://play.google.com/store/apps/details?id=com.google.android.marvin.talkback) |
| `com.logmein.rescuemobile` | `CONTROL_REMOTO` | LogMeIn Rescue Customer | [Google Play](https://play.google.com/store/apps/details?id=com.logmein.rescuemobile) |
| `com.sand.airdroid` | `CONTROL_REMOTO` | AirDroid | [Google Play](https://play.google.com/store/apps/details?id=com.sand.airdroid) |
| `com.sand.airdroidbiz` | `CONTROL_REMOTO` | AirDroid Business | [Google Play](https://play.google.com/store/apps/details?id=com.sand.airdroidbiz) |
| `com.splashtop.sos` | `CONTROL_REMOTO` | Splashtop SOS | [Google Play](https://play.google.com/store/apps/details?id=com.splashtop.sos) |
| `com.splashtop.streamer.addon.knox` | `CONTROL_REMOTO` | Splashtop Add-on: Samsung | [Google Play](https://play.google.com/store/apps/details?id=com.splashtop.streamer.addon.knox) |
| `com.teamviewer.host.market` | `CONTROL_REMOTO` | TeamViewer Host | [Google Play](https://play.google.com/store/apps/details?id=com.teamviewer.host.market) |
| `com.teamviewer.quicksupport.market` | `CONTROL_REMOTO` | TeamViewer QuickSupport | [Google Play](https://play.google.com/store/apps/details?id=com.teamviewer.quicksupport.market) |
| `com.teamviewer.teamviewer.market.mobile` | `CONTROL_REMOTO` | TeamViewer Remote Control | [Google Play](https://play.google.com/store/apps/details?id=com.teamviewer.teamviewer.market.mobile) |
| `com.zoho.assist.agent` | `CONTROL_REMOTO` | Zoho Assist (aplicación del cliente) | [Google Play](https://play.google.com/store/apps/details?id=com.zoho.assist.agent) |

Se incluyen identificadores que permiten controlar o asistir **este** teléfono. Se excluyen los visores que controlan otros equipos. Las fuentes de Google Play se comprobaron el 2026-12-18. RustDesk ya no está en Google Play y se documenta por el `applicationId` de su repositorio. `com.teamviewer.teamviewer.market.mobile` controla otros equipos y queda pendiente de revisión. [Criterio de inclusión](adr/0007-endurecimiento-del-motor.md#criterio-de-inclusión-de-paquetes)

### Añadir una entrada

1. Escribe la entrada en `catalogo!` en su posición por orden de bytes del identificador. En ASCII, `.` va antes que los dígitos, estos antes que las mayúsculas, `_` después de las mayúsculas y las minúsculas al final.
2. Indica el nombre del producto y una fuente pública `https://` que asocie el paquete con el producto. Para Google Play usa `https://play.google.com/store/apps/details?id=` seguido del paquete exacto.
3. Añade el paquete a `identifica_todos_los_paquetes_de_control_remoto` o a `reconoce_los_identificadores_de_accesibilidad_catalogados` en [lib.rs](../native/src/lib.rs), y un identificador parecido a `exige_coincidencia_completa_y_respeta_mayusculas` si aporta un caso nuevo.
4. Ejecuta `cargo test`. Las pruebas de orden, gramática, fuente y coincidencia con el `match` fallan si algo falta.
5. Añade la fila a la tabla anterior. [Guía de contribución](../CONTRIBUTING.md)

## Pruebas

`cargo test` ejecuta quince pruebas en el equipo de compilación: once en `lib.rs`, sobre clasificación, lote, marcas, contención de pánicos y propiedades, y cuatro en `catalogo.rs`, sobre orden, fuentes, gramática y coincidencia entre tabla y `match`. La lista con su requisito está en el plan de pruebas. [Pruebas Rust](pruebas.md#pruebas-rust)

El formato del lote del lado Kotlin se prueba en la JVM y la biblioteca cargada en Android se prueba con instrumentación. [Plan de pruebas](pruebas.md)

## Benchmark

El benchmark usa un inventario sintético de 1000 identificadores: un 10 % de control remoto, un 10 % de accesibilidad y el resto desconocido. Mide dos cosas:

- Diez millones de llamadas a `clasificar`, una por identificador.
- Diez mil llamadas a `clasificar_lote` con el lote completo, en el mismo formato que envía Kotlin. Incluye la separación por bytes cero y la creación del vector de marcas, pero no la copia de la frontera JNI.

Registra equipo, sistema, versión de Rust y duración para comparar revisiones. Como ejemplo, una ejecución local en Windows x86_64 con rustc 1.100.1 y el catálogo de quince entradas informó unos 57 ms para los diez millones de clasificaciones y unos 380 ms para los diez mil lotes. Las alternativas medidas en el mismo equipo fueron más lentas: unos 370 ms con bisección sobre la tabla y unos 240 ms con un filtro previo por longitud, ambos para diez millones de clasificaciones. La versión inicial, con diez entradas y sin LTO `"fat"`, dio unos 17 ms en otra ejecución. Las cifras no son estrictamente comparables. Son valores de una sola ejecución en un equipo concreto y no sirven como referencia ni como umbral. [Alternativas](adr/0007-endurecimiento-del-motor.md#alternativas-consideradas)

Los tiempos de PackageManager, la copia JNI y el dibujado de la lista requieren mediciones independientes en Android.
