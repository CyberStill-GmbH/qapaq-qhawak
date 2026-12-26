# ADR 0001 · Revisión local del perfil de Android

**Estado** Aceptada para la versión 0.1.0. Las rutas de código viven en `android/app` y `nucleo` tras el traslado de carpetas; la decisión de inspección local no cambia.

## Contexto

La persona que usa el teléfono necesita identificar qué autorizó y corregirlo desde Ajustes. El inventario de aplicaciones es sensible. El sistema limita qué paquetes y ajustes puede leer una aplicación ordinaria.

## Decisión

Consultar los servicios Android desde el perfil activo en un hilo de trabajo. Declarar `QUERY_ALL_PACKAGES` para poder detectar instaladores arbitrarios y clasificar el inventario visible. Mantener el informe en memoria. Ante lecturas restringidas, registrar incertidumbre en la comprobación afectada y ofrecer la navegación más específica que admita Android. El usuario decide cualquier modificación.

## Opciones consideradas

Una lista cerrada de paquetes en `<queries>` cubriría productos conocidos de control remoto, pero dejaría fuera aplicaciones arbitrarias instaladas por otras tiendas. Un inventario enviado a un servidor expondría los nombres de las aplicaciones sin aportar datos del sistema adicionales a estas comprobaciones. Adoptamos el procesamiento local y un catálogo versionado con el código.

## Consecuencias

Cada actualización del catálogo requiere distribuir otra versión. La revisión cubre el perfil actual y puede perder señales por restricciones del fabricante o del sistema. Publicar en Google Play exige justificar el uso del permiso amplio y someterlo a revisión. La matriz de aceptación contrasta perfiles con y sin administradores, valores desconocidos y el regreso desde Ajustes. [Visibilidad de paquetes en Android](https://developer.android.com/training/package-visibility/declaring?hl=es-419) · [Límites y política de distribución](../fuentes-android.md) · [Pruebas](../pruebas.md)
