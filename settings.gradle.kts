pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal {
            content {
                // Los marcadores de plugins de Kotlin en Plugin Portal no son el mismo POM que Maven Central.
                excludeGroupByRegex("org\\.jetbrains\\.kotlin(\\..*)?")
            }
        }
    }
}
dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google()
        mavenCentral()
    }
}
rootProject.name = "Qapaq Qhawak"
include(":android:app")
include(":android:core:diseno")
include(":android:core:navegacion")
include(":android:core:puente-nucleo")
include(":android:core:pruebas")
include(":android:adaptadores:sistema-android")
include(":android:adaptadores:almacenamiento")
include(":android:funcionalidades:inicio")
include(":android:funcionalidades:hallazgos")
include(":android:funcionalidades:accesos")
include(":android:funcionalidades:ajustes")
include(":android:funcionalidades:avisos")
include(":android:funcionalidades:bienvenida")
// El recolector del motor de detección tiene su propia compilación en deteccion/recolector-android.
include(":deteccion:nucleo")
include(":deteccion:android")
project(":deteccion:nucleo").projectDir = file("deteccion/recolector-android/nucleo")
project(":deteccion:android").projectDir = file("deteccion/recolector-android/android")
