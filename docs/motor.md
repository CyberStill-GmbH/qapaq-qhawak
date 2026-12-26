# Compilación y medición del motor

Instala el NDK **28.2.13676358** desde SDK Manager, prepara Rust con rustup y ejecuta desde la raíz del proyecto los siguientes comandos.

```sh
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
cargo install cargo-ndk --version 4.1.2 --locked
cargo test --locked --manifest-path nucleo/Cargo.toml
cargo bench --locked --manifest-path nucleo/Cargo.toml --bench inventario
```

Android Studio debe heredar un PATH que incluya Cargo. Gradle toma la ruta del SDK de `local.properties` o de `ANDROID_HOME`. La tarea `:android:app:compilarMotor` produce `libqhawak.so` en `android/app/build/generated/rustJni/<abi>/`. Al ensamblar la aplicación, Gradle incorpora las cuatro bibliotecas en el APK.

El benchmark ejecuta diez millones de cotejos con una mezcla fija de identificadores conocidos y desconocidos. Registra equipo, versión de Rust y duración para comparar revisiones. Los tiempos de PackageManager, la copia JNI y el dibujado de la lista requieren mediciones independientes en Android.
