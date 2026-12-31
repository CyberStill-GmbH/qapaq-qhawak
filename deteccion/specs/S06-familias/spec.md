# S06 · Familias de la región

**En breve.** Una ficha por familia, con lo que publican sus fuentes, lo que Qhawak puede ver y lo que no. Sirve al equipo y al SOC. **La persona nunca ve el nombre de una familia:** el motor solo reconoce comportamientos, y muchos los comparten apps legítimas.

## Problema

Quien analiza un aviso quiere saber a qué se parece. Quien escribe reglas necesita saber qué rasgos duran. Los nombres, iconos y servidores cambian cada semana; pedir accesibilidad desde fuera de Google Play, no.

## Alcance

- Zanubis, SpyNote, BTMOB y relés NFC, a partir de informes técnicos públicos.
- Comprobar, con las reglas de verdad, qué avisaría Qhawak ante cada comportamiento simulado.
- Reglas nuevas si una familia muestra un comportamiento visible que ninguna cubre.

## Fuera de alcance

- Listas de hashes, servidores o paquetes: caducan y no hay una fuente aprobada.
- Descargar o analizar muestras.
- Atribuir un caso a una familia o a un grupo.

## Requisitos

**S06-R01.** Cada ficha DEBE llevar señuelo, etapas, señales visibles, lo que no puede verse, reglas y fuentes.

**S06-R02.** Cada etapa de una ficha, y lo que diga del Perú, DEBE citar al menos una fuente, con título, editor, enlace y fecha. CUANDO la fecha no conste, DEBE decirse. Una fuente que no se pudo abrir NO DEBE citarse como leída, y de una leída en resumen NO DEBE decirse que no menciona algo: solo que en el resumen no aparece. El resto de la ficha resume las etapas.

**S06-R03.** Una ficha NO DEBE incluir hashes, dominios, direcciones ni nombres de paquete, tampoco disimulados ni en el título de una fuente. Los enlaces DEBEN ser de los editores admitidos en el validador.

**S06-R04.** Cada ficha DEBE separar lo que las fuentes dan por estable de lo que caduca, y anotar sus contradicciones.

**S06-R05.** Cada ficha DEBE tener al menos un comportamiento simulado que se ejecuta contra las reglas del repositorio, con el resultado que se espera. Si una regla cambia y el resultado también, DEBE fallar.

**S06-R06.** Ningún texto que vea la persona DEBE nombrar una familia. La documentación DEBE decir «comportamiento compatible con».

**S06-R07.** Las fichas NO DEBEN llegar al teléfono.

**S06-R08.** Cada ficha DEBE decir qué afirma cada fuente sobre Perú, sin deducir presencia donde no consta.

**S06-R09.** CUANDO una app de fuera de Google Play pueda hacer de tarjeta de pago y sea la elegida para pagar, el motor DEBE preguntar por ella con más gravedad que NFC-01. CUANDO no se pueda saber si es la elegida, DEBE quedar sin comprobar y NO DEBE endurecer el consejo: desde Android 15 le pasaría a toda cartera.

**S06-R10.** Las técnicas de MITRE de una ficha DEBEN existir en la versión fijada de la matriz móvil. Las que una fuente cite mal NO DEBEN copiarse.

## Abusos posibles

| Abuso | Respuesta |
| --- | --- |
| Una familia cambia de comportamiento | La ficha dice con qué fecha se miró. Las reglas no dependen de la familia |
| Usar la ficha para mejorar el ataque | Solo resume informes públicos. Los límites de Qhawak ya constan en el catálogo |

## Límites de Android

| Límite | Fuente | Comprobado |
| --- | --- | --- |
| Que otra app lea una tarjeta por NFC no se ve. Leer solo exige declarar el permiso, que es muy común | [NFC](https://developer.android.com/develop/connectivity/nfc/nfc) | Documentación |
| La app de pago elegida se puede leer hasta Android 14. Desde el 15 manda el papel de cartera y solo cada app sabe si lo tiene | [`CardEmulation`](https://developer.android.com/reference/android/nfc/cardemulation/CardEmulation) y [límites](../../docs/limites-de-android.md) | Documentación |
| Pantallas falsas, teclas capturadas, tráfico y órdenes recibidas no se ven | [Límites](../../docs/limites-de-android.md) | Documentación |
