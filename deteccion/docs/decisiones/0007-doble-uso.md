# 0007 · Apps de doble uso

**Estado** Aceptada al cerrar la fase B. Completa la [0004](0004-identidad-confirmada.md).

## Contexto

La fuente cuenta como espionaje localizadores, antirrobos y reenviadores de SMS que mucha gente instala para sí misma. Con paquete y certificado confirmados abrían P11, una alarma que asusta y pide medidas que no corresponden.

## Decisión

- Existe la clasificación `doble_uso`, separada de `app_de_supervision`. DOB-01 pregunta «¿La reconoces?» y conserva el consejo de pedir ayuda antes de desinstalar si la persona no la instaló.
- **Criterio, los tres a la vez:** tiene un uso legítimo publicado, avisa a quien lleva el teléfono y no se puede ocultar. Estar en Google Play no basta. **Ante la duda, sigue como espionaje.**
- La lista es [`firmas/reclasificacion.yaml`](../../firmas/reclasificacion.yaml). El archivo importado no se edita. Cada entrada lleva familia, categoría, motivo, fuentes, fecha y paquetes, y tiene su prueba.
- **Se decide por paquete, no por familia.** Una variante oculta del mismo autor sigue como espionaje.
- Solo anula ESP-01. ESP-02 y TRO-01 se aplican igual.
- `doble_uso` solo puede usarla una regla cuya única condición sea `identidad.doble_uso_confirmado`. No puede ocultar un posible espionaje ni un posible troyano.

## Coincidencia solo por el nombre

ESP-07 avisa si el paquete es de una app de supervisión o de doble uso y no se pudo confirmar con el certificado. Es «por revisar» y no acusa. Resuelve las 14 familias de supervisión cuyo certificado no publica la fuente: antes dejaban un pendiente que la persona no podía resolver. ESP-04 sigue sin comprobar, y la revisión incompleta, **solo si el paquete está instalado**.

ESP-03 y ESP-06 quedan para el espionaje. Un certificado compartido entre una app de doble uso y su variante oculta no activa ESP-03: el autor es el mismo y no demuestra nada.

DOB-01 y ESP-07 nacen activas, a diferencia de lo que pide la [0006](0006-reglas-experimentales.md). No se basan en combinaciones de accesos sino en listas revisadas, y lo pidió el responsable del proyecto. No están medidas en teléfonos.

## Consecuencias

Quien use una app de doble uso para vigilar a otra persona ya no abre P11. La persona recibe igualmente un hallazgo, con el nombre de la app y el consejo de pedir ayuda. Si una familia o un paquete reclasificado desaparece de la fuente, la importación se detiene.
