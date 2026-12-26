# Contratos

`v1/` contiene los esquemas JSON y ejemplos sintéticos. Ningún ejemplo describe una app real.

| Documento | Dirección | Esquema |
| --- | --- | --- |
| `observacion_app` | Recolector → motor | [observacion-app](v1/observacion-app.schema.json) |
| `observacion_dispositivo` | Recolector → motor | [observacion-dispositivo](v1/observacion-dispositivo.schema.json) |
| `informe_revision`, con sus hallazgos | Motor → interfaz | [informe-revision](v1/informe-revision.schema.json) |

Todo documento empieza con `contrato` y `tipo`. El motor rechaza cualquier versión distinta de la 1, campos desconocidos, claves repetidas y datos fuera de límite.

- **Tres estados.** `presente`, `ausente` y `no_comprobable`, este último con `motivo`. Una señal que falta se interpreta como no comprobable.
- **Permisos en tres niveles.** `sms.declarado`, `sms.concedido` y `sms.activo` son independientes. El motor no deduce uno de otro.
- **Señales derivadas.** El motor calcula `app.instalador_fuera_de_play` y `app.cambio_*`. Si el recolector las envía, se rechazan.
- **Etiqueta.** Es texto elegido por la app observada. El recolector la recorta a 200 caracteres y la interfaz la sanea antes de mostrarla.
- **Un error no es un resultado limpio.** Si el motor rechaza una observación, la interfaz debe mostrar esa app como no comprobada.

## Leer el informe

| `veredicto` | Significado |
| --- | --- |
| `con_hallazgos` | Se cumple al menos una regla |
| `incompleto` | Ninguna se cumple, pero alguna no pudo comprobarse |
| `con_exclusiones` | Una regla se cumple o podría cumplirse, y una exclusión comprobada la descarta |
| `sin_reglas` | No hay reglas para ese ámbito: no se comprobó nada. Es el resultado de hoy |
| `sin_coincidencias` | Ninguna regla coincide con lo comprobado. No equivale a seguro |

`guia` combina los hallazgos y las reglas sin comprobar, para que un dato que falta no lleve a un consejo menos prudente. Si es más prudente que la guía de los hallazgos, viene de una regla sin comprobar: es una precaución, no una alerta. `cambios` enumera las diferencias con la línea base aunque ninguna regla las use, y `cambios_sin_comprobar`, las que quedan en duda.

## Cambios

Un campo o señal de entrada nuevo exige una versión nueva. El informe puede incorporar señales derivadas y motivos nuevos dentro de la v1, porque cada uno viaja con su descripción.

Las pruebas comprueban que el código y los esquemas aceptan y rechazan lo mismo. Solo el motor detecta señales repetidas con distinto estado y fechas que no existen.

[`informe.json`](v1/ejemplos/validos/informe.json) lo genera `qhawak-lab` con las reglas sintéticas, y una prueba exige que sea idéntico byte a byte.
