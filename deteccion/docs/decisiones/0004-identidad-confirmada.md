# 0004 · Identidad confirmada como evidencia propia

**Estado** Aceptada en la fase B. Completa la [0002](0002-evaluacion-de-tres-valores.md). La [0007](0007-doble-uso.md) añade el doble uso.

## Contexto

`software_espia` exige dos accesos sensibles distintos. ESP-01 no se basa en accesos, sino en reconocer una app conocida. Una excepción que cualquier regla pudiera activar vaciaría ese mínimo.

## Decisión

- Existe un grupo de señales `identidad.*` que solo calcula el motor. El recolector no puede enviarlas.
- **`identidad.espionaje_confirmado` pertenece a ESP-01.** El validador exige que sea su única condición, con clasificación `software_espia` y sin `salvo`. Rechaza cualquier otra regla que la use y cualquiera que sustituya a ESP-01.
- Se confirma con el paquete **y** el certificado de la misma familia. Cruzar el paquete de una con el certificado de otra no confirma nada.
- No cuentan los certificados públicos de AOSP ni los que comparten varias familias.
- `identidad.supervision_confirmada` solo sirve a una regla `app_de_supervision`. Las coincidencias parciales, solo a reglas `revisar`.
- Una familia que está en las dos listas no confirma espionaje. Los datos de ambas listas sirven para reconocerla como supervisión. Sus demás hallazgos se mantienen. Si solo coincide el paquete, responden ESP-07 o ESP-08.
- Si el paquete es de una familia de supervisión sin certificado publicado, ESP-04 queda sin comprobar y se muestra ESP-07.
- El teléfono repite todas estas comprobaciones al cargar los paquetes.

## Consecuencias

Una app del sistema o gestionada por el MDM también puede ser ESP-01. Un error de la fuente abriría P11, por eso la importación se detiene ante cualquier rareza que nadie haya declarado.

Un certificado compartido sí vale para la supervisión, porque el paquete la distingue. Sin eso, WiseMo no podría reconocerse.
