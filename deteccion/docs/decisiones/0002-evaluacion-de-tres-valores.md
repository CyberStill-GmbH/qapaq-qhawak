# 0002 · Evaluación de tres valores sin negación

**Estado** Aceptada para la fase A. La excepción de ESP-01 que aquí se anuncia está en la [0004](0004-identidad-confirmada.md).

## Contexto

Android oculta muchos datos. Un motor de dos valores convierte «no lo sé» en «no», que se lee como seguro.

## Decisión

- Una condición resulta verdadera, falsa o desconocida.
- **Verdadera:** hallazgo, con las señales presentes que lo causaron.
- **Desconocida:** `reglas_sin_comprobar`, con la gravedad completa que tendría y las señales que faltan. Sin hallazgos, el veredicto es `incompleto`, nunca limpio.
- **Las condiciones no admiten negación.** Un estado que interesa por su ausencia se modela como señal propia, por ejemplo `dispositivo.sin_bloqueo_pantalla`.
- **Solo `salvo` descarta una regla**, y solo si está comprobado como presente. Una exclusión sin comprobar se informa.
- **`sustituye`** oculta reglas más generales. Una regla con alguna exclusión sin comprobar no sustituye a ninguna. El validador rechaza ocultar una regla más grave o con una guía más prudente, y solo una app de supervisión con el mismo respaldo puede reemplazar a un posible espionaje. La relación es transitiva, así que tampoco se consigue encadenando reglas. El hallazgo visible nombra todas las ocultas.
- **La guía** combina hallazgos y reglas sin comprobar. Si concurren espionaje y troyano, aunque uno esté sin comprobar, es la prudente.
- No existe un veredicto «seguro». `sin_reglas` y `con_exclusiones` se distinguen de `sin_coincidencias`, que solo describe lo comprobado.

De ahí se sigue la propiedad central: cambiar cualquier señal a no comprobable nunca reduce la mayor gravedad entre hallazgos y reglas sin comprobar, ni hace menos prudente la guía. La prueba `lo_no_comprobable_nunca_tranquiliza` la verifica con reglas y señales al azar.

El último punto de `sustituye` salió de esa prueba. En la primera versión, una exclusión ilegible permitía que una regla leve ocultara otra grave.

## Espionaje

El validador rechaza una regla `software_espia` que pueda cumplirse con menos de dos accesos sensibles distintos. Los niveles de un mismo acceso cuentan una vez. El origen, los rasgos y las señales de cambio no cuentan: un permiso recién concedido produce a la vez su señal y la de cambio, y es un solo hecho. La comprobación se repite al cargar el paquete en el teléfono.

ESP-01 y ESP-04 no dependen de accesos, sino de un indicador conocido. La fase B debe añadir esa señal como excepción explícita. ESP-04 tendrá que declarar al menos la gravedad de ESP-01 para sustituirla: gravedad mide el daño posible, y no obliga a llamarla maliciosa.

## Consecuencias

Una señal que Android nunca permite leer deja incompletas todas las reglas que dependan de ella. Es correcto, pero puede cansar. La fase B debe redactar las reglas con señales legibles y medir cuántas quedan incompletas.
