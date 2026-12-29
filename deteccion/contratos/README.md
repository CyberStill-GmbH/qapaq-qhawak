# Contratos

`v1/` contiene los esquemas JSON y ejemplos sintéticos. Ningún ejemplo describe una app real.

| Documento | Dirección | Esquema |
| --- | --- | --- |
| `observacion_app` | Recolector → motor | [observacion-app](v1/observacion-app.schema.json) |
| `observacion_dispositivo` | Recolector → motor | [observacion-dispositivo](v1/observacion-dispositivo.schema.json) |
| `casos_respuesta`, `linea_base`, `analisis_guardados`, `marca_paquete` | Motor ↔ su propio almacén | Sin esquema: solo los lee el motor |
| `informe_soc` | Persona → Seguridad. Un solo hallazgo | [informe-soc](v1/informe-soc.schema.json) |
| `solicitud_mdm`, `respuesta_mdm` | App ↔ MDM. **Definidos, sin implementar** | [solicitud](v1/solicitud-mdm.schema.json), [respuesta](v1/respuesta-mdm.schema.json) |
| `informe_revision`, con sus hallazgos | Motor → interfaz | [informe-revision](v1/informe-revision.schema.json) |

Todo documento empieza con `contrato` y `tipo`. El motor rechaza cualquier versión distinta de la 1, campos desconocidos, claves repetidas y datos fuera de límite.

- **Tres estados.** `presente`, `ausente` y `no_comprobable`, este último con `motivo`. Una señal que falta se interpreta como no comprobable.
- **Permisos en tres niveles.** `sms.declarado`, `sms.concedido` y `sms.activo` son independientes. El motor no deduce uno de otro.
- **Señales derivadas.** El motor calcula el origen (`app.instalador_fuera_de_play`, `app.origen_play`, `app.origen_sin_confirmar`, `app.tienda_verificada`), `app.cambio_*` e `identidad.*`. Si el recolector las envía, se rechazan.
- **Origen.** `instalador` es lo que Android registra y puede falsearse. `iniciador` es quien pidió la instalación, desde Android 11. Google Play solo se confirma con él y con `app.iniciador_del_sistema`. Si faltan, el origen queda sin comprobar. Ver [0005](../docs/decisiones/0005-origen-y-tiendas.md).
- **Detalle opcional.** `accesibilidad_servicios` y `nfc_detalle` dicen qué puede hacer cada servicio. Describen la app y ninguna regla los usa. Si faltan, el perfil lo dice.
- **Certificados anteriores.** `certificados_anteriores_sha256`, opcional, son los que autorizaron el cambio de clave según Android. Solo sirven para no olvidar quién instaló la app.
- **Cómo se ve.** `nombre_en_lanzador` e `icono`, opcionales. Solo sirven para comparar con apps protegidas, y hoy no hay ninguna.
- **Fechas.** `instalada`, `actualizada` y `habilitada`, opcionales. Sin ellas no se ordena nada en el tiempo ni se guarda el análisis del archivo.
- **Etiqueta.** Es texto elegido por la app observada. El recolector la recorta a 200 caracteres y la interfaz la sanea antes de mostrarla.
- **Un error no es un resultado limpio.** Si el motor rechaza una observación, la interfaz debe mostrar esa app como no comprobada.

## Leer el informe

| `veredicto` | Significado |
| --- | --- |
| `con_hallazgos` | Se cumple al menos una regla |
| `incompleto` | Ninguna se cumple, pero alguna no pudo comprobarse |
| `con_exclusiones` | Una regla se cumple o podría cumplirse, y una exclusión comprobada la descarta |
| `sin_reglas` | No hay reglas para ese ámbito: no se comprobó nada. En publicación ocurre siempre con el dispositivo |
| `sin_coincidencias` | Ninguna regla coincide con lo comprobado. No equivale a seguro |

`guia` combina los hallazgos y las reglas sin comprobar, para que un dato que falta no lleve a un consejo menos prudente. Si es más prudente que la guía de los hallazgos, viene de una regla sin comprobar: es una precaución, no una alerta. `guia_pasos` son sus pasos, en el orden en que deben mostrarse.

`incompleta` indica que quedó algo sin comprobar en alguna app, aunque haya hallazgos. Lo que falta del teléfono consta en `estado_del_telefono`, que no aparece si no llegó ninguna observación suya. Cada resultado lo repite en `incompleto`, y `reglas_sin_comprobar` nombra las señales que faltaron. Un hallazgo `experimental` solo aparece en laboratorio. Uno `rebajado` viene de una tienda verificada.

`paquete`, si existe, dice qué reglas se usaron y si están al día. Unas reglas vencidas siguen sirviendo, pero hay que decirlo.

`detecciones_sin_activar` nombra las reglas que la versión publicada todavía no aplica. Que no haya hallazgos de ese tipo no significa que se haya comprobado. En laboratorio solo están las reglas `inactiva`, a las que les falta algo.

`cambios` enumera las diferencias con la línea base aunque ninguna regla las use, y `cambios_sin_comprobar`, las que quedan en duda.

`perfil` dice qué puede hacer cada app, en tres niveles: declarado, concedido y activo. **Describe, no acusa:** una app legítima también lo tiene, y la interfaz no debe mostrarlo como un aviso. La `descripcion` de una capacidad solo se muestra si algún nivel está `presente`. En `perfil` y `analisis` los motivos viajan como código, sin explicación: ante uno desconocido, la interfaz dice «no se pudo comprobar».

`respaldo` dice qué sostiene cada explicación de los hallazgos y a cuánto llegaría su confianza si se comprobara lo que falta. No cambia la gravedad ni la guía. **Es una posibilidad, no una conclusión.** Puede tener más confianza que la regla; junto al hallazgo se muestra la de la regla.

`relaciones` solo aparece si hay algo unido a un hallazgo. `por_revisar` son apps que conviene mirar, **no hallazgos**. Las fechas son del día en que se vio, no del día en que se instaló. Si `recortado` es verdadero, la interfaz debe decir que no cupo todo.

`historias` reúne avisos que cuentan una misma historia. **No añade hallazgos:** todos siguen en `apps`. Falta si no hay cadenas activas, como en publicación. Los pasos del grupo valen para todos sus miembros; los de `guia_pasos`, solo para el suyo. `sin_hallazgos` nombra a quien instaló a otra app y no es una acusación.

`archivo` dice si se abrió el archivo de la app y qué día. `icono_retirado`, que antes tenía icono: es un dato, no un aviso.

## Cambios

**La v1 queda congelada desde su primer consumidor.** Hasta entonces se admiten campos y señales de entrada nuevos si son opcionales. Después, todo cambio incompatible crea una versión nueva, y un campo de entrada nuevo lo es: el motor rechaza los que no conoce. El informe puede incorporar señales derivadas y motivos nuevos dentro de la v1, porque cada uno viaja con su descripción.

Las pruebas comprueban que el código y los esquemas aceptan y rechazan lo mismo. Solo el motor detecta señales repetidas con distinto estado y fechas que no existen.

[`informe.json`](v1/ejemplos/validos/informe.json) lo genera `qhawak-lab` con las reglas sintéticas, y una prueba exige que sea idéntico byte a byte.
