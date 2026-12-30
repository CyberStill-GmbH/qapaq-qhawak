# S04 · Diseño

**En breve.** Las cadenas son datos, no código: se escriben en YAML y viajan en el paquete firmado de reglas. El crate `correlacion` las compara con el grafo, ordena los hechos y agrupa.

## Tipos

```rust
pub enum Etapa { Entrada, Engano, InstalacionDeOtra, Accesos, Control, Ocultamiento, RoboDeCodigos }
pub enum Pista { Regla(IdRegla), Senal(IdSenal), Puede(CapacidadReal), FueraDePlay, SinIcono, TraidaPorOtraApp /* y otras seis */ }
pub struct EtapaCadena { pub etapa: Etapa, pub obligatoria: bool, pub exige: Vec<Vec<Pista>>, pub citas: Vec<(Pista, String)> }
pub enum EstadoEtapa {
    Observada { pistas: BTreeSet<Pista>, tecnicas: BTreeSet<String> },
    NoVista(Pista),
    NoComprobable(BTreeSet<(Pista, Motivo)>),
    NoObservable,                         // solo el engaño
}
pub struct Grupo { /* titulo, gravedad, guia, hipotesis, confianza, pasos, miembros, acompanantes, cadenas */ }
pub struct Historias { pub grupos: Vec<Grupo>, pub notas: Vec<Nota>, pub reloj_no_fiable: bool }
```

`exige` son grupos: hace falta una pista de cada uno. `Historias` va en la correlación y vale `None` si no hay cadenas activas, como en publicación.

## Tiempo

```rust
pub struct Instante(i64);                 // segundos desde 1970, UTC
pub struct Intervalo { pub no_antes: Option<Instante>, pub no_despues: Option<Instante> }
pub enum Orden { Seguro, Posible, Contrario, Desconocido }
```

| Situación de A y B | Orden «A antes que B» |
| --- | --- |
| A termina antes de que B empiece | `Seguro` |
| B termina antes de que A empiece | `Contrario` |
| Se cruzan o se tocan | `Posible` |
| Falta un extremo necesario para decidir | `Desconocido` |

`Fecha`, que existe, es un día del teléfono sin zona horaria. Al convertirla se toma el intervalo más ancho posible: desde 14 horas antes de ese día en UTC hasta 12 horas después de que termine. Así un viaje no inventa un orden. 

**La línea base actual no basta.** Guarda una sola revisión por app y sobrescribe la versión. Se añaden, como opcionales:

| Dato | Para qué |
| --- | --- |
| `instante` de la última revisión y del último inventario completo | R07 y R09 |
| Por acceso, última vez sin él y primera vez con él | R07 |
| Último cambio de versión, como intervalo | CAD-05 |
| Última lectura de cada app, su hora de instalación y los certificados vistos, si no se aceptaron | R07 y R09: distinguir una revisión cortada, una reinstalación y un reloj movido |
| Si las revisiones anteriores dejaron alguna regla sin comprobar | R12 en CAD-05 |
| Última revisión en la que la app no cumplía ninguna regla, y si la siguiente usó otra versión de las reglas | CAD-05. No cambia en las revisiones posteriores, así que la cadena no se deshace |

Si cambió la versión de las reglas, «antes no se cumplía» es `no_comprobable`: pudo cambiar la regla y no la app.

**La línea base nunca guarda qué reglas cumple una app.** Quien la abriera sí podría deducir desde qué día dejó de estar sin señalar. Vive en el almacenamiento privado de la app y se borra con `borrar_datos`. Es un riesgo que se acepta y se dice.

```mermaid
flowchart LR
    accTitle: Cómo se decide el orden de dos hechos
    accDescr: Si los intervalos no se cruzan el orden es seguro o contrario. Si se cruzan es posible. Si falta un extremo o el reloj no es fiable es desconocido.
    A{"¿Reloj fiable y extremos conocidos?"} -->|"No"| D["Desconocido"]
    A -->|"Sí"| B{"¿Se cruzan?"}
    B -->|"Sí"| P["Posible"]
    B -->|"No"| C{"¿Cuál va primero?"}
    C -->|"El esperado"| S["Seguro"]
    C -->|"El otro"| N["Contrario"]
```

*Qué mirar: solo un orden contrario impide la cadena.* Ningún orden suma confianza: el texto dice «primero… después» si es seguro «posiblemente» si es posible y «no se sabe» si es desconocido. Entre instalar y tener accesos solo se afirma lo seguro. Si hubo una revisión sin avisos entre el cambio de versión y los accesos nuevos, se dice que pueden no tener relación.

## Las cinco cadenas

«Obligatoria» se marca con ●. `tocar_por_la_persona` cuenta aquí solo con **alcance total**: poder pulsar «Atrás» no es controlar el teléfono. El robo de códigos usa la capacidad de S02, para que la cadena y el perfil no se contradigan; si es `no_comprobable`, la etapa también. Donde pone «regla», vale el hallazgo de cualquiera de ellas.

