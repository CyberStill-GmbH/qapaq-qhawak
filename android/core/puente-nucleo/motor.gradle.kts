import java.util.Properties

val nucleo = rootProject.file("nucleo")
val deteccion = rootProject.file("deteccion/nucleo-rust")
val jniDestino = layout.buildDirectory.dir("generated/rustJni")
val uniffiDestino = layout.buildDirectory.dir("generated/uniffi")

fun sdkDir(): String? {
    val propiedades = Properties()
    rootProject.file("local.properties").takeIf { it.exists() }?.inputStream()?.use {
        propiedades.load(it)
    }
    return propiedades.getProperty("sdk.dir") ?: System.getenv("ANDROID_HOME")
        ?: System.getenv("ANDROID_SDK_ROOT")
}

val compilarMotor = tasks.register<Exec>("compilarMotor") {
    group = "build"
    description = "Compila libqhawak.so con alineación de 16 KB"
    workingDir(nucleo)
    inputs.files(fileTree(nucleo) { include("Cargo.toml", "Cargo.lock", "crates/**") })
    inputs.files(fileTree(deteccion) { include("Cargo.toml", "crates/**") })
    outputs.dir(jniDestino)
    val sdk = sdkDir()
    if (sdk != null) environment("ANDROID_NDK_HOME", File(sdk, "ndk/28.2.13676358"))
    environment("RUSTFLAGS", "-C link-arg=-Wl,-z,max-page-size=16384")
    commandLine(
        "cargo", "ndk", "-t", "arm64-v8a", "-t", "armeabi-v7a",
        "-t", "x86", "-t", "x86_64", "--platform", "26", "-o", jniDestino.get().asFile,
        "build", "--release", "--locked", "-p", "puente-ffi",
    )
}

val generarUniffi = tasks.register<Exec>("generarUniffi") {
    group = "build"
    description = "Genera bindings Kotlin UniFFI desde la biblioteca anfitrión"
    workingDir(nucleo)
    dependsOn(compilarMotor)
    inputs.files(fileTree(nucleo) { include("Cargo.toml", "Cargo.lock", "crates/**") })
    inputs.files(fileTree(deteccion) { include("Cargo.toml", "crates/**") })
    outputs.dir(uniffiDestino)
    commandLine(
        "cargo", "run", "--locked", "-p", "puente-ffi", "--bin", "uniffi-bindgen", "--",
        "generate", "--library", "target/release/libqhawak.so",
        "--language", "kotlin", "--out-dir", uniffiDestino.get().asFile,
    )
    doFirst {
        // Bindings desde la biblioteca anfitrión sin strip, no desde el .so Android.
        project.exec {
            workingDir(nucleo)
            commandLine("cargo", "build", "--locked", "-p", "puente-ffi", "--release")
        }
    }
}

tasks.named("preBuild") {
    dependsOn(compilarMotor)
    dependsOn(generarUniffi)
}
