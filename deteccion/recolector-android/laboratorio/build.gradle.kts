plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.android)
}

// Herramienta de laboratorio. Ningún otro módulo depende de ella y no tiene variante de publicación.
android {
    namespace = "pe.qapaq.qhawak.laboratorio"
    compileSdk = 35
    defaultConfig {
        applicationId = "pe.qapaq.qhawak.laboratorio"
        minSdk = 26
        targetSdk = 35
        versionCode = 1
        versionName = "1"
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions {
        jvmTarget = "17"
        allWarningsAsErrors = true
    }
    // Sin icono ni interfaz: nada que mostrar.
    lint { disable += "MissingApplicationIcon" }
}

androidComponents {
    beforeVariants(selector().withBuildType("release")) { it.enable = false }
}

dependencies {
    implementation(project(":android"))
    testImplementation(libs.junit)
}
