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
- **Un troyano pasa a pedir ayuda** si otra app del teléfono tiene un hallazgo que la pide. Un caso solo puede hacerse más prudente.
- **Lo que dice la persona y lo que se observa son eventos distintos.** Quitar los accesos y desinstalar se comprueban en el teléfono. Si Android no deja comprobar un acceso, vale la palabra de la persona y queda anotado.
- **Cerrar el diálogo de Android no prueba nada.** Hay que ver que la app ya no está. Si sigue, se vuelve a quitar los accesos. Al tercer intento se pide ayuda.
- **Si la app desaparece sola**, se saltan los pasos de quitarla, nunca la ayuda, el banco ni la evidencia.
- **Conservarla** solo se ofrece si la reconoce, o ya con ayuda o con el banco avisado.
- **Cada paso se guarda antes de mostrarse.** Abandonar no pierde nada. Al retomar se mira otra vez el teléfono: si recuperó los accesos, se vuelve a ese paso.

## Evidencia

Se toma al abrir el caso, antes de tocar nada: paquete, versión, certificados, instalador, origen, fecha y reglas. Ni nombre visible, ni contenido, ni uso, ni otras apps. **No se copia el APK.**

## Límites

- Una app del sistema no se puede desinstalar. La máquina acaba pidiendo ayuda.
- Quien tenga el teléfono desbloqueado podría ver el caso. La interfaz debe ofrecer borrarlo y no mostrar avisos visibles.
- La máquina no sabe si la persona de verdad llamó al banco o recibió ayuda.
- Seguridad debe confirmar que una persona vigilada está a salvo antes de seguir. Eso no lo puede comprobar una app.
