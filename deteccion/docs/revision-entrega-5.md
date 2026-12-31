# Revisión independiente de la entrega 5

**En breve.** El 2026-12-29, un crítico leyó S05, S06, S08 y S12 antes de programarlas, y dos revisores que no escribieron el código atacaron el resultado: uno buscó cómo burlarlo y otro, a quién perjudica. **Los altos y medios están corregidos o constan como límite.** Los de S05 no llegaban a nadie: está apagada. Todo se probó con datos sintéticos.

## Suplantación

| Gravedad | Hallazgo | Qué se hizo |
| --- | --- | --- |
| Alta | Si un banco cambiaba de clave, su app verdadera salía como imitación | Vale la firma anterior, si Android comprobó el cambio |
| Alta | «Taxi Cusco» se parecía a una caja, y «BBVA México», al banco de aquí. Con un icono parecido, y viniendo de Google Play, pedía dejar de usar el banco | Con una palabra ajena ya no coincide, y no se aplica a lo que viene de Google Play |
| Alta | Nombres que se leen igual y no se veían: «BlPAY», «EjemplarToken», letras en emoji, cifras, texto al revés | Se ven |
| Alta | Una app podía enseñar un nombre en el lanzador y declarar otro en su filtro. Qhawak leía el del filtro | Se lee el de la actividad. Comprobado en emulador |
| Media | El nombre de una entidad y el icono de otra bastaban para avisar, sin decir a cuál se parecía | Las dos cosas tienen que ser de la misma |
| Media | 200 caracteres invisibles delante del nombre lo dejaban fuera, como si no se pareciera a nada | Se quitan antes de recortar. Un texto sin letras queda sin comprobar |
| Media | Un marco de un punto, o mover el icono dos, burla la huella. La especificación decía lo contrario | **Sigue así.** La especificación ya no lo promete |
| Media | Dos discos iguales con símbolos distintos salen parecidos | **Sigue así.** El icono solo no basta |
| Media | Un icono enorme puede cerrar el proceso, y se decía que solo fallaba la lectura | Corregido el texto. **Leerlos en un proceso aparte es condición para activarla** |

## Informe para Seguridad

| Gravedad | Hallazgo | Qué se hizo |
| --- | --- | --- |
| Alta | La app señalada puede estar mirando mientras se exporta, y nadie lo decía | El aviso lo dice, y manda a otro teléfono |
| Alta | Una app nueva con el mismo identificador heredaba los avisos de otra | Dice que cambió la firma y que puede ser otra |
| Alta | Con la app ya quitada, juntaba la fecha de un día con la versión y la firma de otro | Solo lo último que se supo, y el día del primer aviso |
| Media | Guardar o no la evidencia cambiaba el archivo, y revelaba una decisión de la persona | El archivo es el mismo |
| Media | La vista previa enseñaba códigos como `software_espia` | Cada código lleva su significado |

## Estado del teléfono y familias

| Gravedad | Hallazgo | Qué se hizo |
| --- | --- | --- |
| Media | «Conviene ponerlo si usas el banco» empujaba a poner un bloqueo, que quien vigila notaría | Quitado. El aviso va antes de cada ajuste |
| Media | Las fichas decían «ninguna fuente nombra al Perú» habiendo leído solo resúmenes | Dicen «en el resumen leído no aparece», y citan todas |
| Media | El validador dejaba pasar huellas y dominios disimulados | Los rechaza, también en los títulos, y solo admite enlaces de editores conocidos |
| Media | NFC-02 da gravedad alta a la cartera de la tienda del fabricante | **Sin cambiar.** Rebajarla cuando Android no confirma la tienda, hasta la versión 10, contradice lo ya decidido. El texto dice que puede ser la cartera de otra tienda y pregunta |
| Baja | Con un «ausente» de fuera, el informe daba el root por descartado | Queda sin comprobar |

## Lo que resistió

- 1296 combinaciones de NFC-02: ninguna quita ni rebaja otro aviso.
- El informe para Seguridad no dejó ver otras apps ni la etiqueta, y la vista coincide con el archivo.
- Un teléfono corriente no recibe ningún aviso DIS. Uno de una persona mayor, sin bloqueo y antiguo, dos.
- Etiquetas hostiles: sin cierres, y 0,3 s como mucho contra 1600 nombres, sin optimizar.

## Lo que queda

- **Las fichas salen de resúmenes** de cada informe, no de su lectura completa. Conviene que alguien del SOC los lea enteros.
- **Los umbrales** se midieron con nombres de Google Play y con iconos de apps de emulador, no con los de los bancos.
- **Los textos** no los ha leído nadie que acompañe a víctimas de violencia de pareja.
- **Sin probar en teléfonos reales.**
