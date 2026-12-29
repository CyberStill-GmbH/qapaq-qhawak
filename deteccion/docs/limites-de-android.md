# Qué se puede leer en Android

Lo que hace [`recolector-android`](../recolector-android). «Emulador» significa comprobado en el CI con emuladores de API 26 a 37 y una [app sintética](../recolector-android/app-sintetica). «AOSP» significa leído en el código público. **Nada se ha comprobado en un teléfono**, y los fabricantes pueden cambiarlo.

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
| Qué puede hacer cada servicio de accesibilidad, declarado | Metadatos del servicio, en el archivo de la app | La lista de servicios instalados no sirve: refleja también lo que la app cambia en marcha | Emulador |
| Lo mismo, en marcha | `getEnabledAccessibilityServiceList` | Entre dos revisiones no se ve. En Android 8 a 13, nada si el servicio no declara su tipo de respuesta | Emulador |
| Accesibilidad tras reinstalar una app | `enabled_accessibility_services` | Android puede retirarla si relee los servicios mientras reemplaza la app. Sale `ausente` hasta que la persona la vuelva a dar | [AOSP 16](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/android16-release/services/accessibility/java/com/android/server/accessibility/AccessibilityManagerService.java). Visto una vez en el emulador, sin guardar el ajuste |
| Certificados anteriores | `SigningInfo.getSigningCertificateHistory`, desde API 28 | Solo constan si la clave anterior autorizó el cambio | AOSP |
| Para qué emula tarjetas | Metadatos del servicio NFC | Lo declara la app y nadie lo comprueba. Los grupos que la app registra en marcha no se ven | AOSP |
| App elegida para pagar | `nfc_payment_default_component` | Desde Android 15 manda el papel de billetera: `no_comprobable` | AOSP |

**La lista pública de accesibilidad no basta.** En Android 8 a 13 omite los servicios que no declaran su tipo de respuesta: [Android 13](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/android13-release/services/accessibility/java/com/android/server/accessibility/AccessibilityManagerService.java) los filtra y [Android 14](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/android14-release/services/accessibility/java/com/android/server/accessibility/AccessibilityManagerService.java) ya no. Una app espía podría esconderse así de quien solo mire esa lista. Por eso se cruza con Ajustes.

**El ADR 0008 daba la superposición por ilegible.** Es cierto hasta Android 10. Desde Android 11, el emulador devuelve el valor concedido, denegado y por defecto. Ninguna regla lo usa todavía.

## Android 17

Se prueba en emulador con la imagen `android-37.0`, **con la interfaz del sistema apagada**: encendida, hace caer en bucle el sistema gráfico de esa imagen (`surfaceflinger`, `hasReadColorBufferDma`). El recolector no usa esa interfaz, pero falta probarlo en un teléfono.

## Lista de apps

- **Puede llegar cortada.** Si la ficha de una app no cabe en la respuesta, Android 8 a 13 entrega solo una parte sin avisar, y desde Android 14 falla entera. El recolector la cruza con los paquetes de cada identificador de usuario. Si falta alguna app en la primera, revisa la suma de ambas y no da el inventario por completo.
- **Android no describe las bibliotecas compartidas.** Solo salen en la segunda lista, y `Resumen.sinFicha` las cuenta. Desde Android 13 una app con servicios puede declararse biblioteca (`sdk-library`). Por eso se revisa si aparece en alguna lista de accesos, tiene un componente conocido o un permiso sensible. Una que no muestre nada de eso queda solo en la cuenta. Las que sí se observan, sin que por ellas el inventario deje de ser completo. Las apps ocultas por la administración deberían comportarse igual, sin comprobar.
- **Hay nombres que las herramientas de Android rechazan y el teléfono instala**, como `a..b`. El contrato los admite. Si aun así apareciera uno que no se puede enviar, `Resumen.sinDescribir` lo cuenta.
- **Los permisos de un usuario compartido** (`sharedUserId`) son de todas sus apps. Se atribuyen a cada una. Comprobado en emulador con dos apps: la segunda no pide los SMS y los tiene.

- **Una etiqueta enorme no detiene la revisión.** Se recorta a 200 caracteres o, si no cabe en memoria, queda sin leer. En el emulador de Android 10 hizo caer al propio Android al instalarla. Desde Android 15 se rechaza. La repetición con `etiquetas = false` termina en todas las versiones.
- **Android 12 y 12L (API 31 y 32) se comportan como Android 13** en el origen y en la accesibilidad. La versión mínima del proyecto es la 8 (API 26) y también se prueba. La API 27 usa la imagen sin servicios de Google, la única de 64 bits que hay.

## Origen