### CAD-01 · Instalador que trae un troyano

| Etapa | Señal | Técnica |
| --- | --- | --- |
| Entrada | La app que instala vino de fuera de Play, hoy o recordado | T1476 |
| Engaño | No observable | — |
| Instalación de otra ● | Relación `instalo` desde un iniciador que no es del sistema, Play, una tienda verificada ni la propia app | Sin técnica |
| Accesos ● | La app instalada cumple TRO-01, TRO-02, ACC-02 o ACC-03 | T1453 |
| Control | Accesibilidad activa que toca, o ACC-03 | T1516, T1626.001 |
| Robo de códigos | `interceptar_codigos` activa, o SMS concedido | Según el acceso |
| Ocultamiento | Sin icono visible, en cualquiera de las dos | T1628.001 |

Orden esperado: instalación antes que accesos. **Se corta** quitando los accesos de la segunda app y revisando después la primera.

El motor ve que una app pidió instalar otra. No sabe si la descargó o la llevaba dentro, y por eso no se asigna T1544. CAD-01 usa el **primer** iniciador adverso. Quien solo consta en una actualización no figura como origen, y si no se puede distinguir el texto dice «instaló o actualizó». «Instalador que trae un troyano» es el nombre interno de la cadena: nunca se muestra.

Si el instalador está retirado, la nota dice: «La instaló una app que ya no está. Se vio el 20/12». Es compatible con T1630.001, pero también con que la persona la borrara, así que no se asigna.

### CAD-02 · Asistencia remota abusiva

| Etapa | Señal | Técnica |
| --- | --- | --- |
| Entrada | Fecha de instalación conocida | — |
| Engaño | No observable: suele ser una llamada | — |
| Accesos ● | DOB-01, ESP-02 o TRO-02, con accesibilidad activa | T1453 |
| Control ● | `tocar_por_la_persona` activa | T1516 |
| Robo de códigos | `interceptar_codigos` activa, o SMS concedido | Según el acceso |

Con DOB-01 conserva `doble_uso` y su pregunta; con ESP-02 o TRO-02 manda la guía prudente. **Se corta** apagando la conexión y quitando la accesibilidad. «La reconozco» no basta para cerrar: a la víctima de una llamada falsa le hicieron instalarla. Lo resuelve [S10-R32](../S10-remediacion/spec.md).

**Hueco conocido.** DOB-01 solo cubre lo que figura en `reclasificacion.yaml`, hoy un localizador. Una app de asistencia instalada desde Google Play no da ningún hallazgo, así que tampoco cadena. Cubrirla exige una lista revisada de esas apps, con certificado y fuente: es una decisión pendiente. Hasta entonces tampoco se asigna T1663, «programas de acceso remoto».

### CAD-03 · App vigilante oculta

| Etapa | Señal | Técnica |
| --- | --- | --- |
| Entrada | Origen fuera de Play, hoy o recordado | T1476 |
| Accesos ● | ESP-01, ESP-02, ESP-03 o ESP-04 | — |
| Ocultamiento ● | Sin icono visible | T1628.001 |
| Control | ACC-03, o administración activa | T1626.001, T1629.001 |
| Robo de códigos | `interceptar_codigos` activa, o SMS concedido | Según el acceso |

La ubicación, el micrófono y la cámara se citan como evidencia de accesos, con T1430, T1429 y T1512. **Se corta** con ayuda, desde otro teléfono. Nunca se propone desinstalar primero.

### CAD-04 · Relé NFC

| Etapa | Señal | Técnica |
| --- | --- | --- |
| Entrada | Origen fuera de Play, hoy o recordado | T1476 |
| Engaño | No observable | — |
| Control ● | NFC-01, regla nueva: emula una tarjeta y viene de fuera de Play | T1644 |
| Robo de códigos | `interceptar_codigos` activa, o SMS concedido | Según el acceso |

**Cubre solo apps que emulan una tarjeta.** MITRE describe otra variante, NGate (S9040), en la que el teléfono de la víctima *lee* su tarjeta y la envía a otro equipo. Leer tarjetas no exige declarar un servicio de emulación, así que NFC-01 no la ve. No se afirma cobertura de ninguna familia. NFC-01 nace experimental, «por revisar», media, y pregunta si la reconoce: una cartera o una app de transporte se ven igual. **Se corta** apagando el NFC y llamando al banco emisor.

### CAD-05 · Actualización que se vuelve peligrosa

| Etapa | Señal | Técnica |
| --- | --- | --- |
| Entrada ● | La app constó en una revisión sin cumplir ninguna regla | Sin técnica |
| Accesos ● | Cambió la versión y ganó un acceso sensible, con una regla cumplida que antes no | T1661, T1453 |
| Control | ACC-03 o accesibilidad que toca | T1516 |
| Robo de códigos | `interceptar_codigos` activa, o SMS concedido | Según el acceso |

