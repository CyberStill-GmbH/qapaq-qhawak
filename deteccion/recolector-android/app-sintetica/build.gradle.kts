plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.android)
}

// Declara accesos sensibles y no hace nada con ellos. Solo existe para probar el recolector.
android {
    namespace = "pe.qapaq.qhawak.sintetica"
    compileSdk = 35
    defaultConfig {
        // La prueba completa de la app la instala con el nombre de una app conocida, sin nada más de ella.
        applicationId = providers.gradleProperty("paqueteSintetico").getOrElse("pe.qapaq.qhawak.sintetica")
        minSdk = 26
        targetSdk = 35
        versionCode = 7
        versionName = "1"
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions { jvmTarget = "17" }
}

androidComponents {
    beforeVariants(selector().withBuildType("release")) { it.enable = false }
}
