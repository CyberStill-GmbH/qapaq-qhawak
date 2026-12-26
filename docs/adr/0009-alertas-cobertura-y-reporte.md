# ADR 0009 · Alertas accionables, cobertura explícita y reporte voluntario

**Estado** Pendiente. Alertas accionables, cobertura y reporte voluntario no están en la rama oficial; el backend no se integra.

**Fuente** Rama `dotcita/qhawak-backend-ci`, commit `be2b984848349b311d76c3e6b21b1d44efad71aa` (introducido en `be2b984848349b311d76c3e6b21b1d44efad71aa`). El contenido siguiente se conserva; solo cambia el estado.

## Contexto

Un resultado correcto solo describe las comprobaciones que pudieron hacerse. Android puede ocultar paquetes y la revisión no analiza binarios APK. Las apps con accesos sensibles, que coinciden con un identificador de control remoto o proceden de otra tienda pueden ser legítimas. Seguridad necesita una señal concreta y reproducible, no el inventario privado del teléfono.

## Decisión

- Separar la **observación**, el **siguiente paso** y la **conclusión**. Las alertas sobre apps muestran lo que Android informó, sugieren una acción manual y explican que la señal no confirma malware. No hay notificaciones en segundo plano ni cambios automáticos de ajustes.
- Mostrar dos recuentos del **inventario visible del perfil actual**: paquetes únicos que devolvió Android y, dentro de esos paquetes, cuántos consultó el motor en el catálogo local. Los servicios pueden mencionar paquetes adicionales sin inflar esos recuentos. Un cero conocido no equivale a un dato ausente. No se estima cuántas apps oculta Android y no se escanean otros perfiles. La comparación por paquete no valida firma ni contenido de la APK.
- Solo una fila de app con estado «Revisar» puede preparar un reporte. Se vuelve a construir con **un identificador de paquete, un motivo fijo y la versión del catálogo embebido**. No se serializa el hallazgo completo. Se excluyen etiqueta libre, componentes, instalador específico, inventario, perfil, identidad y hora. Se indica si no se pudo consultar el catálogo.
- La confirmación tiene dos pasos: vista previa del texto exacto y apertura voluntaria del selector de Android. Qhawak no configura destinatario, no envía por sí mismo, no recibe confirmación de entrega ni persiste el reporte. El usuario elige el canal aprobado por Seguridad. Si comparte, la app elegida puede almacenar o transmitir el texto conforme a sus propias reglas. Antes de una revisión nueva, se descarta la vista previa anterior.
- La versión del catálogo son los primeros 16 caracteres hexadecimales del SHA-256 de `native/src/catalogo.rs` en UTF-8 con saltos LF. Cambiar cualquier byte de la fuente normalizada puede cambiar el identificador, incluso un comentario. El identificador sirve para trazabilidad, no como firma ni como el ETag del servicio. El CI verifica que el valor esté incluido en ambas APK y lo publica en `version-fuente.txt` junto a la exportación.

## Alternativas descartadas

- Serializar el informe completo o remitirlo por defecto a una API: expondría datos de otros paquetes y requeriría controles de identidad, retención y acceso que este diseño no necesita.
- Copiar al portapapeles al abrir la vista previa: dejaría el dato fuera de Qhawak antes de que la persona decida compartirlo.
- Mostrar «Dispositivo seguro» o estimar un porcentaje del total instalado: Android no ofrece un denominador fiable para el alcance completo del teléfono.
- Acoplar el reporte al backend: rompería el requisito de escaneo offline y no es necesario para entregar una señal por un canal corporativo ya autorizado.

## Consecuencias

Se mantienen el análisis offline, la ausencia del permiso de Internet, la decisión humana sobre Ajustes y los informes en memoria. El catálogo se actualiza instalando una APK nueva. La recepción, conservación y seguimiento del reporte quedan fuera de Qhawak. El piloto debe definir el canal corporativo antes de compartir reportes reales.

[Aceptación funcional](../requisitos.md) · [Pruebas](../pruebas.md) · [Documentación oficial del selector de Android](https://developer.android.com/training/sharing/send?hl=es-419)
