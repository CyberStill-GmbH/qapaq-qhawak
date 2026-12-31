# Revisión independiente de la entrega 6

**En breve.** El 2026-12-31, dos revisores que no escribieron el código atacaron la conexión con la app: uno buscó cómo ocultar un aviso y otro simuló 22 teléfonos normales. **Lo alto y lo medio está corregido con su prueba, salvo lo que exige cambiar pantallas y el aviso de Life360 y similares en el teléfono de quien supervisa.** Un teléfono sano sin app de supervisión da cero avisos en Android 8, 10, 13, 14 y 15, simulados.

## Ocultar un aviso

| Gravedad | Hallazgo | Qué se hizo |
| --- | --- | --- |
| Alta | Una app que llenara el almacenamiento conseguía que el aviso grave no se viera: fallaba el guardado y volvía la lista vieja | Se enseña siempre lo que tiene el núcleo en memoria |
| Alta | Una app con accesibilidad que se volvía ilegible desaparecía, y la guía decía que ya no aparecía | La fila sigue y dice que no se pudo comprobar |
| Media | Si Android no decía quién tiene accesibilidad, la revisión constaba completa, y el aviso podía ocultarse | Consta como incompleta, y no se puede ocultar |
| Media | Un aviso reconocido seguía reconocido, con un consejo más flojo que el de las demás filas de su app | Toma el consejo de hoy y vuelve a estar por revisar |
| Media | Adelantar el reloj y corregirlo podía traer de vuelta un resultado limpio | Lo guardado solo se usa si no hay nada en memoria |
| Baja | Un nombre invisible dejaba la fila sin nombre, y otro imitaba el texto de Qhawak | Se usa el paquete, y los nombres van entre comillas |
| Baja | Las apps ilegibles se contaban sin nombrarlas | Se nombran |
| Baja | Borrar los datos dejaba en memoria nombres de apps pendientes | Se borran |
| Baja | Una revisión guardada por otra versión podía cerrar la app al abrirla | Cuenta como si no hubiera ninguna |

## Falsas alarmas y textos

| Gravedad | Hallazgo | Qué se hizo |
| --- | --- | --- |
| Alta | Con Qustodio, Family Safety y otras, la revisión quedaba incompleta para siempre, y un aviso preguntaba si la reconocía sin dejar decir que sí | Si nadie publica su certificado y ya hay un aviso, no se cuenta como duda. Con las de espionaje no cambia |
| Alta | «Tiene bloqueo de pantalla» se explicaba con «quien tenga el teléfono puede usarlo entero» | Un ajuste correcto dice que no hay que hacer nada |
| Alta | Quien instala Life360 o la app de control para padres en **su propio** teléfono ve un aviso urgente que no puede quitar | Corregido solo en MMGuardian, la única que se puede separar con fuentes. Ver abajo |
| Media | A quien usa TalkBack de fábrica se le decía que no lo desinstalara y que pidiera ayuda | Dice que venía con el teléfono |
| Media | Lo que faltó por comprobar quedaba escondido en la lista | Es lo que se ve |
| Media | Los contadores de Inicio y Hallazgos no cuadran cuando algo no se comprobó | **Sin cambiar: es de las pantallas** |
| Media | Un lector de pantalla con la firma ilegible recibe el consejo de no usar el banco | **Sin cambiar.** Es raro, y un dato que falta no debe dar un consejo menos prudente |
| Baja | Frases mal construidas en los ajustes y en «Qué busca esta versión» | Corregidas |

## El teléfono de quien supervisa

La fuente junta la app de quien supervisa y la de quien es supervisado. Se decidió separarlas solo cuando el autor las distingue. **De las 13 que daban el aviso urgente, solo cumple la de MMGuardian para padres.** Life360 y similares usan la misma app en los dos teléfonos, y siguen avisando: el motor no puede saber qué papel tiene cada uno. El motivo de cada una está en la [decisión 0018](decisiones/0018-app-de-quien-supervisa.md).

## Lo que resistió

- Una app de espionaje confirmada que luego no se puede leer, no se lee o falta de la lista: conserva su gravedad y su alerta.
- Marcar como reconocido algo grave, un almacén que falla, una recolección antigua y un paquete de reglas alterado.
- Los nombres con barras, saltos de línea o mitades de caracteres no rompen el archivo guardado.

## Lo que queda

- **Sin probar en teléfonos reales.** El recorrido completo se prueba en un emulador con Android 15.
- Lo de Kotlin lo revisaron leyendo, sin ejecutarlo.
- Los límites que exigen cambiar pantallas están en la [especificación](../specs/S13-integracion/spec.md#límites-de-la-app).
