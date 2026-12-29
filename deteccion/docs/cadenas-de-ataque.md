# Cadenas de ataque

<!-- Generado con `qhawak-lab cadenas`. No editar a mano. -->

**En breve.** Una cadena cuenta como una sola historia varios avisos de la misma app, o de la app y de quien la trajo. No detecta nada por sí sola: solo explica reglas que ya se cumplieron. Todas son experimentales y están apagadas en publicación.

En los diagramas, «●» marca lo que tiene que verse para reconocer la cadena. Lo demás se cuenta si se ve, y si no, se dice que falta. Citar una técnica de MITRE ATT&CK significa «compatible con», no que haya ocurrido. Las flechas ordenan las etapas para leerlas: no indican qué pasó antes.

## CAD-01 · Instalador que trae un troyano

Una app instala otra, y la segunda consigue accesos peligrosos.

```mermaid
flowchart LR
    accTitle: Instalador que trae un troyano
    accDescr: Una app instala otra, y la segunda consigue accesos peligrosos.
    E0["Entrada<br/>No consta que la app que la trajo venga de Google Play"]
    E1["Engaño<br/>Android no permite verlo"]
    E2["● Instalación de otra app<br/>La instaló o actualizó otra app"]
    E3["● Accesos<br/>TRO-01, o TRO-02, o ACC-02, o ACC-03"]
    E4["Control<br/>Puede tocar la pantalla por la persona, o ACC-03"]
    E5["Ocultamiento<br/>No muestra un icono, o la app que la trajo no muestra un icono"]
    E6["Robo de códigos<br/>Puede ver mensajes, avisos o pantallas donde llegan códigos, o puede leer los SMS"]
    E0 --> E1 --> E2 --> E3 --> E4 --> E5 --> E6
```

*Qué mirar: las cajas con «●» son las únicas que deciden.*

| Etapa | Hace falta | Qué mira | Técnicas |
| --- | --- | --- | --- |
| Entrada | No | No consta que la app que la trajo venga de Google Play | T1476 |
| Engaño | No | Android no permite verlo | — |
| Instalación de otra app | Sí | La instaló o actualizó otra app | — |
| Accesos | Sí | TRO-01, o TRO-02, o ACC-02, o ACC-03 | T1453 |
| Control | No | Puede tocar la pantalla por la persona, o ACC-03 | T1516, T1626.001 |
| Ocultamiento | No | No muestra un icono, o la app que la trajo no muestra un icono | T1628.001 |
| Robo de códigos | No | Puede ver mensajes, avisos o pantallas donde llegan códigos, o puede leer los SMS | T1453, T1517, T1636.004 |

**Orden esperado:** primero se instaló, después tuvo sus accesos. Si se sabe que fue al revés, no se reconoce la cadena.

**Se corta así:** quitar los accesos de la segunda app y revisar después la primera.

**No ve:**

- Desde qué web o mensaje llegó la primera app.
- Si la segunda venía dentro de la primera o se descargó.
- Quién la instaló si Android nunca lo dijo, como ocurre hasta Android 10.
- Un instalador que abre el archivo con el instalador de Android: entonces consta Android, no esa app.
- Más de dos apps en fila.

## CAD-02 · Asistencia remota abusiva

Alguien convence a la persona de instalar una app que ve y maneja su pantalla.

```mermaid
flowchart LR
    accTitle: Asistencia remota abusiva
    accDescr: Alguien convence a la persona de instalar una app que ve y maneja su pantalla.
    E0["Entrada<br/>Se sabe cuándo se instaló"]
    E1["Engaño<br/>Android no permite verlo"]
    E2["● Accesos<br/>DOB-01, o ESP-02, o TRO-02<br/>y usa un servicio de accesibilidad"]
    E3["● Control<br/>Puede tocar la pantalla por la persona"]
    E4["Robo de códigos<br/>Puede ver mensajes, avisos o pantallas donde llegan códigos, o puede leer los SMS"]
    E0 --> E1 --> E2 --> E3 --> E4
```

*Qué mirar: las cajas con «●» son las únicas que deciden.*

| Etapa | Hace falta | Qué mira | Técnicas |
| --- | --- | --- | --- |
| Entrada | No | Se sabe cuándo se instaló | — |
| Engaño | No | Android no permite verlo | — |
| Accesos | Sí | DOB-01, o ESP-02, o TRO-02; y además usa un servicio de accesibilidad | T1453 |
| Control | Sí | Puede tocar la pantalla por la persona | T1516 |
| Robo de códigos | No | Puede ver mensajes, avisos o pantallas donde llegan códigos, o puede leer los SMS | T1453, T1517, T1636.004 |

**Se corta así:** apagar la conexión y quitar la accesibilidad de esa app.

**No ve:**

- La llamada o el mensaje con que la convencieron.
- Una app de asistencia instalada desde Google Play: hoy no cumple ninguna regla.
- Quién maneja el teléfono desde el otro lado.

## CAD-03 · App vigilante oculta

Una app que puede vigilar a la persona no muestra ningún icono.

