# ADR 0008 · Opciones de desarrollador, bloqueo de pantalla, acceso a notificaciones y VPN

**Estado** Pendiente. FN-09 a FN-12 no están implementados en la rama oficial.

**Fuente** Rama `dotcita/qhawak-backend-ci`, commit `be2b984848349b311d76c3e6b21b1d44efad71aa` (introducido en `fefd6b8a33b0e75ef18774cba38b552d9a3edd99`). El contenido siguiente se conserva; solo cambia el estado.

## Contexto

El informe cubría depuración, accesibilidad, administración, control remoto y origen. Quedaban fuera otras vías por las que alguien puede leer o controlar el teléfono:

- Las Opciones de desarrollador habilitan la depuración y otros ajustes avanzados.
- Un teléfono sin bloqueo de pantalla permite instalar o autorizar apps a quien lo tenga en la mano.
- Una app con acceso a notificaciones lee su contenido, incluidos los códigos de verificación.
- Una VPN activa puede observar el tráfico del teléfono.

Cada señal nueva debía cumplir las condiciones del [ADR 0001](0001-inspeccion-local.md): lectura local, sin permiso de Internet, y un ajuste que la persona pueda revisar.

## Decisión

Añadir cuatro comprobaciones. Cada una separa la lectura, en el [inspector](../../app/src/main/java/pe/qapaq/qhawak/Inspector.kt), de la regla, en [Reglas.kt](../../app/src/main/java/pe/qapaq/qhawak/Reglas.kt), como indica el [ADR 0003](0003-reglas-en-la-jvm.md).

| Requisito | Lectura | Regla | Destino |
| --- | --- | --- | --- |
| FN-09 Opciones de desarrollador | `Settings.Global.DEVELOPMENT_SETTINGS_ENABLED` | `opcionesDesarrollador`. Misma regla del cero que la depuración USB: el cero solo es fiable con API < 37. | Opciones de desarrollador |
| FN-10 Bloqueo de pantalla | `KeyguardManager.isDeviceSecure()`, API 23, sin permiso | `bloqueoPantalla`. Falso pide revisión. | Seguridad |
| FN-11 Acceso a notificaciones | `Settings.Secure` `enabled_notification_listeners` | `componentesHabilitados` interpreta la lista. `oyenteNotificaciones` clasifica cada componente con el catálogo. | Acceso a notificaciones |
| FN-12 VPN | `NetworkCapabilities.hasTransport(TRANSPORT_VPN)` sobre `activeNetwork` | `vpn`. Verdadero pide revisión. | VPN |

El informe pasa de cinco a ocho secciones. Opciones de desarrollador es el primer elemento de la sección Depuración.

### Acceso a notificaciones

