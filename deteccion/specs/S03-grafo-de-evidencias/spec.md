# S03 · Grafo de evidencias

**En breve.** Une lo encontrado en un mapa: qué app instaló a cuál, qué accesos obtuvo, qué trae dentro y qué cambió. Cada unión dice si se observó o se dedujo, y de dónde sale. También define cuánto pesa cada evidencia, para no contar dos veces lo mismo.

## Problema

Hoy cada app se evalúa sola. Si una app falsa instala un troyano y luego se borra, el motor ve un troyano sin historia. Y sin una regla común sobre qué evidencia pesa más, cinco señales del mismo acceso parecen cinco pruebas.

## Alcance

- Nodos y relaciones de una revisión, más lo recordado en la línea base.
- Fuerza y raíz de cada evidencia, y la tabla que las combina.
- Propuestas de revisión para apps relacionadas.

## Fuera de alcance

- Contar la historia del ataque: es [S04](../S04-cadenas-de-ataque/spec.md).
- Calcular el parecido entre apps: la relación «se parece a» queda definida y no se usa hasta S05.
- Relaciones por red, archivos compartidos o mensajes entre apps: una app corriente no las ve.

## Requisitos

### Nodos y relaciones

**S03-R01.** El grafo DEBE usar solo estos nodos: app, certificado, instalador, acceso, artefacto y cambio.

**S03-R02.** El grafo DEBE usar solo estas relaciones y sentidos:

| Relación | De | A |
| --- | --- | --- |
| `instalo` | Instalador | App |
| `firmo` | Certificado | App o instalador |
| `contiene` | App | Artefacto |
| `obtuvo` | App | Acceso |
| `cambio` | App | Cambio |
| `se_parece_a` | App | App. *Reservada para S05* |

**S03-R03.** Cada relación DEBE indicar si fue `observada` o `deducida`, su fuente y su fecha. Una `deducida` DEBE nombrar las relaciones de las que sale. Una observada en una revisión anterior DEBE llevar la fecha de aquella revisión.

**S03-R04.** Un dato `no_comprobable` NO DEBE crear una relación. DEBE quedar en la lista `sin_comprobar` del nodo, con su motivo.

### Instalador retirado e historial de origen

**S03-R05.** La línea base DEBE recordar **dos** iniciadores adversos por app, el primero y el último, cada uno con su paquete, sus certificados si se leyeron, si era del sistema y la fecha en que se vio.

**S03-R06.** CUANDO Android ya no diga quién instaló una app y la línea base lo recuerde, el grafo DEBE crear la relación `instalo` desde un nodo instalador en estado `retirado` o `sin_confirmar`, con la fecha recordada.

**S03-R07.** El estado DEBE ser `retirado` solo si el inventario es completo y el paquete no está instalado. En otro caso DEBE ser `sin_confirmar`.

**S03-R08.** CUANDO una app instalada hoy tenga el nombre del instalador recordado, el grafo DEBE tratarlos como la misma app solo si los certificados coinciden. Si no se pueden comparar, DEBE quedar `sin_confirmar`.

**S03-R09.** CUANDO cambie el certificado de la app, la relación `instalo` recordada DEBE descartarse, igual que hoy el origen recordado, salvo que Android haya verificado que la clave anterior autorizó la nueva. CUANDO no se pueda leer, DEBE conservarse.

**S03-R10.** Un origen favorable recordado NO DEBE crear ninguna relación.

**S03-R11.** CUANDO el iniciador sea la consola de Android o un paquete del instalador de Android, el grafo DEBE decir «instalada a mano o con el instalador de Android» y NO DEBE proponer revisarlo. CUANDO sea otra app del sistema, DEBE decir «la instaló una app que venía con el teléfono» y puede proponer revisarla, con un texto que explique qué es y pida no quitarla. Google Play y una tienda verificada NO DEBEN proponerse nunca. El nombre del instalador lo pone cada fabricante: vale si contiene `packageinstaller` **y** venía con el teléfono.

**S03-R26.** CUANDO la app conste actualizada, el iniciador de hoy DEBE describirse como «quien la instaló o actualizó», porque Android no los distingue. Una actualización hecha por la propia app o por el instalador de Android NO DEBE reemplazar al primer iniciador adverso. Una entregada por Google Play confirmado o un cambio de certificado que la clave anterior no autorizó DEBE olvidarlo.

**S03-R27.** Una app NO DEBE figurar como instalada por sí misma: ese caso se anota como actualización propia.

**S03-R28.** Hasta Android 10, el grafo NO DEBE crear `instalo`, porque solo hay un instalador declarado que se puede falsear. DEBE decir que en esa versión no se puede saber.

### Certificados compartidos

**S03-R12.** CUANDO una app con un hallazgo que no sea solo informativo comparta certificado con otra, el motor DEBE proponer la otra «para revisar». NO DEBE darle un hallazgo, gravedad ni guía, ni sumar evidencias de una a la otra. El texto NO DEBE afirmar que sean del mismo autor: una agencia firma apps de muchos clientes.

