pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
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
