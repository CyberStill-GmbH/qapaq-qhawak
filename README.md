# Qapaq Qhawak

Aplicación Android para revisar quién tiene acceso especial al teléfono y qué aplicaciones conviene comprobar. El informe se genera en el dispositivo, en español y para el perfil actual. Los elementos que requieren revisión identifican el paquete o ajuste observado y permiten abrir Ajustes.

## Cómo interpretar el informe

| Comprobación | Qué verás |
| --- | --- |
| Depuración USB e inalámbrica | Rojo si el sistema informa que está activada, verde si informa que está desactivada y la lectura es fiable. Si Android oculta el valor, la app ofrece comprobarlo en Opciones de desarrollador. |
| Accesibilidad | Servicios habilitados, nombre del componente y aviso para los paquetes fuera del catálogo local. |
| Administración | Administradores activos en el perfil y acceso a Seguridad para reconocerlos. |
| Control remoto | Coincidencias exactas con paquetes de AnyDesk, TeamViewer, AirDroid y RustDesk. Una herramienta de soporte puede estar instalada con tu autorización. |
| Procedencia | Apps de usuario cuyo instalador registrado difiere de Google Play y apps cuyo origen Android deja sin identificar. Incluye la propia APK. |

Los cambios se hacen en Ajustes. Al volver, la app consulta de nuevo el teléfono. El informe es una revisión básica. Un programa malicioso avanzado, una variante con otro identificador o una aplicación de otro perfil pueden pasar inadvertidos. La procedencia indica el instalador registrado y una coincidencia con el catálogo identifica un nombre de paquete. Ninguna de las dos comprueba la firma del editor. [Alcance por versión y fuentes](docs/fuentes-android.md)

## Obtener e instalar la APK de prueba

1. Abre una ejecución correcta de **Verificación Android** en [GitHub Actions](https://github.com/CyberStill-GmbH/qapaq-qhawak/actions/workflows/android.yml). Descarga el artefacto **qapaq-qhawak-android** y extrae la APK y su archivo `SHA256SUMS`.
2. Desde la carpeta extraída, ejecuta `Get-FileHash .\qapaq-qhawak-personal-debug.apk -Algorithm SHA256` en PowerShell y compara el resultado con `SHA256SUMS`. En Linux, `sha256sum -c SHA256SUMS` hace la comparación. La variante gestionada de depuración está en `qapaq-qhawak-gestionada-debug.apk`.
3. Abre la APK en un dispositivo con Android 8.0 o posterior. Si Android solicita autorización a la aplicación que abre el archivo, concédela para esta instalación. Después, entra en **Ajustes → Aplicaciones → Acceso especial → Instalar aplicaciones desconocidas**, elige esa aplicación y desactiva **Permitir desde esta fuente**. El nombre de la pantalla puede variar según el fabricante.

El artefacto de CI usa una clave de depuración temporal. Una compilación posterior puede tener otra firma y requerir desinstalar la copia de prueba anterior. Para distribución estable, genera una variante de publicación con una clave de firma custodiada y revisa la política de visibilidad de paquetes de Google Play. [Firma de aplicaciones](https://developer.android.com/studio/publish/app-signing) · [Política de Google Play](https://support.google.com/googleplay/android-developer/answer/10158779?hl=es)

## Compilar desde el código

Abre esta carpeta en Android Studio con JDK 17. Instala la plataforma Android SDK 35 y el NDK 28.2.13676358 desde SDK Manager. Instala Rust, los cuatro destinos Android y cargo-ndk siguiendo la [guía del motor](docs/motor.md). Reinicia Android Studio si acabas de añadir Cargo al PATH.

En Android Studio, selecciona el módulo **app**, la variante **debug** y la acción **Generate APKs** o **Build APK(s)** del menú **Build**, según la versión del IDE. También puedes ejecutar desde la raíz en Windows

```powershell
.\gradlew.bat :android:app:assemblePersonalDebug :android:app:assembleGestionadaDebug
```

En Linux y macOS usa `./gradlew :android:app:assemblePersonalDebug :android:app:assembleGestionadaDebug`. Gradle compila Kotlin y llama a Cargo para empaquetar Rust en las cuatro ABI. Las APK quedan en `android/app/build/outputs/apk/personal/debug/` y `android/app/build/outputs/apk/gestionada/debug/`.

## Diseño, decisiones y pruebas

| Documento | Contenido |
| --- | --- |
| [Índice de documentación](docs/README.md) | Diseño, arquitectura, requisitos y pruebas de la fase 2. |
| [Arquitectura C4](docs/arquitectura/contexto-y-contenedores.md) | Contexto y contenedores de la app 0.2.0. |
| [Requisitos y aceptación](docs/requisitos.md) | Requisitos funcionales (FN) y no funcionales (NFN) con trazabilidad al código. |
| [ADR 0001](docs/adr/0001-inspeccion-local.md) | Inspección local, acceso al inventario y tratamiento de datos incompletos. |
| [ADR 0010](docs/arquitectura/decisiones/0010-uniffi.md) | Puente UniFFI. |
| [Plan de pruebas](docs/pruebas.md) | Pruebas instrumentadas y matriz de validación en el teléfono. |
| [Motor y rendimiento](docs/motor.md) | Compilación, pruebas de catálogo y benchmark reproducible. |
| [Guía de contribución](CONTRIBUTING.md) | Cómo cambiar una comprobación o el catálogo y aportar evidencia de verificación. |

## Privacidad

El manifiesto declara visibilidad del inventario de paquetes. El inventario completo no sale del teléfono. La variante `personal` no declara `INTERNET`. La última revisión se guarda en el dispositivo para sobrevivir a la rotación y al cierre del proceso; `allowBackup=false` y las reglas de extracción excluyen copias entre dispositivos. No hay telemetría. La app no se convierte en servicio de accesibilidad ni administrador del teléfono. [Manifiesto](android/app/src/main/AndroidManifest.xml) · [ADR 0011](docs/arquitectura/decisiones/0011-persistencia-local.md)
