import java.util.Properties

val crate = rootProject.file("native")
val destino = layout.buildDirectory.dir("generated/rustJni")
val compilarMotor = tasks.register<Exec>("compilarMotor") {
    group = "build"
    description = "Compila el clasificador Rust para Android"
    workingDir(crate)
    inputs.files(fileTree(crate) { include("Cargo.toml", "Cargo.lock", "src/**") })
    outputs.dir(destino)
    val propiedades = Properties()
    rootProject.file("local.properties").takeIf { it.exists() }?.inputStream()?.use {
        propiedades.load(it)
    }
    val sdk = propiedades.getProperty("sdk.dir") ?: System.getenv("ANDROID_HOME")
        ?: System.getenv("ANDROID_SDK_ROOT")
    if (sdk != null) environment("ANDROID_NDK_HOME", File(sdk, "ndk/28.2.13676358"))
    commandLine("cargo", "ndk", "-t", "arm64-v8a", "-t", "armeabi-v7a",
        "-t", "x86", "-t", "x86_64", "--platform", "26", "-o", destino.get().asFile,
        "build", "--release", "--locked")
}
tasks.named("preBuild") { dependsOn(compilarMotor) }