```mermaid
flowchart LR
    accTitle: App vigilante oculta
    accDescr: Una app que puede vigilar a la persona no muestra ningún icono.
    E0["Entrada<br/>No consta que venga de Google Play"]
    E1["● Accesos<br/>ESP-01, o ESP-02, o ESP-03, o ESP-04"]
    E2["Control<br/>Es administradora del teléfono, o ACC-03"]
    E3["● Ocultamiento<br/>No muestra un icono"]
    E4["Robo de códigos<br/>Puede ver mensajes, avisos o pantallas donde llegan códigos, o puede leer los SMS"]
    E0 --> E1 --> E2 --> E3 --> E4
```

*Qué mirar: las cajas con «●» son las únicas que deciden.*

| Etapa | Hace falta | Qué mira | Técnicas |
| --- | --- | --- | --- |
| Entrada | No | No consta que venga de Google Play | T1476 |
| Accesos | Sí | ESP-01, o ESP-02, o ESP-03, o ESP-04 | T1429, T1430, T1512 |
| Control | No | Es administradora del teléfono, o ACC-03 | T1626.001, T1629.001 |
| Ocultamiento | Sí | No muestra un icono | T1628.001 |
| Robo de códigos | No | Puede ver mensajes, avisos o pantallas donde llegan códigos, o puede leer los SMS | T1453, T1517, T1636.004 |

**Se corta así:** pedir ayuda desde otro teléfono. Nunca se propone desinstalar primero, porque puede avisar a quien vigila.

**No ve:**

- Quién la instaló en el teléfono.
- Una app que vigila con un icono y un nombre inocentes.
- Si ya envió datos.

## CAD-04 · Relé NFC

Una app de fuera de Google Play puede hacer de tarjeta y pagar con datos ajenos.

```mermaid
flowchart LR
    accTitle: Relé NFC
    accDescr: Una app de fuera de Google Play puede hacer de tarjeta y pagar con datos ajenos.
    E0["Entrada<br/>No consta que venga de Google Play"]
    E1["Engaño<br/>Android no permite verlo"]
    E2["● Control<br/>NFC-01, o NFC-02"]
    E3["Robo de códigos<br/>Puede ver mensajes, avisos o pantallas donde llegan códigos, o puede leer los SMS"]
    E0 --> E1 --> E2 --> E3
```

*Qué mirar: las cajas con «●» son las únicas que deciden.*

| Etapa | Hace falta | Qué mira | Técnicas |
| --- | --- | --- | --- |
| Entrada | No | No consta que venga de Google Play | T1476 |
| Engaño | No | Android no permite verlo | — |
| Control | Sí | NFC-01, o NFC-02 | T1644 |
| Robo de códigos | No | Puede ver mensajes, avisos o pantallas donde llegan códigos, o puede leer los SMS | T1453, T1517, T1636.004 |

**Se corta así:** apagar el NFC y llamar al banco que emitió la tarjeta.

**No ve:**

- Una app que lee la tarjeta de la víctima en vez de hacer de tarjeta.
- Si hubo algún pago.

## CAD-05 · Actualización que se vuelve peligrosa

Una app sin avisos cambia de versión y después consigue accesos peligrosos.

```mermaid
flowchart LR
    accTitle: Actualización que se vuelve peligrosa
    accDescr: Una app sin avisos cambia de versión y después consigue accesos peligrosos.
    E0["● Entrada<br/>En una revisión anterior no tenía ningún aviso"]
    E1["● Accesos<br/>Cambió de versión y tiene accesos que antes no tenía<br/>y TRO-01, o TRO-02, o ESP-02, o ACC-02, o ACC-03"]
    E2["Control<br/>Puede tocar la pantalla por la persona, o ACC-03"]
    E3["Robo de códigos<br/>Puede ver mensajes, avisos o pantallas donde llegan códigos, o puede leer los SMS"]
    E0 --> E1 --> E2 --> E3
```

*Qué mirar: las cajas con «●» son las únicas que deciden.*

| Etapa | Hace falta | Qué mira | Técnicas |
| --- | --- | --- | --- |
| Entrada | Sí | En una revisión anterior no tenía ningún aviso | — |
| Accesos | Sí | Cambió de versión y tiene accesos que antes no tenía; y además TRO-01, o TRO-02, o ESP-02, o ACC-02, o ACC-03 | T1453, T1661 |
| Control | No | Puede tocar la pantalla por la persona, o ACC-03 | T1516, T1626.001 |
| Robo de códigos | No | Puede ver mensajes, avisos o pantallas donde llegan códigos, o puede leer los SMS | T1453, T1517, T1636.004 |

**Orden esperado:** primero cambió de versión, después ganó los accesos nuevos. Si se sabe que fue al revés, no se reconoce la cadena.

**Se corta así:** quitar los accesos nuevos.

**No ve:**

- Una app que ya era peligrosa la primera vez que se revisó.
- Un cambio de código que no cambia el número de versión.
- Un aviso que aparece porque cambiaron las reglas: entonces no se sabe si cambió la app.
