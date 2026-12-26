# Contexto y contenedores

C4 de la app Android 0.2.0, fase 2. La unidad de despliegue sigue siendo una APK. No hay portal web, consola ni backend en este repositorio.

Documentos relacionados: [módulos](modulos-y-dependencias.md), [puente](puente-kotlin-rust.md), [ADR 0010](decisiones/0010-uniffi.md), [ADR 0011](decisiones/0011-persistencia-local.md), [ADR 0012](decisiones/0012-puerto-motor-deteccion.md). El C4 de la versión 0.1.0 está en [`docs/arquitectura.md`](../arquitectura.md).

## Nivel 1 · Contexto

La persona abre Qapaq Qhawak, pide una revisión y lee un resumen en la pestaña Inicio. La app consulta Android del perfil actual. En esta fase no envía resultados a ninguna organización, aunque la variante `gestionada` declara el permiso `INTERNET`.

```mermaid
flowchart LR
    persona["Persona que usa el teléfono"]
    qhawak["Qapaq Qhawak<br/>APK Android 0.2.0"]
    android["Android del perfil actual<br/>paquetes, accesibilidad, administración y ajustes"]
    persona -->|"Abre la app y pulsa Revisar ahora"| qhawak
    qhawak -->|"Lee inventario y ajustes visibles"| android
    android -->|"Devuelve datos del perfil"| qhawak
    qhawak -->|"Muestra resumen o error en Inicio"| persona
```

| Actor o sistema | Relación actual |
| --- | --- |
| Persona usuaria | Instala la APK de prueba, abre `MainActivity` y usa las cuatro pestañas. |
| Android | Entrega el inventario visible, servicios de accesibilidad, administradores activos y lecturas de depuración. |
| Organización / Entra ID / consola | No hay cliente ni flujo de sesión. `INTERNET` solo aparece en el manifiesto de `gestionada` (`android/app/src/gestionada/AndroidManifest.xml`). |
| Otras apps del teléfono | Pueden aparecer en hallazgos por origen, accesibilidad, administración o catálogo de control remoto. La app no las modifica. |

`personal` y `gestionada` son dos `applicationId`: `pe.qapaq.qhawak.personal` y `pe.qapaq.qhawak.gestionada` (`android/app/build.gradle.kts`). El inventario completo no sale del teléfono (`docs/adr/0001-inspeccion-local.md`, `docs/arquitectura/modelo-de-amenazas.md`).

## Nivel 2 · Contenedores

Kotlin y Rust comparten el proceso de la APK. Gradle empaqueta `libqhawak.so` para `arm64-v8a`, `armeabi-v7a`, `x86` y `x86_64` (`android/core/puente-nucleo/motor.gradle.kts`).

```mermaid
flowchart TB
    persona["Persona usuaria"]
    subgraph apk["Qapaq Qhawak · un proceso"]
        ui["Interfaz Compose<br/>MainActivity y pantallas provisionales"]
        adapt["Adaptadores Kotlin<br/>RecolectorObservacion y DataStore"]
        puente["core/puente-nucleo<br/>UniFFI y modelos"]
        rust["libqhawak.so<br/>dominio, aplicación y puente-ffi"]
        ui --> adapt
        ui --> puente
        adapt --> puente
        puente --> rust
        rust --> puente
    end
    subgraph dispositivo["Teléfono"]
        sdk["Servicios de Android"]
        disco["Almacenamiento privado<br/>revision_qhawak y preferencias_qhawak"]
    end
    persona --> ui
    adapt --> sdk
    adapt --> disco
```

| Contenedor | Tecnología | Qué hace hoy |
| --- | --- | --- |
| Interfaz | Jetpack Compose, Material 3, Navigation Compose | Arranca en Inicio. Muestra cuatro pestañas. Inicio dispara la revisión. Las otras tres pestañas son texto provisional. |
| Adaptadores | Kotlin | `RecolectorObservacion` arma la observación. `RepositorioRevisionLocal` guarda resumen y hallazgos. `PreferenciasLocales` existe y `MainActivity` lo instancia sin leerlo. |
| Puente | UniFFI 0.29.4, JNA 5.15.0 | Único módulo Kotlin que importa `uniffi.qhawak`. Traduce modelos y llama al núcleo en `Dispatchers.Default`. |
| Núcleo | Rust, crates `dominio`, `aplicacion`, `puente-ffi` | Valida la observación, evalúa con `MotorDeteccionActual`, produce hallazgos y resumen, y guarda la última revisión en memoria del proceso. |
| Android | SDK 26–35 | Fuente de las lecturas. `QUERY_ALL_PACKAGES` está en `android/app/src/main/AndroidManifest.xml`. |
| DataStore | Preferences y DataStore tipado | Conserva la última revisión entre rotación y cierre. `allowBackup=false` y las reglas XML excluyen copias. |

## Recorrido de una revisión en esta fase

```mermaid
sequenceDiagram
    participant P as Persona
    participant I as Inicio provisional
    participant VM as InicioViewModel
    participant R as RecolectorObservacion
    participant N as PuenteNucleo
    participant K as Núcleo Rust
    participant D as DataStore
    P->>I: Pulsa Revisar ahora
    I->>VM: revisar()
    VM->>R: recolectar(hora del teléfono)
    R-->>VM: ObservacionPuente
    VM->>N: ejecutarRevision
    N->>K: ejecutar_revision_ffi
    K-->>N: ResumenFfi
    VM->>N: listarHallazgos
    N->>K: listar_hallazgos_ffi
    VM->>D: guardar resumen y hallazgos
    VM-->>I: estado con resumen o error
```

Al abrir Inicio, el `ViewModel` lee el resumen guardado en DataStore. No llama a `ObtenerResumen` del núcleo. Esa función sí existe en el puente y la usa la prueba instrumentada `recolectaElPerfilYElNucleoDevuelveResumen` (`android/app/src/androidTest/java/pe/qapaq/qhawak/RevisionInstrumentadaTest.kt`).

## Límites de confianza

| Límite | Qué cruza | Cómo lo trata el código |
| --- | --- | --- |
| Android → APK | Paquetes visibles, instalador, firma, accesibilidad, administradores, depuración | Una lectura fallida en `RecolectorObservacion` devuelve `null` y se convierte en lista vacía o `NO_COMPROBABLE`, según el campo. |
| Kotlin → Rust | Observación tipada por UniFFI | `puente-ffi` valida longitudes y formato en el dominio antes de evaluar. |
| Rust → Kotlin | Resumen y hallazgos | El puente traduce enumeraciones a cadenas (`por_revisar`, `alta`, etc.). |
| APK → disco | Resumen y hallazgos serializados | Texto propio en DataStore. Títulos con `\|` se sustituyen por `/`. |
| APK → red | Nada en esta fase | `personal` no declara `INTERNET`. `gestionada` lo declara y no hay código de envío. |
