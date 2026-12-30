# S04 · Cadenas de ataque

**En breve.** Cuenta el ataque como una historia: por dónde entró, qué consiguió y qué puede hacer ahora. Junta en un solo aviso las reglas que describen lo mismo y conserva el consejo más protector. Lo que no se vio se dice; no se rellena.

## Problema

Un troyano puede disparar varias reglas en dos apps. La persona recibe avisos sueltos y no sabe cuál atender ni si son el mismo problema. Además, entre dos revisiones no se sabe a qué hora pasó cada cosa.

## Alcance

- Cinco cadenas: instalador que trae un troyano, asistencia remota abusiva, app vigilante oculta, relé NFC y actualización que se vuelve peligrosa.
- Etapas, orden en el tiempo y agrupación de hallazgos.

## Fuera de alcance

- Detectar por sí sola: una cadena necesita al menos una regla que ya se haya cumplido.
- Atribuir el ataque a una persona, un grupo o una familia (S06).
- Afirmar que hubo fraude o robo: el motor ve capacidades, no hechos consumados.

## Requisitos

### Etapas

**S04-R01.** Una cadena DEBE describirse con estas etapas, y ninguna otra: entrada, engaño, obtención de accesos, control, ocultamiento, robo de códigos e instalación de otra app.

**S04-R02.** Cada etapa DEBE tener uno de estos estados: `observada`, `no_vista`, `no_comprobable` o `no_observable`. El engaño, salvo que otra capacidad lo mida, DEBE ser `no_observable`.

**S04-R03.** CUANDO dos señales solo se conozcan por un intervalo y los intervalos se crucen, el motor DEBE marcar su orden como «posible» y NO DEBE usarlo como evidencia determinante.

