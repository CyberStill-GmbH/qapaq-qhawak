# P02 · Bienvenida

Ficha del código actual. Las diferencias con el prompt y la imagen están en [desviaciones.md](../desviaciones.md).

## Propósito

La primera vez, la persona lee qué revisa la app, qué no puede ver y qué ocurre con sus datos. «Continuar» avanza. No se piden permisos.

## Captura y referencia

| Recurso | Ruta |
| --- | --- |
| Imagen de la ficha | `docs/diseno/referencia/pantallas/02-bienvenida-1.png` |
| Capturas Paparazzi | `android/funcionalidades/bienvenida/src/test/snapshots/images/` |

## Comportamiento

En `personal` hay una sola página, sin indicador. «Continuar» guarda `bienvenida_vista` y abre Inicio. Si el guardado falla, no avanza.

En `gestionada` el texto de «Tus datos» dice que algunos resultados se enviarán cuando exista la vinculación, y que esta versión todavía no envía nada. «Continuar» abre P03. El indicador muestra la primera de tres páginas.

Deslizar a la izquierda también avanza. Una vez completada, la bienvenida no reaparece. Atrás no vuelve a ella.
