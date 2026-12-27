plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.android)
    alias(libs.plugins.kotlin.compose)
}

android {
    namespace = "pe.qapaq.qhawak"
    compileSdk = 35
    ndkVersion = "28.2.13676358"
    defaultConfig {
        minSdk = 26
        targetSdk = 35
        versionCode = 1
        versionName = "0.2.0"
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }
    flavorDimensions += "distribucion"
    productFlavors {
        create("personal") {
            dimension = "distribucion"
            applicationId = "pe.qapaq.qhawak.personal"
        }
        create("gestionada") {
            dimension = "distribucion"
            applicationId = "pe.qapaq.qhawak.gestionada"
        }
    }
    buildTypes {
        getByName("release") {
            isMinifyEnabled = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro",
            )
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions { jvmTarget = "17" }
    buildFeatures {
        compose = true
        buildConfig = true
    }
    lint {
        // QUERY_ALL_PACKAGES está aprobado en ADR 0001: el inventario completo no sale del teléfono.
        disable += "QueryAllPackagesPermission"
    }
}

androidComponents {
    beforeVariants(selector().withFlavor("distribucion" to "gestionada").withBuildType("release")) { variant ->
        variant.enable = false
    }
}

dependencies {
    implementation(project(":android:core:diseno"))
    implementation(project(":android:core:navegacion"))
    implementation(project(":android:core:puente-nucleo"))
    implementation(project(":android:adaptadores:sistema-android"))
    implementation(project(":android:adaptadores:almacenamiento"))
    implementation(project(":android:funcionalidades:inicio"))
    implementation(project(":android:funcionalidades:hallazgos"))
    implementation(project(":android:funcionalidades:accesos"))
    implementation(project(":android:funcionalidades:ajustes"))
    implementation(project(":android:funcionalidades:avisos"))
    implementation(project(":android:funcionalidades:bienvenida"))
    implementation(libs.workRuntime)
    debugImplementation(project(":android:core:pruebas"))
    implementation(platform(libs.compose.bom))
    implementation(libs.compose.ui)
    implementation(libs.compose.material3)
    implementation(libs.androidx.activity.compose)
    implementation(libs.splashscreen)
    implementation(libs.profileinstaller)
    implementation(libs.compose.animation)
    implementation(libs.androidx.navigation.compose)
    implementation(libs.androidx.lifecycle.runtime.compose)
    implementation(libs.androidx.lifecycle.viewmodel.compose)
    implementation(libs.kotlinx.coroutines.android)
    androidTestImplementation(libs.junit)
    androidTestImplementation(libs.androidx.junit)
    androidTestImplementation(libs.androidx.test.runner)
    androidTestImplementation(platform(libs.compose.bom))
    androidTestImplementation(libs.compose.ui.test.junit4)
    debugImplementation(libs.compose.ui.test.manifest)
}
