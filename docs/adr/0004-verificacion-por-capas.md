# ADR 0004 · Verificación e integración continua por capas

**Estado** Reemplazado en parte. La verificación por capas sigue; los comandos, flavors y el puente UniFFI de esta rama sustituyen las rutas `app/` y JNI.

**Fuente** Rama `dotcita/qhawak-backend-ci`, commit `be2b984848349b311d76c3e6b21b1d44efad71aa` (introducido en `411f35336cc70af837116e9bbf441989451ebecf`). El contenido siguiente se conserva; solo cambia el estado.

## Contexto

El proyecto combina Rust compilado para cuatro ABI, Kotlin sobre el SDK 35 y comportamiento que depende del dispositivo. Un fallo en cualquiera de esas partes puede pasar inadvertido si el flujo solo ensambla la APK. La compilación de integración llegó a fallar porque Java usaba por defecto el destino 1.8 y Kotlin el 17. Además, el permiso `QUERY_ALL_PACKAGES` produce un aviso de lint que, sin una decisión explícita, obliga a elegir entre ignorar todo lint o bloquear cada ejecución.

## Decisión

El [flujo de integración](../../.github/workflows/android.yml) se ejecuta en cada envío y solicitud de cambios, en este orden. Cada capa detiene el flujo si falla, y las más baratas van primero.

| Capa | Comando o paso | Qué detecta |
| --- | --- | --- |
| Formato Rust | `cargo fmt --check` | Diferencias con el formato estándar. |
| Lints Rust | `cargo clippy -D warnings` en el anfitrión con `--all-targets`, y de nuevo para `aarch64-linux-android` | Avisos del compilador y de clippy, incluido el módulo JNI que solo existe al compilar para Android. |
| Pruebas Rust | `cargo test --locked` | Catálogo, lote y contrato de marcas. |
| Pruebas JVM | `:app:testDebugUnitTest` | Reglas de interpretación y formato del lote. [ADR 0003](0003-reglas-en-la-jvm.md) |
| Lint Android | `:app:lintDebug` con `abortOnError` | Problemas del manifiesto, recursos y uso del SDK. |
| Ensamblado | `:app:assembleDebug :app:assembleDebugAndroidTest :app:assembleRelease` | Compilación cruzada del motor y empaquetado. La variante de publicación pasa por R8 sin firmar, lo que comprueba que las reglas de conservación mantienen el método nativo. |
| Comprobación de la APK | `apksigner verify`, `aapt2 dump permissions`, `aapt2 dump badging`, búsqueda de `lib/<abi>/libqhawak.so` y `sha256sum` | Firma válida de la APK de depuración. En ambas variantes se comprueba la ausencia del permiso de Internet (NFN-01), el SDK mínimo 26 y las bibliotecas en las cuatro ABI (NFN-06). Se publica la suma. |
| Instrumentación | `:app:connectedDebugAndroidTest` en emulador x86_64 API 35 | Lecturas reales de Android, carga de la biblioteca y publicación del informe. |

El destino JVM es 17 tanto en `compileOptions` como en `kotlinOptions`, y coincide con el JDK del flujo. Fijarlo evita depender del valor por defecto de cada herramienta. [Módulo Android](../../app/build.gradle.kts)

Lint se configura en [app/lint.xml](../../app/lint.xml). La única supresión es `QueryAllPackagesPermission`, y el archivo cita la decisión que la justifica. [ADR 0001](0001-inspeccion-local.md) Toda supresión nueva debe ir en ese archivo, con su identificador de problema y un comentario que remita a un requisito o ADR. Las supresiones globales o por severidad quedan descartadas.

Los informes se conservan como artefactos aunque una capa falle:

| Artefacto | Contenido |
| --- | --- |
| `informes-verificacion` | `app/build/reports/` y `app/build/test-results/`: informes HTML y XML de las pruebas JVM y de lint. |
| `qapaq-qhawak-android` | APK de depuración y `SHA256SUMS`. |
| `informes-instrumentados` | `app/build/reports/androidTests/` y `app/build/outputs/androidTest-results/`. |

## Opciones consideradas

**Un único paso `./gradlew build`.** Es más corto, pero mezcla capas, ejecuta variantes innecesarias y deja fuera `fmt` y `clippy`. Un fallo se localiza peor.

**Matriz de emuladores con varias API.** Cubriría API 26, 30 y 37, donde cambian la depuración inalámbrica y el enmascarado de ADB. Multiplica la duración del flujo y aun así no reproduce a los fabricantes. Las ramas que dependen de la versión ya se prueban en la JVM con el nivel de API como parámetro. Queda como ampliación posible.

**Desactivar lint o usar una línea base.** Una línea base acepta todos los avisos existentes sin explicarlos. Preferimos suprimir solo lo que tiene una decisión documentada.

## Consecuencias

Un cambio llega a la rama principal con evidencia de formato, lints, pruebas en tres entornos y una APK verificada. El tiempo del flujo está acotado a 45 minutos y la mayor parte corresponde al emulador.

La compilación de Gradle invoca Cargo en `preBuild`. Ejecutar cualquier tarea de la app, incluidas las pruebas JVM, requiere Rust, los cuatro destinos Android y cargo-ndk. [Guía del motor](../motor.md)

El flujo no sustituye la validación en dispositivo. Quedan manuales los interruptores reales de depuración, los administradores configurados, instaladores distintos de Google Play, la navegación de cada fabricante, TalkBack, el tamaño de texto ampliado y las mediciones de tiempo en el teléfono. Estos casos siguen la matriz de aceptación manual. [Plan de pruebas](../pruebas.md)
