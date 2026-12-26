# Qué se puede leer en Android

Lo que hace [`recolector-android`](../recolector-android). «Emulador» significa comprobado en el CI con emuladores de API 26, 28, 29, 30, 33, 35 y 36 y una [app sintética](../recolector-android/app-sintetica). «AOSP» significa leído en el código público. **Nada se ha comprobado en un teléfono**, y los fabricantes pueden cambiarlo.

## Accesos

| Señal | De dónde sale | Límite | Comprobado |
| --- | --- | --- | --- |
| `*.declarado` | Permisos y componentes del manifiesto, también los desactivados | Un manifiesto que no quepa en la respuesta queda `no_comprobable` | Emulador |
| `accesibilidad.concedido` y `activo` | `enabled_accessibility_services` y `AccessibilityManager` | Android enlaza lo que está autorizado, así que ambos valen lo mismo | Emulador |
| `notificaciones.concedido` y `activo` | `enabled_notification_listeners` | Igual que la anterior | Emulador |
| `administrador.concedido` y `activo` | `DevicePolicyManager.getActiveAdmins()` | Solo el perfil actual | Emulador |
| `superposicion`, `instalar_apps` y `uso_de_apps`, `concedido` | `AppOpsManager` | Hasta Android 10, `no_comprobable`: consultar otra app exige un permiso del sistema | Superposición, emulador. Las otras dos, AOSP |
| SMS, ubicación, micrófono, cámara, llamadas y contactos, `concedido` | `PackageManager.checkPermission` | Dice si puede usarlo, no si lo usa | SMS y contactos, emulador |
| `vpn.concedido` | Ninguna fuente para una app corriente | `no_comprobable` si la app declara una VPN | |
| `activo` de los accesos sin lista propia | Ninguna fuente | `ausente` solo si no está concedido | Emulador |

**La lista pública de accesibilidad no basta.** En Android 8 a 13 omite los servicios que no declaran su tipo de respuesta: [Android 13](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/android13-release/services/accessibility/java/com/android/server/accessibility/AccessibilityManagerService.java) los filtra y [Android 14](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/android14-release/services/accessibility/java/com/android/server/accessibility/AccessibilityManagerService.java) ya no. Una app espía podría esconderse así de quien solo mire esa lista. Por eso se cruza con Ajustes.

**El ADR 0008 daba la superposición por ilegible.** Es cierto hasta Android 10. Desde Android 11, el emulador devuelve el valor concedido, denegado y por defecto. Ninguna regla lo usa todavía.

## Origen

| Señal | De dónde sale | Límite | Comprobado |
| --- | --- | --- | --- |
| Instalador | `getInstallSourceInfo` desde API 30, antes `getInstallerPackageName` | ADB puede falsearlo | Emulador |
| Iniciador | `getInstallSourceInfo`, desde API 30 | **En Android 11 a 13 el sistema no lo guarda para lo instalado por ADB**, y el origen queda sin comprobar. Desde Android 14 es `com.android.shell` | Emulador y AOSP |
| Certificados del iniciador | `initiatingPackageSigningInfo` | El sistema no los da para `com.android.shell` | Emulador. Sin comprobar con Google Play ni con una tienda |
| `app.iniciador_del_sistema`, `app.app_del_sistema` | `FLAG_SYSTEM`, que fija el sistema | Google [advierte](https://developer.android.com/reference/android/content/pm/ApplicationInfo) que no se use para decisiones de seguridad. Una app instalada por la persona no puede ponérselo sin root | Emulador |
| `app.gestionada_por_mdm` | Dueño del dispositivo o del perfil, y lo que él instaló según el iniciador | Si hay un dueño y la app llegó por otra vía, `no_comprobable`: la administración también instala por Google Play | Emulador |

## Otros rasgos

| Señal | De dónde sale | Límite |
| --- | --- | --- |
| Certificados | `GET_SIGNING_CERTIFICATES` desde API 28, antes `GET_SIGNATURES` | Solo los vigentes. El historial de rotación no se usa |
| `app.sin_icono_visible` | Actividades con la categoría del menú de apps | Las desactivadas no cuentan como icono |
| `app.emula_tarjeta_nfc` | Servicio con el permiso `BIND_NFC_SERVICE` | |
| `app.servicio_en_primer_plano` | Permiso `FOREGROUND_SERVICE` | Las apps para Android 8 no lo necesitan: `no_comprobable` |
| `app.exenta_de_bateria` | `PowerManager` | Los ahorros propios de cada fabricante no se ven |

## Teléfono

| Señal | Límite | Comprobado |
| --- | --- | --- |
| Depuración USB y opciones de desarrollador | **Desde Android 17 el sistema responde siempre cero** a las apps ([AOSP](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/android17-release/core/java/android/provider/Settings.java)). Ese cero es `no_comprobable` | Emulador hasta API 36. Android 17, AOSP |
| Depuración inalámbrica | Clave interna, desde API 30. Se aplica la misma cautela desde Android 17 | Emulador |
| Bloqueo de pantalla | | Emulador, sin PIN |
| VPN en la red activa | Necesita `ACCESS_NETWORK_STATE`. Sin él, `permiso_faltante` | Emulador, sin VPN |
| Root | Solo indicios. **Nunca responde «ausente»**, porque el root actual se oculta | Emulador |

## Lo que no se ve

- Otros perfiles: trabajo, espacio privado, usuarios y apps clonadas.
- Apps ocultas por la administración corporativa.
- Todas las apps, si falta `QUERY_ALL_PACKAGES` desde Android 11. El resumen lo indica y el motor no borra nada de la línea base.

Las referencias del repositorio están en [docs/fuentes-android.md](../../docs/fuentes-android.md).
