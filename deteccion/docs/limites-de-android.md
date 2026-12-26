# Qué se puede leer en Android

**Planeado para la fase C.** Aún no hay recolector y nada de esta tabla se ha comprobado en un dispositivo desde este motor. Resume lo documentado en el repositorio y lo que falta verificar con la documentación oficial por versión.

| Señal | Punto de partida | Por verificar |
| --- | --- | --- |
| Depuración USB y opciones de desarrollador | ADR 0008 y `docs/fuentes-android.md`: con API 37 o superior el cero no es fiable. La documentación del SDK dice que siempre es cero para apps de terceros, sin indicar desde cuándo | Desde qué versión se enmascara. Hasta entonces, un cero dudoso es `no_comprobable` |
| Depuración inalámbrica | Clave interna `adb_wifi_enabled`, API 30 o superior | Lectura por fabricante |
| `superposicion.concedido` | ADR 0008 concluye que requiere permisos del sistema | Confirmarlo por versión. Mientras tanto: declarada legible, concedida `no_comprobable` |
| `accesibilidad.activo` | `AccessibilityManager` | Servicios que Android filtre |
| `notificaciones.activo` | `enabled_notification_listeners` | Continuidad en versiones nuevas |
| `administrador.activo` | `DevicePolicyManager.getActiveAdmins()` | Otros perfiles |
| Instalador | `getInstallSourceInfo().installingPackageName` desde API 30; antes, `getInstallerPackageName`. `adb install -i` puede falsearlo | Diferencias por fabricante |
| Iniciador y su certificado | `initiatingPackageName` e `initiatingPackageSigningInfo`, desde API 30. Los fija el sistema. Antes de API 30: `no_comprobable` con `version_android` | Que ningún fabricante lo altere |
| Instalador o iniciador nulo | No prueba que la app venga de fuera: también ocurre si el otro paquete no es visible o se desinstaló | Qué declarar en `<queries>` para ver Play y las tiendas |
| `app.app_del_sistema`, `app.iniciador_del_sistema` | `ApplicationInfo.FLAG_SYSTEM`. Google [advierte](https://developer.android.com/reference/android/content/pm/ApplicationInfo) que no se use para decisiones de seguridad | Si conviene exigir además el certificado de la plataforma |
| `app.gestionada_por_mdm` | Sin verificar. Debe salir del propietario del dispositivo o del perfil, no del nombre | API disponible para una app corriente |
| Certificados e historial de firma | Sin verificar | API por versión y rotación |
| Parche de seguridad, root, batería, NFC, icono | Sin verificar | Fuente oficial y fiabilidad de cada una |

Las referencias están en [docs/fuentes-android.md](../../docs/fuentes-android.md).