| Señal | De dónde sale | Límite | Comprobado |
| --- | --- | --- | --- |
| Instalador | `getInstallSourceInfo` desde API 30, antes `getInstallerPackageName` | ADB puede falsearlo. Si se desinstala, queda `ausente` | Emulador |
| Iniciador | `getInstallSourceInfo`, desde API 30 | **En Android 11 a 13 el sistema no lo guarda para lo instalado por ADB.** Tampoco lo da si el iniciador se desinstaló. En ambos casos es `no_comprobable`. Desde Android 14 es `com.android.shell` | Emulador y AOSP |
| Certificados del iniciador | `initiatingPackageSigningInfo` | El sistema no los da para `com.android.shell` | Emulador. Sin comprobar con Google Play ni con una tienda |
| `app.iniciador_del_sistema`, `app.app_del_sistema` | `FLAG_SYSTEM`, que fija el sistema | Google [advierte](https://developer.android.com/reference/android/content/pm/ApplicationInfo) que no se use para decisiones de seguridad. Una app instalada por la persona no puede ponérselo sin root | Emulador |
| `app.gestionada_por_mdm` | Si hay dueño del dispositivo o del perfil | Con dueño, siempre `no_comprobable`: ADB puede nombrar dueña a cualquier app y Android no dice si la administración es de una empresa | Emulador |

## Otros rasgos

| Señal | De dónde sale | Límite |
| --- | --- | --- |
| Primera instalación y última actualización | `firstInstallTime` y `lastUpdateTime` | Usan el reloj del teléfono, que la persona u otra app con permiso puede mover. Sirven para ordenar hechos, nunca para descartar un hallazgo |
| Desactivada en Ajustes | `ApplicationInfo.enabled` | Sin ella no se distingue un icono retirado por la app de uno que quitó la persona |
| Certificados | `GET_SIGNING_CERTIFICATES` desde API 28, antes `GET_SIGNATURES` | Solo los vigentes. El historial de rotación no se usa |
| `app.sin_icono_visible` | Actividades con la categoría del menú de apps | Las desactivadas no cuentan como icono |
| `app.emula_tarjeta_nfc` | Servicio con el permiso `BIND_NFC_SERVICE` | |
| `app.servicio_en_primer_plano` | Permiso `FOREGROUND_SERVICE` | Las apps para Android 8 no lo necesitan: `no_comprobable` |
| `app.exenta_de_bateria` | `PowerManager` | Los ahorros propios de cada fabricante no se ven |

## Teléfono

| Señal | Límite | Comprobado |
| --- | --- | --- |
| Depuración USB y opciones de desarrollador | **Android 17 puede responder cero a las apps aunque estén activadas** ([AOSP](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/android17-release/core/java/android/provider/Settings.java)). Desde esa versión un cero es `no_comprobable`. En el emulador de API 37 el valor activado sí se lee | Emulador. El cero de Android 17, solo AOSP |
| Depuración inalámbrica | Clave interna, desde API 30. Se aplica la misma cautela desde Android 17 | Emulador |
| Bloqueo de pantalla | | Emulador, sin PIN |
| VPN en la red activa | Necesita `ACCESS_NETWORK_STATE`. Sin él, `permiso_faltante` | Emulador, sin VPN |
| Root | Solo indicios. **Nunca responde «ausente»**, porque el root actual se oculta. Desde Android 12 no ve ni el `su` del propio emulador | Emulador |

## Lo que Qhawak ve de sí misma

| Aviso | De dónde sale | Límite | Comprobado |
| --- | --- | --- | --- |
| Firma distinta | Sus certificados, contra la huella oficial | **Hoy siempre sin comprobar:** no existe la clave de publicación. Quien altere la app también puede quitar el aviso | Documentación |
| Depuración | `FLAG_DEBUGGABLE` y `Debug.isDebuggerConnected` | Con root se puede falsear. Un depurador nativo puede no verse | Documentación |
| Accesibilidad ajena | Servicios en marcha y Ajustes | No dice si la app la usa contra Qhawak. Aparece también un lector de pantalla | Las mismas lecturas, en emulador |
| Ventana tapada | Marcas del toque. En parte, desde Android 10 | No ve las ventanas de una app con accesibilidad, ni una pulsación hecha con ella | Documentación y código de Android 14 |

## Estado del teléfono

| Dato | De dónde sale | Límite | Comprobado |
| --- | --- | --- | --- |
| Certificado raíz añadido | Almacén `AndroidCAStore`: los añadidos empiezan por `user:` | Solo este perfil. Con otro, no encontrar ninguno queda sin comprobar | Código de AOSP y emulador |
| Administración | Hay dueño del dispositivo o del perfil | Lo mismo. No dice si es de una empresa | Emulador |
| Parche | `Build.VERSION.SECURITY_PATCH` y la fecha del teléfono | La declara el fabricante. Un reloj atrasado puede esconder que es antiguo | Documentación |

## Cómo se ve una app

| Dato | De dónde sale | Límite | Comprobado |
| --- | --- | --- | --- |
| Nombre e icono del lanzador | Su primera actividad con `CATEGORY_LAUNCHER` | Se lee el de la actividad, como el lanzador, no el de su filtro. Puede tener varias. El fabricante puede cambiar forma y color. Solo se lee si se pide | Emulador |

## Retirar una app

Fuentes en [S10](../specs/S10-remediacion/spec.md#límites-de-android) y [S11](../specs/S11-comprobacion-posterior/spec.md#límites-de-android).

| Hecho | Consecuencia |
| --- | --- |
| Ninguna app corriente puede quitar accesos ni desinstalar otra sin que la persona lo confirme | Qhawak solo abre la pantalla |
| No hay acción pública para la lista de administradores | Se abre la de AOSP por su nombre. Si el fabricante la quitó, se explica por escrito |
| Desde Android 15 una app puede quedar archivada y no sale en la lista | Se pregunta por ella aparte |
| Desde Android 10, una app puede pedir que al desinstalarla se ofrezca conservar sus datos | No se mira. *Sin comprobar* |
| Si una app pide a Android que instale otra, consta Android | Se avisa de que pudo pasar. No se puede saber |

## Lo que no se ve

- Otros perfiles: trabajo, espacio privado, usuarios y apps clonadas.
- Apps ocultas por la administración corporativa.
- Todas las apps, si falta `QUERY_ALL_PACKAGES` desde Android 11. El resumen lo indica y el motor no borra nada de la línea base.

Las referencias del repositorio están en [docs/fuentes-android.md](../../docs/fuentes-android.md).