**S03-R13.** NO DEBE proponerse por certificado cuando este sea público, la otra app sea del sistema o lo compartido no se pudo leer en alguna de las dos.

### Fuerza y confianza

**S03-R14.** Cada evidencia DEBE tener una raíz, una fuerza y la hipótesis que sostiene, según la [tabla cerrada](diseno.md#fuerza-de-cada-evidencia).

**S03-R15.** Las evidencias con la misma raíz en la misma app DEBEN contar una sola vez, con la mayor fuerza. En particular: los niveles de un acceso, la referencia de código que lo usa y las capacidades de S02 que sostiene. Las señales `cambio_permisos_*`, que no dicen qué acceso cambió, DEBEN ser `contexto`.

**S03-R16.** La confianza DEBE salir solo de la [tabla de combinaciones](diseno.md#tabla-de-combinaciones). NO DEBE expresarse en porcentaje.

**S03-R17.** El contexto NO DEBE cambiar la fila de la tabla, sea cual sea su cantidad.

**S03-R18.** Una evidencia determinante DEBE contar solo para la hipótesis que sostiene. Identificar una app de doble uso no la hace troyano.

**S03-R19.** Una señal `no_comprobable` NO DEBE sumar. La confianza DEBE calcularse con lo comprobado, y la cobertura DEBE indicar qué falta y a qué confianza llegaría si se comprobara. No tener una revisión anterior NO DEBE contar como algo que falta.

**S03-R20.** La confianza calculada NO DEBE cambiar la gravedad ni la guía, y NO DEBE rebajar la confianza declarada por una regla que se cumplió.

**S03-R21.** ACC-03 DEBE aportar dos raíces: accesibilidad y administración. Su origen fuera de Play es `contexto`.

### Límites

**S03-R22.** El número de nodos, relaciones y saltos DEBE tener un tope explícito. Al alcanzarlo, el grafo DEBE quedar `recortado` y conservar en este orden: apps con hallazgos, lo que esté unido a ellas a `max_saltos` o menos, apps con reglas sin comprobar y el resto, por orden de paquete.

**S03-R23.** Las mismas entradas, en cualquier orden, DEBEN dar el mismo grafo, byte a byte.

**S03-R24.** Un recorrido DEBE terminar aunque haya ciclos, por ejemplo dos apps que se instalaron entre sí.

**S03-R25.** El grafo NO DEBE guardarse ni salir del teléfono completo. El informe DEBE incluir solo los nodos unidos a un hallazgo. Compartir la tienda del teléfono no une a dos apps.

## Abusos posibles

| Abuso | Respuesta |
| --- | --- |
| Borrar el instalador tras instalar el troyano | Se recuerda si una revisión lo vio. Si nunca se vio, **no se puede reconstruir**: queda sin comprobar y avisa ACC-02. R05, R06 |
| Actualizarse a sí misma, o con el instalador de Android, para borrar a quien la trajo | Se conserva el primero que se vio. R05, R26, R27 |
| Cambiar la clave de firma para que se olvide a quien la trajo | Se conserva si la clave anterior autorizó el cambio. Si no, Android exige desinstalar. R09 |
| Instalar una app inocente con el nombre del instalador borrado | Exige el mismo certificado. R08 |
| Firmar muchas apps para llenar el grafo | Tope, con prioridad a las que tienen hallazgos. R22 |
| Firmar con una clave pública para culpar a otras | No se propone nada por certificado público. R13 |
| Repetir un mismo acceso por muchas vías para aparentar más pruebas | Una raíz cuenta una vez. R15 |

## Límites de Android

| Límite | Fuente | Comprobado |
| --- | --- | --- |
| Instalador e iniciador son `null` si quien instaló se desinstaló, y también para apps del sistema | [`InstallSourceInfo`](https://developer.android.com/reference/android/content/pm/InstallSourceInfo) | Documentación y emulador |
| La app que originó la instalación (por ejemplo el navegador) solo la ve quien tenga `INSTALL_PACKAGES`. **Qhawak no puede saber desde qué app se descargó** | Igual | Documentación |
| El iniciador es quien hizo la instalación **o la última actualización** | [`InstallSourceInfo`](https://developer.android.com/reference/android/content/pm/InstallSourceInfo) | Documentación |
| Hasta Android 10 no hay iniciador | [ADR 0005](../../docs/decisiones/0005-origen-y-tiendas.md) | Emulador |
| Con el instalador de Android de por medio, el iniciador es ese instalador, no quien descargó el archivo | [`InstallSourceInfo`](https://developer.android.com/reference/android/content/pm/InstallSourceInfo) | Documentación |
| Android no dice cuándo se concedió un acceso | Ninguna API pública encontrada | Sin fuente que lo niegue |
