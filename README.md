# Qapaq Qhawak

Aplicación Android para revisar quién tiene acceso especial al teléfono y qué aplicaciones conviene comprobar. El informe se genera en el dispositivo, en español y para el perfil actual. Los elementos que requieren revisión identifican el paquete o ajuste observado y permiten abrir Ajustes.

## Cómo interpretar el informe

| Comprobación | Qué verás |
| --- | --- |
| Opciones de desarrollador | Rojo si el sistema informa que están activadas, verde si informa que están desactivadas y la lectura es fiable. Si Android oculta el valor, la app ofrece comprobarlo en Ajustes. |
| Depuración USB e inalámbrica | Rojo si el sistema informa que está activada, verde si informa que está desactivada y la lectura es fiable. Si Android oculta el valor, la app ofrece comprobarlo en Opciones de desarrollador. |
| Bloqueo de pantalla | Rojo si el teléfono se desbloquea sin PIN, patrón ni contraseña, con acceso a Seguridad. |
| Accesibilidad | Servicios habilitados, nombre del componente y aviso para los paquetes fuera del catálogo local. |
| Acceso a notificaciones | Apps que pueden leer tus notificaciones, con su componente. Las preinstaladas del sistema son informativas y el resto pide revisión. |
| Administración | Administradores activos en el perfil y acceso a Seguridad para reconocerlos. |
| VPN | Rojo si la red activa pasa por una VPN, con acceso a Ajustes → VPN para ver qué app la proporciona. |
| Control remoto | Coincidencias exactas con paquetes de AnyDesk, TeamViewer, AirDroid, RustDesk, LogMeIn Rescue, Splashtop y Zoho Assist. Cada paquete del catálogo tiene una fuente pública. [Catálogo](docs/motor.md#catálogo) Una herramienta de soporte puede estar instalada con tu autorización. |
| Procedencia | Apps de usuario cuyo instalador registrado difiere de Google Play y apps cuyo origen Android deja sin identificar. Incluye la propia APK. |

Los cambios se hacen en Ajustes. Al volver, la app consulta de nuevo el teléfono. El informe es una revisión básica. Un programa malicioso avanzado, una variante con otro identificador o una aplicación de otro perfil pueden pasar inadvertidos. La procedencia indica el instalador registrado y una coincidencia con el catálogo identifica un nombre de paquete. Ninguna de las dos comprueba la firma del editor. En algunas versiones de Android el estado de las Opciones de desarrollador puede aparecer como desactivado aunque no lo esté. [Alcance por versión y fuentes](docs/fuentes-android.md)

## Obtener e instalar la APK de prueba

1. Abre una ejecución correcta de **Verificación Android** en [GitHub Actions](https://github.com/CyberStill-GmbH/qapaq-qhawak/actions/workflows/android.yml). Descarga el artefacto **qapaq-qhawak-android** y extrae la APK y su archivo `SHA256SUMS`.
2. Desde la carpeta extraída, ejecuta `Get-FileHash .\qapaq-qhawak-debug.apk -Algorithm SHA256` en PowerShell y compara el resultado con `SHA256SUMS`. En Linux, `sha256sum -c SHA256SUMS` hace la comparación.
3. Abre la APK en un dispositivo con Android 8.0 o posterior. Si Android solicita autorización a la aplicación que abre el archivo, concédela para esta instalación. Después, entra en **Ajustes → Aplicaciones → Acceso especial → Instalar aplicaciones desconocidas**, elige esa aplicación y desactiva **Permitir desde esta fuente**. El nombre de la pantalla puede variar según el fabricante.

El artefacto de CI usa una clave de depuración temporal. Una compilación posterior puede tener otra firma y requerir desinstalar la copia de prueba anterior. Para distribución estable, firma la variante de publicación (`:app:assembleRelease`, minificada con R8 y sin firma en el repositorio) con una clave custodiada y revisa la política de visibilidad de paquetes de Google Play. [Firma de aplicaciones](https://developer.android.com/studio/publish/app-signing) · [Política de Google Play](https://support.google.com/googleplay/android-developer/answer/10158779?hl=es)

## Compilar desde el código

Abre esta carpeta en Android Studio con JDK 17. Instala la plataforma Android SDK 35 y el NDK 28.2.13676358 desde SDK Manager. Instala Rust, los cuatro destinos Android y cargo-ndk siguiendo la [guía del motor](docs/motor.md). Reinicia Android Studio si acabas de añadir Cargo al PATH.

En Android Studio, selecciona el módulo **app**, la variante **debug** y la acción **Generate APKs** o **Build APK(s)** del menú **Build**, según la versión del IDE. También puedes ejecutar desde la raíz en Windows

```powershell
.\gradlew.bat :app:assembleDebug
```

En Linux y macOS usa `./gradlew :app:assembleDebug`. Gradle compila Kotlin y llama a Cargo para empaquetar Rust en las cuatro ABI. La APK queda en `app/build/outputs/apk/debug/app-debug.apk`.

Para ejecutar las pruebas de las reglas en la JVM, sin dispositivo, y el análisis de lint usa

```powershell
.\gradlew.bat :app:testDebugUnitTest :app:lintDebug
```

Los informes quedan en `app/build/reports/`. Las pruebas en un emulador o teléfono y el resto de capas del flujo de integración se describen en el [plan de pruebas](docs/pruebas.md).

## Diseño, decisiones y pruebas

| Documento | Contenido |
| --- | --- |
| [Arquitectura C4](docs/arquitectura.md) | Contexto, contenedores, componentes, flujo y límites de confianza. |
| [Requisitos y aceptación](docs/requisitos.md) | Requisitos funcionales (FN) y no funcionales (NFN) con trazabilidad al código. |
| [ADR 0001](docs/adr/0001-inspeccion-local.md) | Inspección local, acceso al inventario y tratamiento de datos incompletos. |
| [ADR 0002](docs/adr/0002-motor.md) | Responsabilidades de Kotlin y Rust y coste del cruce JNI. |
| [ADR 0003](docs/adr/0003-reglas-en-la-jvm.md) | Reglas de interpretación separadas de las lecturas de Android y probadas en la JVM. |
| [ADR 0004](docs/adr/0004-verificacion-por-capas.md) | Capas del flujo de integración, destino JVM 17, lint e informes conservados. |
| [ADR 0005](docs/adr/0005-contrato-de-marcas.md) | Marcas del catálogo compartidas por Rust y Kotlin y cómo añadir una. |
| [ADR 0006](docs/adr/0006-interfaz-sin-androidx.md) | Interfaz con vistas del framework, sin AndroidX en la APK. |
| [ADR 0007](docs/adr/0007-endurecimiento-del-motor.md) | Contención de pánicos en JNI, catálogo con fuentes, cadena de Rust fija y lints del crate. |
| [ADR 0008](docs/adr/0008-nuevas-comprobaciones.md) | Opciones de desarrollador, bloqueo de pantalla, acceso a notificaciones y VPN. |
| [Índice de ADR](docs/adr/README.md) | Lista de decisiones y su estado. |
| [Plan de pruebas](docs/pruebas.md) | Pruebas JVM, pruebas instrumentadas, flujo de integración y matriz de validación en el teléfono. |
| [Motor y rendimiento](docs/motor.md) | Compilación, cadena de Rust fija, catálogo con fuentes, pruebas y benchmark reproducible. |
| [Guía de contribución](CONTRIBUTING.md) | Cómo cambiar una comprobación o el catálogo y aportar evidencia de verificación. |

## Privacidad

El manifiesto declara visibilidad del inventario de paquetes y `ACCESS_NETWORK_STATE`, un permiso normal que permite saber si la red activa es una VPN sin abrir conexiones. La aplicación procesa los datos en memoria, carece de permiso de Internet y prescinde de cuentas, telemetría y almacenamiento del informe. Tampoco necesita convertirse en servicio de accesibilidad ni administrador del teléfono. [Manifiesto](app/src/main/AndroidManifest.xml)

## Catálogo para herramientas internas

El backend de solo lectura exporta el mismo catálogo que usa el clasificador Rust
a JSON versionado. Sirve para consultar y revisar las reglas fuera de Android sin
recibir inventarios. La APK conserva su catálogo integrado y sigue sin permiso de
Internet. [Uso local y límites](docs/backend-catalogo.md).
