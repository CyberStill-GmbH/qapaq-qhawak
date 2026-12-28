plugins {
    alias(libs.plugins.android.library)
    alias(libs.plugins.kotlin.android)
}

android {
    namespace = "pe.qapaq.qhawak.core.puente"
    compileSdk = 35
    defaultConfig { minSdk = 26 }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions { jvmTarget = "17" }
    defaultConfig {
        consumerProguardFiles("consumer-rules.pro")
    }
    sourceSets.getByName("main").jniLibs.srcDir(layout.buildDirectory.dir("generated/rustJni"))
    sourceSets.getByName("main").java.srcDir(layout.buildDirectory.dir("generated/uniffi"))
}

dependencies {
    implementation(libs.jna) {
        artifact { type = "aar" }
    }
    implementation(libs.kotlinx.coroutines.android)
}

apply(from = "motor.gradle.kts")
