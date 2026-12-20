import java.security.MessageDigest

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

// Versión de la fuente embebida, no del inventario ni del JSON del backend. Gradle registra la lectura.
val fuenteCatalogo = rootProject.layout.projectDirectory.file("native/src/catalogo.rs")
val versionCatalogo = MessageDigest.getInstance("SHA-256")
    .digest(providers.fileContents(fuenteCatalogo).asText.get().replace("\r\n", "\n").toByteArray(Charsets.UTF_8))
    .take(8).joinToString("") { "%02x".format(it.toInt() and 0xff) }

android {
    namespace = "pe.qapaq.qhawak"
    compileSdk = 35
    ndkVersion = "28.2.13676358"
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions {
        jvmTarget = "17"
    }
    defaultConfig {
        applicationId = "pe.qapaq.qhawak"
        minSdk = 26
        targetSdk = 35
        versionCode = 1
        versionName = "0.1.0"
        resValue("string", "version_catalogo", versionCatalogo)
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }
    buildTypes {
        release {
            // Sin firma en el repositorio: la clave de publicación se custodia fuera (README).
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
        }
    }
    sourceSets.getByName("main").jniLibs.srcDir(layout.buildDirectory.dir("generated/rustJni"))
    lint {
        // La configuración por problema y su justificación están en app/lint.xml.
        lintConfig = file("lint.xml")
        abortOnError = true
        checkReleaseBuilds = false
        htmlReport = true
        xmlReport = true
    }
}

apply(from = "native.gradle.kts")

dependencies {
    testImplementation("junit:junit:4.13.2")
    androidTestImplementation("junit:junit:4.13.2")
    androidTestImplementation("androidx.test.ext:junit:1.2.1")
    androidTestImplementation("androidx.test:runner:1.6.2")
}