**S04-R04.** Cada etapa con técnica asignada DEBE citar un identificador de MITRE ATT&CK Mobile vigente en la versión fijada, y solo si su pareja de señal y técnica figura en la [tabla cerrada](diseno.md#técnicas). CUANDO ninguna describa lo observado, DEBE quedar sin técnica.

**S04-R05.** CUANDO falte una etapa, el texto DEBE decir cuál y por qué. NO DEBE describirla como ocurrida.

### Tiempo

**S04-R06.** Todo hecho DEBE tener un intervalo «no antes de / no después de», y cada extremo puede faltar.

**S04-R07.** La hora de concesión de un acceso DEBE quedar entre la última revisión en la que consta sin él y la primera en la que consta con él, aunque después haya otras. CUANDO la app se haya desinstalado y vuelto a instalar, NO DEBEN contar los accesos de la instalación anterior. CUANDO nunca constara sin él, el extremo inicial DEBE ser la fecha de instalación, si se conoce.

**S04-R08.** Un acceso `no_comprobable` en una revisión NO DEBE contar como «sin él».

**S04-R09.** CUANDO un hecho sea posterior a la revisión actual, contradiga un inventario completo anterior o tenga un intervalo invertido, sus dos extremos DEBEN quedar abiertos. CUANDO el instante de la revisión sea anterior al de la última, DEBEN quedar abiertos los de todos los hechos. En ambos casos el informe DEBE decir que el reloj no es fiable. El retroceso DEBE medirse con instantes, no con fechas sin zona horaria.

**S04-R10.** Un orden seguro contrario al de la cadena DEBE impedir reconocerla. NO DEBE ocultar, rebajar ni separar de su guía ningún hallazgo.

### Reconocimiento

**S04-R11.** Una cadena DEBE reconocerse solo si hay al menos un hallazgo de regla entre sus miembros y todas sus etapas obligatorias están `observada`.

**S04-R12.** CUANDO una etapa obligatoria sea `no_comprobable`, la cadena NO DEBE reconocerse, agrupar ni dar título. Los hallazgos DEBEN seguir igual y añadir una nota neutra con lo que no se pudo comprobar.

**S04-R13.** Una cadena reconocida DEBE llamarse «completa» solo si todas sus etapas observables están `observada`. Si no, DEBE llamarse «incompleta».

**S04-R14.** Los hechos de dos apps DEBEN unirse solo por una relación `instalo` del grafo. Compartir certificado, fecha o accesos NO DEBE unirlos.

**S04-R15.** CAD-01 DEBE reconocerse también cuando el instalador esté retirado y una revisión lo hubiera visto, y DEBE decir la fecha y que ya no está. NO DEBE afirmar quién lo quitó.

**S04-R16.** CUANDO nunca se vio al instalador, por ejemplo hasta Android 10, NO DEBE reconocerse CAD-01. El hallazgo DEBE decir «no se sabe quién la instaló», y ACC-02 DEBE conservar su gravedad alta y su guía prudente.

**S04-R17.** ACC-03 DEBE poder ser miembro de CAD-01 y CAD-05 como etapa de control. Pertenecer a una cadena NO DEBE convertirla en espionaje ni en troyano.

**S04-R18.** Que una app identificada de doble uso o de supervisión forme parte de una cadena NO DEBE cambiar su clasificación.

### Agrupación

**S04-R19.** Los hallazgos de una misma cadena DEBEN presentarse como uno solo. El informe DEBE contener la lista completa de miembros, incluidos los que otra regla sustituyó.

**S04-R20.** La gravedad del grupo DEBE ser la mayor de sus miembros. NO DEBE superarla.

**S04-R21.** El grupo DEBE entregar la guía de cada miembro y la **unión de los pasos de protección** de todos, contando las reglas sin comprobar de los miembros, en el [orden fijado](diseno.md#unión-de-pasos). CUANDO algún miembro pida cortar la conexión y llamar al banco, los dos pasos DEBEN estar en la unión, aunque la guía combinada sea la prudente. CUANDO la unión pida no desinstalar, DEBE llevar el aviso de que quien vigila podría notarlo. Lo pendiente de quien instaló y no tiene hallazgos queda en su propia ficha. Los pasos de reconocer o conservar NO DEBEN entrar en la unión: van junto a su app.

**S04-R22.** Agrupar NO DEBE abrir la pantalla P11. Solo la abre un miembro clasificado como `software_espia`.

**S04-R23.** Un hallazgo que pertenezca a varias cadenas DEBE aparecer una sola vez: las cadenas que compartan un hallazgo forman un único grupo.

**S04-R24.** El tope de miembros visibles DEBE afectar solo a la presentación. DEBE quedar visible al menos un miembro por cada clasificación y cada guía presentes, y DEBE decirse cuántos más hay. NO DEBE afectar a la gravedad, la guía ni la lista completa del informe.

**S04-R25.** Todo hallazgo que no pertenezca a una cadena DEBE seguir en el informe sin cambios.

**S04-R28.** El título del grupo DEBE hablar de la app señalada, empezar por «posible» si no es neutro y salir de la clasificación del miembro de mayor gravedad. CUANDO empaten varias clasificaciones, DEBE nombrarlas todas. CUANDO todos sean `revisar` o `doble_uso`, DEBE ser neutro, por ejemplo «Una app instaló otra que tiene un control amplio». NO DEBE acusar a la app que instaló.

**S04-R29.** Pertenecer a un grupo NO DEBE atribuir a una app sin hallazgo propio, como la que instaló a otra, ninguna gravedad ni clasificación. El texto DEBE decir que no se encontró nada en ella por sí misma.

### Publicación

**S04-R26.** Toda cadena DEBE nacer `experimental` y NO DEBE aplicarse en publicación. Apagarla DEBE dejar el informe igual que hoy.

**S04-R30.** Un dato del teléfono que guarde relación con la cadena DEBE ir aparte, en `contexto`. NO DEBE completar etapas ni cambiar gravedad, título u orden. Cuáles son, en [S08](../S08-estado-del-dispositivo/diseno.md).

**S04-R27.** Las mismas entradas, en cualquier orden, DEBEN dar los mismos grupos, byte a byte.

## Abusos posibles

| Abuso | Respuesta |
| --- | --- |
| Hacer que el troyano arrastre a una app inocente al grupo | Solo une `instalo`, que fija Android. La inocente no recibe hallazgo. R14 |
| Provocar un orden contrario moviendo el reloj y devolviéndolo a su hora | Los hechos en el futuro o contradichos por un inventario quedan sin extremos. R09. Un cambio pequeño y coherente **no se detecta** |
| Romper una etapa para que no se cuente la historia | Las reglas avisan igual. La cadena solo explica. R10, R25 |
| Hacer que la app que instala parezca espía, para que el troyano pierda el consejo de cortar la conexión | La guía combinada prudente no lo incluye, así que se entrega además la unión de los pasos. R21 |
| Instalar cientos de apps señaladas para esconder la importante | Siempre se ve una por clasificación y por guía. R24 |
| Actualizarse a sí misma para borrar el rastro de quien la instaló | La línea base conserva al primer iniciador adverso. S03-R26 |
| Leer la tarjeta de la víctima en vez de emular otra | **No se detecta**: NFC-01 solo mira la emulación. Límite declarado en CAD-04 |
| Esperar semanas antes de usar los accesos | El orden sigue siendo válido: no hay ventana máxima de tiempo |

## Límites de Android

| Límite | Fuente | Comprobado |
| --- | --- | --- |
| `firstInstallTime` y `lastUpdateTime` usan el reloj del teléfono, que la persona o la red pueden cambiar | [`PackageInfo`](https://developer.android.com/reference/android/content/pm/PackageInfo) y [`System.currentTimeMillis`](https://developer.android.com/reference/java/lang/System#currentTimeMillis()) | Documentación |
| No se sabe desde qué app se descargó un APK | [`InstallSourceInfo`](https://developer.android.com/reference/android/content/pm/InstallSourceInfo) | Documentación |
| La llamada, el mensaje o la web que engañó a la persona no se ven | No hay lectura prevista de llamadas ni mensajes | Decisión propia: no se pedirán esos permisos |
| Los identificadores citados están vigentes en ATT&CK Mobile 20.2, publicada el 2026-12-23 | [Datos de MITRE](https://github.com/mitre-attack/attack-stix-data) | Comprobado el 2026-12-28 |
