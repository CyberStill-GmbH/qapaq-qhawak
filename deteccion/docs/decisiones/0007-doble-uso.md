# 0007 · Apps de doble uso

**Estado** Aceptada al cerrar la fase B. Completa la [0004](0004-identidad-confirmada.md).

## Contexto

La fuente cuenta como espionaje localizadores, antirrobos y reenviadores de SMS que mucha gente instala para sí misma. Con paquete y certificado confirmados abrían P11, una alarma que asusta y pide medidas que no corresponden.

## Decisión

- Existe la clasificación `doble_uso`, separada de `app_de_supervision`. DOB-01 pregunta «¿La reconoces?» y conserva el consejo de pedir ayuda antes de desinstalar si la persona no la instaló.
- **Criterio, los tres a la vez:** tiene un uso legítimo publicado, avisa a quien lleva el teléfono y no se puede ocultar. Estar en Google Play no basta. **Ante la duda, sigue como espionaje.**
- La lista es [`firmas/reclasificacion.yaml`](../../firmas/reclasificacion.yaml). El archivo importado no se edita. Cada entrada lleva familia, categoría, motivo, fuentes, fecha, paquetes, certificados y el commit de la fuente contra el que se revisó, y tiene su prueba. Actualizar la fuente obliga a revisarla otra vez.
- **Se decide por paquete y certificado, no por familia.** La familia de espionaje queda entera, y solo ese par exacto la anula. Una variante oculta, o una copia firmada por otro, sigue abriendo P11.
- Solo anula ESP-01. ESP-02 y TRO-01 se aplican igual.
- `doble_uso` solo puede usarla una regla cuya única condición sea `identidad.doble_uso_confirmado`. No puede ocultar un posible espionaje ni un posible troyano.

## Coincidencias parciales

| Qué coincide | Regla | Guía |
| --- | --- | --- |
| El paquete de una app de supervisión o de doble uso, sin certificado con que compararlo o sin poder leerlo | ESP-07 | Confirmar si la reconoce |
| El certificado de una de doble uso, con un paquete desconocido | ESP-07 | Confirmar si la reconoce |
| El paquete, pero su firma se leyó y no es ninguna de las conocidas | ESP-08, experimental. En publicación, ESP-06 con gravedad informativa | Confirmar si la reconoce |

Todas son «por revisar» y ninguna acusa. ESP-08 no afirma que sea una copia falsa: la fuente puede no conocer todas las firmas legítimas.

ESP-07 resuelve las 14 familias de supervisión cuyo certificado no publica la fuente: antes dejaban un pendiente que la persona no podía resolver. ESP-04 sigue sin comprobar, y la revisión incompleta, **solo si el paquete está instalado**.

ESP-03 y ESP-06 quedan para el espionaje, salvo la pregunta que ESP-06 hace en lugar de ESP-08. Si una familia de espionaje no publica certificado, ESP-01 también queda sin comprobar.

DOB-01 y ESP-07 nacen activas, a diferencia de lo que pide la [0006](0006-reglas-experimentales.md). No se basan en combinaciones de accesos sino en listas revisadas, y las pidió el responsable del proyecto. ESP-08 es experimental hasta medirla. **Mientras tanto, la versión publicada no da ningún hallazgo por una app con el nombre de Traccar o de una de supervisión y una firma desconocida.** Lo declara en `detecciones_sin_activar`.

## Consecuencias

Quien use una app de doble uso para vigilar a otra persona ya no abre P11. La persona recibe igualmente un hallazgo, con el nombre de la app y el consejo de pedir ayuda. Si una familia o un paquete reclasificado desaparece de la fuente, la importación se detiene.
