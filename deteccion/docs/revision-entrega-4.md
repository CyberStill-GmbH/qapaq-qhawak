# Revisión independiente de la entrega 4

**En breve.** El 2026-12-29, un crítico leyó S10 y S11 antes de programarlas, y dos revisores atacaron el resultado: uno intentó saltarse los pasos y otro los recorrió como ocho personas distintas. **Nadie consiguió quitar accesos ni desinstalar sin la ayuda o el banco que pide el caso.** Sí encontraron consejos que podían hacer daño. Los altos y medios están corregidos o esperan una decisión del SOC. Todo se probó con datos sintéticos: no lo ha visto una víctima ni un teléfono real.

## Antes de programar

| Gravedad | Hallazgo | Qué se hizo |
| --- | --- | --- |
| Alta | A quien temiera por su seguridad se le ocultaba «cortar la conexión». La víctima de una llamada en curso habría seguido con el atacante dentro | El temor cambia el orden, no lo que se ofrece |
| Alta | Si no se podía comprobar que la app se fue, la persona nunca llegaba a cambiar sus claves | Puede decir que la quitó y seguir. No consta como retirada |
| Alta | Una app del sistema, o instalada a través de Android, podía dar «resuelto» | Es un dato que falta, o un aviso |

## Quien intentó saltarse los pasos

Sus 19 pruebas forman parte de la batería, en `ataque_respuesta.rs`.

| Gravedad | Hallazgo | Qué se hizo |
| --- | --- | --- |
| Alta | La app que trajo al troyano salía en la primera revisión, y en la segunda «resuelto» con ella dentro | Si no consta quién la trajo, nunca es «resuelto» |
| Alta | Un instalador con aviso propio acababa en «no hay que tocarla» si la persona decía reconocerlo | Con aviso, reconocerlo no basta: hay que abrir su caso |
| Alta | Una app que hizo instalar un desconocido se podía cerrar como conservada, y un troyano también, sin preguntar | Conservar pregunta siempre quién se la pidió. Si alguien la guio, solo Seguridad cierra el caso |
| Media | Actualizarse sin el permiso de instalar, o con otra firma, borraba el rastro | El caso recuerda sus firmas y si alguna vez pidió instalar |
| Media | «Temo por mi seguridad» quedaba escrito en el teléfono | Solo se guarda que no teme. Que sí, nunca |
| Media | En un grupo, llamar al banco por una app valía para otra abierta semanas después | Cuenta si está hecho en todas |
| Media | Pedir ayuda por un instalador desconocido no tenía salida | La tiene |
| Media | Desactivar una app del sistema, que es lo que se pedía, contaba como tres fallos | Se reconoce y cierra como «desactivada» |
| Media | Un acceso ilegible desaparecía de la lista si fallaba otro | Se queda como «compruébalo tú» |
| Media | Otra app podría poner su pantalla en la tarea de Ajustes | Se abre en una tarea vacía. **Sin probar contra un ataque real** |

**Un fallo mío, detectado por su batería:** al corregir lo anterior, contestar «hay alguien conectado» en mal momento dejaba dañados todos los casos guardados. No llegó a subirse.

## Quien los recorrió como ocho personas

| Gravedad | Situación | Qué se hizo |
| --- | --- | --- |
| Alta | Persona ciega: el plan le pedía apagar su lector de pantalla | Avisa de no hacerlo y de que puede conservarlo |
| Alta | Reinstala la app oficial y el plan le pide quitarla | Se reconoce que es de otro autor. Ni se da por buena ni se pide quitarla |
| Alta | Al cerrar un caso con la app aún instalada desaparecía «no uses el banco aquí», y decía «nada pendiente» | Los avisos siguen, y el texto dice que el caso está cerrado |
| Alta | Violencia de pareja: cambiar las claves puede avisar a quien las comparte | Lo dice antes |
| Alta | Llamada falsa en curso: nadie decía «cuelga» ni qué número usar | Lo dice, pregunta si hay alguien conectado y remite al número de la tarjeta |
| Media | Sin otro teléfono, no se podía seguir | Se puede, con la ayuda ya recibida |
| Media | «Mi trabajo» no era una respuesta | Lo es. Pide confirmarlo por un contacto que ya tenía, porque un estafador también puede decirlo |
| Media | En un teléfono del trabajo siempre sale «no se pudo comprobar» | Dice que es normal |
| Media | Un control parental propio empieza por pedir ayuda, sin decir que se puede conservar | Lo dice |
| Media | Cada actualización de una app conservada vuelve a avisar | **Sin cambiar: decisión del SOC** |

## Lo que queda

- **Quien miente porque lo están guiando** puede contestar «nadie». El plan no puede saberlo.
- **«No se pudo comprobar» será frecuente** a partir de la segunda revisión si la persona no guardó los datos para Seguridad: ya no consta quién trajo la app. Es preferible a un «resuelto» falso.
- **Android puede ofrecer conservar los datos** al desinstalar, desde la versión 10, si la app lo pide. No se mira.
- **Archivar una app** no se pudo probar: los emuladores no lo permitieron.
- **Emulador de Android 17:** su propio sistema se reinició una vez al cambiar de pantalla. La comprobación lo detecta y repite.
- **Los textos** no los ha leído nadie que acompañe a víctimas de violencia de pareja. El revisor lo recomienda, y nosotros también.
- **Sin probar en teléfonos reales** de ningún fabricante, ni con un lector de pantalla.
