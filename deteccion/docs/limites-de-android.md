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
| Instalador | `getInstallSourceInfo` o `getInstallerPackageName` | Diferencias por versión y si una instalación por ADB puede declarar Play como origen |
| Certificados e historial de firma | Sin verificar | API por versión y rotación |
| Parche de seguridad, root, batería, NFC, icono | Sin verificar | Fuente oficial y fiabilidad de cada una |

Las referencias están en [docs/fuentes-android.md](../../docs/fuentes-android.md).
