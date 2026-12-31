# Árboles de decisión

**En breve.** Cómo se llega a cada tipo de aviso. Hay cuatro preguntas: si la identidad es conocida, qué accesos tiene, de dónde vino y cómo está el teléfono. **Solo la primera está activa en publicación.** El detalle de cada regla está en el [catálogo](catalogo-de-reglas.md).

En todos los diagramas, si una pregunta no se puede contestar, la regla queda **sin comprobar** con su gravedad completa. No se dibuja para no repetirlo.

## ¿Es una app conocida?

*Reglas activas, salvo ESP-08, experimental.*

```mermaid
flowchart TB
    accTitle: Identidad conocida
    accDescr: Si coinciden el paquete y el certificado de una misma familia hay una confirmación. Según la familia es espionaje, supervisión o doble uso. Si coincide solo uno, se pide revisar.
    A{"¿Coincide con un<br/>indicador conocido?"}
    A -->|"No"| N["Sin aviso de identidad"]
    A -->|"Paquete y certificado"| B{"¿Qué tipo<br/>de familia es?"}
    A -->|"Solo uno de los dos"| C{"¿De qué tipo<br/>de familia?"}
    B -->|"Espionaje"| E1["ESP-01<br/>posible software espía"]
    B -->|"Supervisión"| E4["ESP-04<br/>app de supervisión"]
    B -->|"Doble uso"| D1["DOB-01<br/>¿la reconoces?"]
    C -->|"Espionaje"| E3["ESP-03 o ESP-06<br/>por revisar"]
    C -->|"Supervisión o doble uso"| E7["ESP-07 o ESP-08<br/>por revisar"]
```

*Qué mirar: solo ESP-01 abre la alerta de espionaje. Un nombre se puede imitar, y por eso una coincidencia parcial pregunta en vez de afirmar.*

## ¿Qué puede hacer, si no es conocida?

*Reglas experimentales: no están en la app publicada ni en la de desarrollo.* Todas parten de un servicio de accesibilidad **activo**. Sin él no se cumple ninguna.

```mermaid
flowchart TB
    accTitle: Combinación de accesos
    accDescr: Con accesibilidad activa se mira el origen. Desde fuera de Play y sin icono, vigilancia. Con lectura de códigos, troyano o control remoto según la superposición. Con administración, control amplio. Con origen dudoso, revisar.
    A["Accesibilidad activa"] --> O{"¿De dónde vino?"}
    O -->|"Google Play"| P["ACC-01, informativa,<br/>si además lee códigos<br/>y se superpone"]
    O -->|"No consta"| D["ACC-02, si además lee<br/>códigos o es administradora"]
    O -->|"Fuera de Play"| I{"¿Sin icono, y lee códigos<br/>o es administradora?"}
    I -->|"Sí"| V["ESP-02<br/>vigilancia o control remoto"]
    I -->|"No"| L{"¿Lee códigos?"}
    L -->|"Sí, y se superpone"| T["TRO-01<br/>posible troyano bancario"]
    L -->|"Sí, sin superponerse"| R["TRO-02<br/>posible control remoto"]
    L -->|"No, pero es administradora"| C["ACC-03<br/>control amplio"]
    L -->|"Nada de eso"| N["Sin aviso"]
```

*Qué mirar: ningún acceso suelto llega a un aviso.* «Lee códigos» significa SMS concedido o lectura de notificaciones activa. Si se cumplen ESP-02 y TRO-01 a la vez, constan las dos y la guía es la prudente.

**Se descartan** si se comprueba que la app venía con el teléfono o que la gestiona la empresa, salvo ACC-03. **Bajan a gravedad media** ESP-02, TRO-01 y TRO-02 si la tienda de un fabricante está verificada. Hoy ninguna lo está.

## ¿Puede hacer de tarjeta?

*Experimentales.*

```mermaid
flowchart LR
    accTitle: Pago sin contacto
    accDescr: Una app de fuera de Google Play que hace de tarjeta da NFC-01. Si además es la elegida para pagar, NFC-02.
    A{"¿Hace de tarjeta y vino<br/>de fuera de Play?"} -->|"No"| N["Sin aviso"]
    A -->|"Sí"| B{"¿Es la elegida<br/>para pagar?"}
    B -->|"No"| C["NFC-01, media<br/>¿la reconoces?"]
    B -->|"Sí"| D["NFC-02, alta<br/>¿la reconoces?"]
```

*Qué mirar: las dos preguntan. Una cartera legítima se ve igual.*

## ¿Cómo está el teléfono?

*Experimentales e informativas.* DIS-01, depuración activada; DIS-02, sin bloqueo de pantalla; DIS-03, certificado raíz añadido; DIS-04, parche de seguridad antiguo. Cada una mira un solo ajuste, así que no hay árbol. Ninguna señala a una app.

## ¿Imita a una entidad?

SUP-01 está **inactiva**: sin una lista aprobada de entidades no hay con qué comparar. Exige parecerse en al menos dos cosas a la **misma** entidad y no venir de Google Play. Ver [S05](../specs/S05-suplantacion/spec.md).

## Qué guía se elige

```mermaid
flowchart TB
    accTitle: Guía de una app con varios avisos
    accDescr: Si hay espionaje y troyano a la vez, aunque uno esté sin comprobar, la guía es la prudente. Si no, vale la más prudente de sus avisos.
    A["Todos los avisos de una app"] --> B{"¿Puede ser espionaje<br/>y troyano a la vez?"}
    B -->|"Sí, aunque uno<br/>esté sin comprobar"| C["Guía prudente"]
    B -->|"No"| D["La más prudente<br/>de sus avisos"]
    C --> E["La misma en todas<br/>las filas de esa app"]
    D --> E
```

*Qué mirar: un dato que falta nunca lleva a un consejo menos prudente.*
