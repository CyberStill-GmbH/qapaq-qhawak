# Prueba manual de TalkBack

Esta guía no la ejecuta CI. Hazla en un teléfono con la APK `personalDebug` del commit que se va a aceptar. Anota fabricante, modelo, API y el commit.

Activa TalkBack. Usa el gesto de deslizar a la derecha para avanzar un elemento. La frase entre comillas es la lectura esperada, en español, con los textos de `strings.xml`. Si el teléfono tiene otro idioma, cambia el idioma a español antes de empezar.

Los números de la revisión salen del teléfono. Donde la frase lleva un número, anota el número que leyó TalkBack y comprueba que el resto de la frase coincide.

## Abrir Inicio

1. Desde el lanzador, abre Qapaq Qhawak.
2. El primer elemento de la app debe leer «Qapaq Qhawak».
3. El siguiente debe leer «Bank Plus · Financiera Qapaq».
4. El logo de Financiera no debe leerse. Después del subtítulo, el siguiente elemento debe ser la campana.
5. La campana debe leer «Avisos». No debe leer el dibujo de la campana aparte, ni «Avisos» dos veces.
6. En `personalDebug` no debe leerse «Desarrollo».

Si todavía no hay revisión guardada, la tarjeta de estado debe leer, en una sola parada:

«Información. Aún no has revisado este teléfono. La revisión usa datos reales de este perfil.»

Las métricas, si hace falta desplazando, deben leer:

- «Apps con accesos sensibles, No comprobable, Conteo parcial»
- «Hallazgos por revisar, No comprobable»
- «Reconocidos, No comprobable»

«Conteo parcial» forma parte de la misma lectura que la métrica de apps. No debe ser una parada aparte.

## Revisar ahora

1. Desplaza hasta el botón. Con fuente normal y también con la fuente del sistema al 200 %, TalkBack debe poder enfocar «Revisar ahora».
2. Actívalo. Mientras corre, el botón debe leer «Revisando este teléfono…» y la tarjeta, si aún no había resultado, debe leer:

«Información. Revisando este teléfono…. La revisión usa datos reales de este perfil.»

3. Espera a que termine. No debe quedar «Revisando este teléfono…».

## Tarjeta urgente

Si la revisión deja al menos un hallazgo urgente, enfoca la tarjeta urgente. Debe ser una sola lectura, con gravedad, texto y acción. No deben leerse por separado el triángulo, el título, el detalle y «Abrir».

Con un urgente, la frase exacta es:

«Urgente. 1 hallazgo urgente. Requiere tu atención. Abrir»

Con más de uno, cambia solo el plural. Con dos:

«Urgente. 2 hallazgos urgentes. Requiere tu atención. Abrir»

Anota el número que leyó el teléfono.

## Sin urgentes, incompleta y última revisión

Si no hay urgentes y la revisión está completa, la tarjeta debe leer:

«Correcto. Sin hallazgos urgentes. Según lo que se pudo revisar.»

Si la revisión queda incompleta y no hay urgentes:

«Información. Revisión incompleta. Hay datos que Android no dejó comprobar. Esto no es un cero ni un teléfono seguro.»

Si hay urgentes y además está incompleta, primero se lee la tarjeta urgente y después la de revisión incompleta, cada una en una sola parada.

Cuando hay resultado, la tarjeta de fecha debe leer «Información. Última revisión.» y, en la misma parada, la fecha. Si la revisión es de hoy, la fecha empieza por «Hoy,». Si es de ayer, empieza por «Ayer,».

Después de una revisión con números, la métrica de apps debe leer la etiqueta, el número y «Conteo parcial» en una sola parada. Ejemplo si el número es 7:

«Apps con accesos sensibles, 7, Conteo parcial»

## Pestaña seleccionada

En la barra inferior, la pestaña Inicio debe leer «Inicio, Seleccionada». Hallazgos, Apps y accesos y Ajustes deben leer solo su nombre mientras no estén seleccionadas.

Cambia a Hallazgos. Esa pestaña debe leer «Hallazgos, Seleccionada». Inicio debe volver a leer solo «Inicio».

## Error

Provoca un error solo si puedes hacerlo sin falsear el resultado, por ejemplo cortando el proceso a mitad y volviendo a revisar si el teléfono deja la revisión en error. Si aparece la tarjeta de error, debe leerse en una sola parada:

«Urgente. No se pudo completar la revisión.. Reintentar. Abrir»

El punto doble sale de unir «No se pudo completar la revisión.» con el detalle «Reintentar». Si debajo había un resultado anterior, ese resultado debe seguir leyéndose después de la tarjeta de error.

## Rotación durante la revisión

1. Pulsa «Revisar ahora».
2. Gira el teléfono mientras TalkBack todavía puede leer «Revisando este teléfono…».
3. La revisión no debe empezar otra vez desde cero ni anunciarse dos veces.
4. Al terminar, «Última revisión» debe leerse una sola vez.
5. Gira otra vez. El mismo resultado debe seguir leyéndose, y «Revisando este teléfono…» no debe volver.

## Desarrollo

Instala `gestionadaDebug` solo para este paso. En Inicio, después del subtítulo, TalkBack debe leer «Desarrollo». En `personalDebug` esa palabra no debe aparecer.