Orden esperado: actualización antes que accesos. **Se corta** quitando los accesos nuevos. Si además cambió el certificado, es otra app y se dice: no es una actualización.

## Técnicas

Tabla cerrada. Una pareja que no figure aquí no compila.

| Señal | Técnica | Por qué |
| --- | --- | --- |
| Origen fuera de Play | T1476 | Entrega de apps por fuera de una tienda autorizada |
| Accesibilidad activa, también para leer códigos | T1453 | Abuso de las funciones de accesibilidad para obtener datos |
| `tocar_por_la_persona` activa, con alcance total | T1516 | Imitar toques por medio de la accesibilidad |
| Administrador activo | T1626.001, T1629.001 | Abuso de la administración, e impedir la desinstalación |
| Notificaciones activas | T1517 | Lectura de avisos, incluidos los códigos |
| SMS concedido | T1636.004 | Lectura de mensajes |
| Sin icono visible | T1628.001 | Ocultar el icono |
| Ubicación, micrófono, cámara | T1430, T1429, T1512 | Seguimiento, audio y vídeo |
| Emula una tarjeta NFC | T1644 | Canal fuera de la red, que MITRE ejemplifica con NFC |
| Accesos ganados tras actualizar | T1661 | Actualización que añade comportamiento a una app ya instalada |

Citar una técnica significa «compatible con», no que haya ocurrido.

## Unión de pasos

En este orden, sin repetir y solo los que pida algún miembro:

1. Aviso de que quien vigila podría notar los pasos siguientes, si hay espionaje, vigilancia, supervisión o doble uso, o si se pide no desinstalar.
2. Pedir ayuda desde otro teléfono.
3. Cortar la conexión.
4. Llamar al banco desde otro teléfono.
5. No usar el banco ni escribir claves en este teléfono.
6. Revisar las cuentas desde otro teléfono.
7. No desinstalar todavía.

El orden es el de presentación. Sin temor por su seguridad, la persona puede cortar la conexión y llamar al banco sin esperar la ayuda, como dice [S10](../S10-remediacion/spec.md).

## Confianza del grupo

La de la [tabla de S03](../S03-grafo-de-evidencias/diseno.md#tabla-de-combinaciones), calculada para la app y la hipótesis del miembro que da el título (R28), que el grupo nombra. Nunca menor que la declarada por ese miembro. Las evidencias de dos apps no se suman.

## Algoritmo

1. Por cada app con hallazgo, probar las cadenas en orden de identificador.
2. Resolver etapas con el grafo, a dos saltos como máximo.
3. Calcular los órdenes exigidos. Un `Contrario` descarta la cadena; `Posible` y `Desconocido` se anotan.
4. Unir las cadenas que comparten un hallazgo.
5. Combinar gravedad, confianza y guía; unir los pasos y elegir el título. Ordenar por gravedad, guía y paquete.

## Formato

Un YAML por cadena en `deteccion/reglas/cadenas/`, junto a las reglas porque se compilan y firman con ellas, con el mismo tratamiento que las reglas: compilador, validación repetida en el teléfono, canal y estado. El validador rechaza una cadena sin regla obligatoria, con una señal o técnica desconocida, con el engaño como obligatorio, o que declare gravedad, clasificación o guía propias. Los diagramas de `cadenas-de-ataque.md` se generan desde estos archivos.

## Límites de recursos

| Parámetro | Valor |
| --- | --- |
| Cadenas y etapas por paquete | 32 cadenas y 7 etapas. Propuesta, por medir |
| Miembros visibles por grupo | 5. Propuesta, por revisar con la interfaz. El informe los lleva todos |

## Alternativas descartadas

| Alternativa | Motivo |
| --- | --- |
| Mostrar «posible cadena» si falta comprobar una etapa obligatoria | Hasta Android 10 nunca consta quién instaló: toda app señalada parecería traída por un instalador |
| Que una cadena cree hallazgos | Sería otra forma de regla, sin su medición de falsos positivos |
| Ventana máxima de tiempo entre etapas, como una hora | Basta esperar para evadirla, y entre revisiones no se conoce la hora |
| Modelo estadístico | No hay datos que lo validen y no se podría explicar |
| Cadenas escritas en Rust | Exigiría actualizar la app para corregir una |
| Citar T1513 por la captura de pantalla | Ninguna cadena lo necesita: leer la pantalla ya cuenta como T1453 |

## Qué no se sabe

- **De dónde vino un instalador que ya no está.** Esa etapa no es obligatoria: queda sin comprobar.
- **Si la trajo o solo la actualizó.** El texto dice «la instaló» únicamente si la app no se ha actualizado desde que se instaló y a esa otra se la vio después.
