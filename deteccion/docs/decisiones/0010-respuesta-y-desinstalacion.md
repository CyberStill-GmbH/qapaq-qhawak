# 0010 · Respuesta y desinstalación segura

**Estado** Aceptada en la fase E.

## Contexto

Desinstalar es lo primero que piensa una persona, y puede ser lo peor. Si la espía alguien cercano, le avisa. Si es un troyano, deja las cuentas abiertas. Además, el teléfono puede apagarse o la persona dejarlo a medias.

## Decisión

Cada app señalada tiene un caso, una máquina de estados en `dominio`. No conoce Android ni el reloj: recibe eventos y dice cuál es el paso pendiente.

| Camino | Cuándo | Empieza por |
| --- | --- | --- |
| Reconocer | Guía «confirmar si la reconoces» o «revisar en Ajustes» | Preguntar si la reconoce |
| Troyano | Guía «cortar la conexión y llamar al banco» | Cortar la conexión y llamar al banco |
| Pedir ayuda | Espionaje, vigilancia y todo caso ambiguo | Pedir ayuda desde otro teléfono |

- **Ningún camino empieza por desinstalar.** Antes hay ayuda o banco, evidencia entregada y accesos quitados.
- **Un posible troyano que también puede ser espionaje pide las dos cosas:** ayuda primero, y después cortar la conexión y llamar al banco. Mientras llega la ayuda ya puede hacer las dos últimas. Ocurre con un posible control remoto, si cumple reglas de ambos tipos aunque una quede sin comprobar, o si otra app señalada u un caso cuya app puede seguir instalada pide ayuda.
- **Un caso solo puede hacerse más prudente.** Si empeora, se piden los pasos que falten y no se repite lo hecho, salvo mirar otra vez los accesos. La app debe llamar a `actualizar_casos` una vez después de cada revisión, nunca con un informe viejo.
- **Un caso cerrado se recuerda.** Si la app vuelve a señalarse, el nuevo pide al menos lo mismo.
- **Se reabre solo si algo cambia** y la app sigue señalada: otra versión, otro certificado, un acceso ganado u otra regla. También si la misma regla pide ahora más prudencia, o si se había retirado y vuelve. Se compara con lo último que se vio, no con la evidencia, que sigue siendo la del primer día.
- **No reabre un caso:** perder un acceso, porque es lo que se busca al responder; un dato que esta vez no se pudo leer, si no hace aparecer otra regla; una regla que ya estaba detrás de otra; ni un hallazgo en otra app. Sí lo reabre recuperar un acceso perdido, o que conste uno que nunca se había podido leer.
- **Caduca.** `actualizar_casos` olvida los cerrados cuyo plazo pasó. El plazo lo pone la app: `Caducidad::PROPUESTA` son 90 días, pendientes de que Seguridad los apruebe. Uno abierto no caduca nunca, y un cambio manda sobre el plazo.
- **Siempre se puede pedir ayuda**, en cualquier paso. Tras recibirla, Seguridad puede encargarse del resto y el caso se cierra como `derivada`, que no dice que la app se quitara.
- **Lo que dice la persona y lo que se observa son eventos distintos.** Quitar los accesos y desinstalar se comprueban en el teléfono. Si Android no deja comprobar un acceso, vale la palabra de la persona y queda anotado.
- **Cerrar el diálogo de Android no prueba nada.** Hay que ver que la app ya no está. Si sigue, se vuelve a quitar los accesos.
- **Al tercer intento fallido se pide ayuda.** Cuenta que la app siga tras desinstalarla, que vuelva, que recupere los accesos o que los conserve cuando la persona dice habérselos quitado. Mirar no cuenta.
- **Si la app desaparece sola**, se saltan los pasos de quitarla, nunca la ayuda, el banco ni la evidencia.
- **Conservarla** solo se ofrece si la reconoce, o ya con ayuda o con el banco avisado.
- **Cada paso se guarda antes de mostrarse.** Abandonar no pierde nada. Al retomar se mira otra vez el teléfono: si recuperó los accesos, se vuelve a ese paso.

## Evidencia

Se toma al abrir el caso, antes de tocar nada: paquete, versión, certificados, instalador, origen, accesos sensibles, fecha y reglas. Si una revisión posterior encuentra otra regla o lee un dato que faltaba, se añade sin reemplazar nada y hay que volver a entregarla. Ni nombre visible, ni contenido, ni uso, ni otras apps. **No se copia el APK.**

## Límites

- Una app del sistema no se puede desinstalar. La persona pide ayuda, o la máquina la pide al tercer intento, y Seguridad cierra el caso.
- Quien tenga el teléfono desbloqueado podría ver el caso. La interfaz debe ofrecer borrarlo y no mostrar avisos visibles.
- **Una app espía con accesibilidad o captura de pantalla también vería el caso.** La interfaz debe usar `FLAG_SECURE` y textos neutros, aunque eso no detiene a la accesibilidad. Por eso se insiste en hablar desde otro teléfono.
- De las otras apps solo cuentan los hallazgos, no las reglas sin comprobar. Un dato ilegible en cualquiera de ellas cambiaría el primer paso de un troyano. No se ha medido con qué frecuencia ocurre en teléfonos reales.
- Cada actualización de una app conservada reabre su caso, porque cambia su versión. Es lo pedido, pero puede cansar: conviene medirlo.
- Un caso solo caduca cuando hay una revisión. Si la app no se abre, sigue guardado.
- Adelantar la fecha del teléfono hace caducar los cerrados antes de tiempo. Si se cerró con la fecha adelantada, el plazo cuenta desde la primera revisión con la fecha corregida. Si también se abrió con ella adelantada, no caduca hasta entonces: hay que borrarlo a mano.
- Un permiso «solo esta vez», como la ubicación, se pierde y se recupera. Cada vez que una revisión lo vea volver, reabre el caso. *Pendiente de medir y de que Seguridad decida si la ubicación, la cámara y el micrófono deben contar.*
- La máquina no sabe si la persona de verdad llamó al banco o recibió ayuda.
- Seguridad debe confirmar que una persona vigilada está a salvo antes de seguir. Eso no lo puede comprobar una app.
