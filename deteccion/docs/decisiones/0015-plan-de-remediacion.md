# 0015 · Plan de remediación

**Estado** Propuesta en la entrega 1. Cambia cinco puntos del [0010](0010-respuesta-y-desinstalacion.md), que se conserva como está. Lo demás del 0010 sigue vigente.

## Contexto

El encargo del motor avanzado pide que la evidencia sea opcional y que se retiren más accesos. La revisión independiente añadió que una víctima de estafa sí «reconoce» la app que le hicieron instalar. La máquina actual exige entregar la evidencia y solo comprueba accesibilidad y administración.

## Decisión

| Punto | Hoy (0010) | Propuesta |
| --- | --- | --- |
| Evidencia | Se guarda al abrir el caso y entregarla es obligatorio | **Opcional: ni se crea ni se entrega sin aceptarlo.** Si puede haber espionaje, el aviso va antes de guardar nada |
| «La reconozco» | Cierra el caso | Antes pregunta quién le pidió instalarla. Un desconocido o el supuesto banco: cortar la conexión, llamar al banco y pedir ayuda. Alguien que conoce: ayuda primero |
| Accesos | Accesibilidad y administración | Accesibilidad, administración, notificaciones y superposición, en ese orden |
| Bloqueo | Tres intentos y pedir ayuda | Lo mismo, con un estado visible y su motivo |
| Configuración | Camino «reconocer» | Camino propio, solo para `configuracion_de_riesgo`. Una app señalada siempre pasa por «reconocer» |

No cambia: ningún camino empieza por desinstalar; espionaje, vigilancia y ambiguo empiezan por pedir ayuda; troyano y espionaje a la vez piden las dos cosas; una app de supervisión identificada pide ayuda antes que preguntar.

En este último punto el encargo agrupa «doble uso o supervisión» en «preguntar si la reconoce». **Se mantiene lo aprobado para ESP-04**, porque preguntar delante de quien instaló el control puede exponer a la persona.

## Consecuencias

- Sin evidencia, el caso sigue guardando paquete, certificados, versión, accesos y reglas, porque los necesita para continuar y reabrirse. El aviso lo dice, y la persona puede no crear el caso.
- Antes de cortar la conexión o retirar accesos se avisa de que quien vigila podría notarlo.
- Si la persona salta la evidencia y desinstala, Seguridad se queda sin esos datos. El aviso debe decirlo.
- Los casos guardados que esperan evidencia deben seguir abriéndose. Se prueba con archivos de la versión actual.
- Retirar la superposición no se puede comprobar hasta Android 10: vale la palabra de la persona.
