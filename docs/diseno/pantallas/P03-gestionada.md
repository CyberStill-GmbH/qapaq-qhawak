# P03 · Versión gestionada

Solo la variante `gestionada`. Las diferencias con el prompt y la imagen están en [desviaciones.md](../desviaciones.md).

## Propósito

Antes de usar la app, la persona lee que esta versión está preparada para la organización y qué campos se enviarán cuando exista la vinculación.

## Captura y referencia

| Recurso | Ruta |
| --- | --- |
| Imagen de la ficha | `docs/diseno/referencia/pantallas/03-bienvenida-gestionada.png` |
| Capturas Paparazzi | `android/funcionalidades/bienvenida/src/test/snapshots/images/` |

## Comportamiento

La lista sale de `CamposEnvioOrganizacion`, el mismo contrato que usará P12:

- Resultados de análisis (hallazgos)
- Estado de riesgos y configuración
- Información básica del dispositivo (modelo, versión de Android, ID)

Hoy no hay adaptador de envío, así que la pantalla dice que todavía no se envía nada. No se envía nada antes de esta pantalla.

«Continuar» guarda la versión del aviso (`1`) y la fecha, y marca la bienvenida como vista. Si el guardado falla, no avanza. P04 Inicio de sesión queda para después: al guardar, se abre Inicio. Atrás o deslizar a la derecha vuelve a P02.