La clave `enabled_notification_listeners` está anotada `@hide @Readable` en AOSP y no tiene `maxTargetSdk`. Una app con `targetSdk` 35 puede leerla. Desde Android 12 las claves `@hide` sin `@Readable` están restringidas a las apps de terceros. [Settings.java en el espejo de AOSP](https://raw.githubusercontent.com/aosp-mirror/platform_frameworks_base/main/core/java/android/provider/Settings.java) El espejo está archivado desde el 2025-11-12. La lectura puede cambiar en una versión futura. Si falla, la sección queda «Sin verificar» con acceso a la pantalla de Ajustes.

La lista contiene componentes separados por `:`. Se acepta la forma abreviada `paquete/.Clase` y se descartan entradas mal formadas y duplicadas. Los paquetes se clasifican en el mismo lote que el inventario y los servicios de accesibilidad. No hay una segunda llamada JNI.

| Caso | Estado |
| --- | --- |
| Paquete con marca de control remoto | «Revisar» |
| App preinstalada del sistema | Informativo |
| Cualquier otro paquete | «Revisar» |

Una app del catálogo de accesibilidad con acceso a notificaciones también pide revisión. El catálogo de accesibilidad describe servicios de accesibilidad, no oyentes de notificaciones.

### VPN

`ConnectivityManager.getNetworkCapabilities` requiere `ACCESS_NETWORK_STATE`. [ConnectivityManager](https://developer.android.com/reference/android/net/ConnectivityManager) `TRANSPORT_VPN` existe desde API 21. [NetworkCapabilities](https://developer.android.com/reference/android/net/NetworkCapabilities#TRANSPORT_VPN) El código consulta `activeNetwork`, la red por la que sale el tráfico por defecto. No usa `getAllNetworks`, obsoleta desde API 31.

La app no identifica qué app proporciona la VPN. El hallazgo pide comprobarlo en Ajustes → VPN.

### Permiso `ACCESS_NETWORK_STATE`

El [manifiesto](../../app/src/main/AndroidManifest.xml) declara `android.permission.ACCESS_NETWORK_STATE`. Es un permiso de nivel `normal`: Android lo concede al instalar y no pide confirmación. Permite consultar el estado de las redes. No permite abrir conexiones. La app sigue sin `android.permission.INTERNET`.

La comprobación con `aapt2` del flujo de integración busca la cadena exacta `android.permission.INTERNET`. `ACCESS_NETWORK_STATE` no la contiene, de modo que la verificación de NFN-01 sigue siendo válida. [ADR 0004](0004-verificacion-por-capas.md)

## Alternativas consideradas

**Apps con permiso de superposición (`SYSTEM_ALERT_WINDOW`).** Una superposición puede engañar al tocar la pantalla. Saber qué otras apps tienen el permiso concedido requiere consultar app-ops de otros paquetes. Esa consulta requiere permisos reservados al sistema. Descartado.

**Otros app-ops de terceros**, como uso de estadísticas o ubicación en segundo plano. Misma limitación: leer el estado de otra app requiere permisos del sistema.

**Lista externa de stalkerware en estas comprobaciones.** [stalkerware-indicators](https://github.com/AssoEchap/stalkerware-indicators) publica paquetes, certificados y dominios con licencia CC-BY 4.0. Incorporarla exige atribución, revisar cada actualización y decidir qué hacer con indicadores que no son paquetes. Las comprobaciones FN-09 a FN-12 no la necesitan. El catálogo curado adoptó su práctica de documentar la fuente de cada indicador, no sus datos. [ADR 0007](0007-endurecimiento-del-motor.md) Si se incorporan esos datos, la decisión va en un ADR propio con su licencia y su procedimiento de actualización.

**Identificar la app de la VPN.** No se ha verificado una API pública que lo permita sin permisos del sistema. Queda fuera del alcance de esta versión. El hallazgo remite a Ajustes → VPN, donde la persona ve las VPN configuradas.

**Recorrer todas las redes con `getAllNetworks`.** Detectaría una VPN que no sea la red por defecto. La API está obsoleta desde API 31. Se consulta solo la red activa, la que lleva el tráfico por defecto.

## Consecuencias

El informe cubre cuatro vías más de acceso al teléfono, sin permisos sensibles nuevos.

**Riesgo de falso «Correcto» en Opciones de desarrollador.** La documentación actual de `DEVELOPMENT_SETTINGS_ENABLED` y de `ADB_ENABLED` dice «This will always return 0 for all third-party apps». [Settings.Global](https://developer.android.com/reference/android/provider/Settings.Global) No se pudo verificar desde qué versión se aplica. El código trata el cero como fiable solo con API < 37, igual que para ADB. Si una versión anterior a la 37 ya enmascara el valor, el informe mostraría «Correcto» con las opciones activas. La matriz manual incluye el contraste en cada API disponible. Si se confirma el enmascarado en una versión menor, hay que bajar `API_ADB_ENMASCARADO` o separar la constante de FN-09.

Sin red activa, `vpnActiva` devuelve falso y el informe muestra «La red activa no pasa por una VPN». Es correcto en sentido estricto, aunque no haya red.

La lectura de notificaciones depende de una clave interna. Un cambio de AOSP puede dejarla ilegible. El informe lo mostraría como «Sin verificar».

El emulador del flujo de integración no tiene bloqueo ni VPN. La prueba instrumentada exige lecturas concluyentes, pero los casos con bloqueo, VPN y oyentes reales quedan en la matriz manual. [Plan de pruebas](../pruebas.md) · [Requisitos](../requisitos.md) · [Fuentes de Android](../fuentes-android.md)
