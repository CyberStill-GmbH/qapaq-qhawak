# ADR 0006 · Interfaz con vistas del framework, sin AndroidX en ejecución

**Estado** Reemplazado en parte. La arquitectura oficial usa Compose y AndroidX; la interfaz de Views sin AndroidX no aplica.

**Fuente** Rama `dotcita/qhawak-backend-ci`, commit `be2b984848349b311d76c3e6b21b1d44efad71aa` (introducido en `411f35336cc70af837116e9bbf441989451ebecf`). El contenido siguiente se conserva; solo cambia el estado.

## Contexto

La interfaz muestra una cabecera, un botón para volver a revisar y una lista de secciones con hallazgos. Cada hallazgo tiene un texto, un estado y, a veces, un botón que abre Ajustes. La aplicación inspecciona permisos sensibles de otras apps, de modo que su propio código y sus dependencias forman parte de lo que una persona debe confiar. El SDK mínimo es 26.

## Decisión

Construir la interfaz con vistas del framework de Android y sin bibliotecas en tiempo de ejecución.

- [MainActivity](../../app/src/main/java/pe/qapaq/qhawak/MainActivity.kt) extiende `android.app.Activity` y crea las vistas en código: `LinearLayout`, `TextView`, `Button`, `ProgressBar` e `ImageView`.
- La lista usa `ListView` con un `BaseAdapter` que reutiliza las vistas de los elementos visibles.
- El tema es `Theme.Material.Light.NoActionBar` del sistema, declarado en el [manifiesto](../../app/src/main/AndroidManifest.xml).
- El trabajo en segundo plano usa un `Executor` de un solo hilo y `Future`, de `java.util.concurrent`.
- El [módulo Android](../../app/build.gradle.kts) solo declara dependencias de prueba: JUnit para la JVM, y JUnit, `androidx.test.ext:junit` y `androidx.test:runner` para la instrumentación. AndroidX aparece únicamente en la APK de pruebas. El complemento de Kotlin añade su biblioteca estándar a la aplicación.

## Opciones consideradas

**AppCompat, Material Components y RecyclerView.** Son la base habitual de una app Android y resuelven temas, compatibilidad e inserciones de ventana. Añaden código de terceros a la APK, reglas de manifiesto fusionadas y actualizaciones periódicas que revisar. Para una pantalla con una lista, el beneficio no compensa.

**Jetpack Compose.** Requiere el compilador de Compose, su runtime y varias bibliotecas de AndroidX. Añade más dependencias que AppCompat para la misma pantalla.

## Consecuencias

La APK contiene el código Kotlin propio, la biblioteca estándar de Kotlin y `libqhawak.so`. Ninguna dependencia añade permisos, proveedores o servicios al manifiesto fusionado. Esto simplifica la comprobación de NFN-01. [Requisitos y aceptación](../requisitos.md)

Algunas APIs del framework están obsoletas y llevan `@Suppress("DEPRECATION")` en su punto de uso:

- `View.systemUiVisibility` con `SYSTEM_UI_FLAG_LIGHT_STATUS_BAR` y `SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR`, para iconos oscuros sobre el fondo claro. Su reemplazo, `WindowInsetsController`, existe desde API 30.
- `Window.statusBarColor` y `Window.navigationBarColor`. Desde Android 15, con `targetSdk` 35, el sistema dibuja la app de borde a borde y estos colores dejan de aplicarse.

El borde a borde de API 35 se gestiona con `fitsSystemWindows` en la vista raíz. El sistema aplica a esa vista un relleno igual a las barras de estado y navegación, y el contenido queda fuera de ellas. Las barras muestran el color de fondo de la raíz.

Cuando una de estas APIs se retire o cambie de comportamiento, habrá que sustituirla por su equivalente del framework con una comprobación de `Build.VERSION.SDK_INT`, como ya se hace con `isAccessibilityHeading`. La matriz manual incluye el giro, el tamaño de texto ampliado y TalkBack para detectar regresiones visuales. [Plan de pruebas](../pruebas.md)
