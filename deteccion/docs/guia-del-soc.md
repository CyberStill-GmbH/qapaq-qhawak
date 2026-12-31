# Guía del SOC

**En breve.** Qué significa cada aviso, cuál va primero y qué hacer al recibir la llamada. **Un aviso es una pregunta, no una prueba.** Hoy la app no envía nada: la persona llama desde otro teléfono. Los textos que ella ve están en las [guías para revisar](guias-para-el-soc.md). *Propuesta de Ingeniería, sin aprobar por el SOC.*

## Por dónde empezar

```mermaid
flowchart TB
    accTitle: Prioridad de una llamada
    accDescr: Primero se pregunta si la persona está a salvo y puede hablar. Después, si hay alguien conectado o movimientos en el banco. Lo demás se atiende por el aviso.
    A{"¿Puede hablar<br/>sin que la oigan?"} -->|"No"| B["Acordar otro momento<br/>y otro teléfono"]
    A -->|"Sí"| C{"¿Teme a alguien<br/>cercano?"}
    C -->|"Sí"| D["No tocar la app.<br/>Ayuda especializada"]
    C -->|"No"| E{"¿Hay alguien conectado<br/>o movimientos raros?"}
    E -->|"Sí"| F["Cortar la conexión<br/>y bloquear cuentas"]
    E -->|"No"| G["Seguir la tabla<br/>por aviso"]
```

*Qué mirar: la persona va antes que el teléfono.*

## Cada aviso

| Prioridad | Aviso | Qué significa | Primera acción | En publicación |
| --- | --- | --- | --- | --- |
| 1 | TRO-01 | Reúne los accesos que usan los troyanos bancarios | Cortar la conexión y llamar al banco | No |
| 1 | ESP-01 | Paquete y certificado de una app de espionaje conocida | Hablar desde otro teléfono. No desinstalar | **Sí** |
| 2 | ESP-02, TRO-02 | Puede vigilar o manejar el teléfono | No usar el banco ahí. Pedir ayuda | No |
| 2 | ESP-04 | App de supervisión conocida | Preguntar quién la puso y si lo sabía | **Sí** |
| 2 | ACC-02 | Accesos delicados y origen desconocido | Preguntar cómo se instaló | No |
| 2 | NFC-02 | De fuera de Play y elegida para pagar | Preguntar si es su cartera | No |
| 3 | ESP-03, ESP-06 | Coincide solo el certificado o solo el nombre con una de espionaje | Confirmar qué app es. Se puede imitar | **Sí** |
| 3 | ESP-07 | Coincide en parte con una de supervisión o doble uso | Preguntar si la reconoce | **Sí** |
| 3 | ESP-08 | Nombre conocido, firma distinta | Preguntar de dónde la bajó | No |
| 3 | DOB-01 | App legítima que comparte ubicación o actividad | Preguntar quién la configuró | **Sí** |
| 3 | ACC-03, NFC-01 | Control amplio, o puede hacer de tarjeta | Preguntar si la reconoce | No |
| 4 | ACC-01, DIS-01 a DIS-04 | Información | Ninguna urgente | No |

«En publicación» habla de las reglas activas del motor nuevo. **La app publicada usa todavía el motor anterior**, así que hoy ninguno de estos códigos aparece en ella; en desarrollo, solo los que dicen «Sí».

## Preguntas útiles

1. ¿Desde qué teléfono me llamas?
2. ¿Alguien te pidió instalarla o te está guiando ahora?
3. ¿Alguien más usa o conoce la clave de tu teléfono?
4. ¿Has visto movimientos que no hiciste?

## Lo que no hay que hacer

- Pedir que desinstale al principio. Puede avisar a quien vigila y borra pruebas.
- Decir que el teléfono está limpio. El motor no puede saberlo.
- Pedir claves, códigos ni capturas del banco.
- Dar por buena una app solo porque viene de Google Play.
- Leer «no se pudo comprobar» como «está bien».

## Qué necesita la herramienta del SOC

Está en la [lista de pendientes](guias-para-el-soc.md#qué-hace-falta-de-seguridad): canal de ayuda, textos, plazo de los casos y cómo recibir la evidencia. El archivo que se compartiría está definido en [S12](../specs/S12-informe-para-el-soc/spec.md) y **la app no lo ofrece todavía**.
