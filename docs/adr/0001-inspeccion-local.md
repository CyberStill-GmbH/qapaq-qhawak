# ADR 0001 · Revisión local del perfil de Android

**Estado** Aceptada. Actualizada en la fase 2.

## Contexto

La persona que usa el teléfono necesita identificar qué autorizó y corregirlo desde Ajustes. El inventario de aplicaciones es sensible. El sistema limita qué paquetes y ajustes puede leer una aplicación ordinaria. Las pantallas de apps y accesos necesitan ver el inventario completo, no solo un catálogo cerrado.

## Decisión

Consultar los servicios Android desde el perfil activo fuera del hilo principal. Declarar `QUERY_ALL_PACKAGES` para detectar instaladores arbitrarios y clasificar el inventario visible. El inventario completo de apps **nunca sale del teléfono**. En la variante gestionada, cuando exista el canal, solo se enviarán los hallazgos y los campos declarados en P03/P12.

Ante lecturas restringidas, registrar incertidumbre y mostrar «No comprobable» o «Revisión incompleta». Nunca presentar un fallo como cero ni como seguro. El usuario decide cualquier modificación.

Qhawak no se marca a sí misma como origen desconocido si coinciden su paquete y el certificado de firma.

## Opciones consideradas

Una lista cerrada de paquetes en `<queries>` cubriría productos conocidos de control remoto, pero dejaría fuera aplicaciones arbitrarias. Un inventario enviado a un servidor expondría los nombres de las aplicaciones. Se mantiene el procesamiento local.

## Consecuencias

Publicar en Google Play exigiría justificar el permiso amplio. Esta etapa distribuye APK de prueba fuera de Play, con SHA-256 publicado. Las claves de firma no van al repositorio. [Visibilidad de paquetes](https://developer.android.com/training/package-visibility/declaring?hl=es-419) · [Límites](../fuentes-android.md)
