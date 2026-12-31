# Modelo de amenazas del motor y del paquete de reglas

**En breve.** Quién puede engañar al motor, cómo y qué lo impide. Incluye la conexión con la app de desarrollo. Las filas marcadas *pendiente* no protegen todavía.

## Qué se protege

El resultado de la revisión, el inventario de apps, la línea base, los casos de respuesta y las reglas. También a la persona: un aviso visible o una desinstalación apresurada puede ponerla en riesgo si la espía alguien cercano.

## Límites de confianza

1. **App observada → recolector.** Etiqueta, manifiesto y nombres los elige un posible atacante.
2. **Recolector → núcleo.** JSON por la frontera nativa.
3. **Almacenamiento → núcleo.** La línea base puede estar dañada o alterada.
4. **Distribución → núcleo.** Los paquetes de reglas y de indicadores pueden llegar alterados.
5. **Fuente pública → compilación.** Los indicadores los escriben terceros.

```mermaid
flowchart LR
    accTitle: Flujo de datos y límites de confianza
    accDescr: Las apps observadas y las fuentes públicas no son de confianza. Sus datos cruzan un límite antes de entrar en Kotlin y Rust. Lo guardado en el teléfono cruza otro al volver a leerse.
    subgraph hostil["Sin confianza"]
        A["Apps instaladas"]
        F["Fuentes públicas"]
    end
    subgraph telefono["Qhawak, en el teléfono"]
        K["Recolector"] -->|"2"| R["Núcleo Rust"]
        R --> U["Pantallas"]
    end
    subgraph guardado["Almacenamiento privado"]
        G["Línea base, casos<br/>y revisión"]
    end
    subgraph compilacion["Compilación"]
        P["Paquete de reglas"]
    end
    A -->|"1"| K
    G <-->|"3"| R
    P -->|"4"| R
    F -->|"5"| P
```

*Qué mirar: cada número es un límite de la lista anterior. Todo lo que lo cruza se comprueba al entrar.*

## STRIDE

| Amenaza | Ejemplo | Control | Estado |
| --- | --- | --- | --- |
| Suplantación | Una app usa el nombre de paquete de otra | Una app de espionaje solo se confirma con paquete y certificado de la misma familia | Existe. Imitar a una entidad: construido y apagado, falta la lista |
| Suplantación | Una app dice venir de Google Play o de una tienda | El iniciador debe confirmarlo. La tienda, además, por certificado o por el sistema | Existe desde Android 11 |
| Suplantación | Un paquete de reglas falso | Solo se acepta el incluido en la app, por su SHA-256, o uno firmado con Ed25519 por una clave conocida. Hoy no hay ninguna, así que se rechaza todo lo de fuera | Existe |
| Manipulación | Reglas alteradas para ocultar un hallazgo | La firma se comprueba antes de analizar. Además se rechazan reglas inválidas, ciclos de sustitución y formas no canónicas. **La app debe abrir las reglas siempre con `motor::abrir`** | Existe. El CI comprueba que el paquete incluido sale del repositorio |
| Manipulación | Un cambio en la fuente pública añade una app legítima | Commit y hash fijados, importación estricta. Actualizar exige revisar el cambio | Parcial: un dato erróneo bien formado se importa |
| Manipulación | Una regla leve que oculta otra grave | El validador rechaza esa sustitución | Existe |
| Manipulación | Volver a un paquete antiguo | La versión solo crece y una marca aparte lo recuerda. Con root se puede volver a otro firmado, si es más nuevo que el incluido, borrando también la marca: riesgo aceptado | Existe en el motor. Almacén de Android: *pendiente* |
| Manipulación | Robo de la clave que firma | Custodia fuera del repositorio y del CI, dos personas, rotación con la app. [Procedimiento](claves-de-reglas.md) | *Pendiente*: sin aprobar y sin clave |
| Manipulación | Un caso guardado se edita para saltarse pasos | Solo se acepta la forma canónica y coherente. Una edición coherente no se detecta | Parcial |
| Suplantación | Una app se ofrece como pantalla de Ajustes para recibir el paso | Solo se abre un componente que venía con el teléfono, por su nombre completo | Existe |
| Manipulación | Una llamada falsa convence a la víctima de decir «la reconozco» | Se pregunta quién se la pidió. Si la siguen guiando y miente, no se puede saber | Parcial |
| Manipulación | La app simula que se fue, o deja otra | La comprobación posterior mira la lista completa, los accesos a su nombre, la firma y quién instaló a quién. Si falta un dato, no dice «resuelto» | Existe en el motor |
| Divulgación | Quien controla el teléfono ve que la persona pidió ayuda | Si puede haber alguien vigilando, no se guarda nada sin avisar antes. El caso guarda lo mínimo y se puede borrar. La interfaz no debe mostrar avisos visibles | Núcleo: existe. Interfaz: *pendiente* |
| Manipulación | Línea base truncada o editada | Un archivo no canónico cuenta como dañado. Una edición canónica no se detecta | Parcial |
| Denegación | Una versión demasiado alta firmada por error bloquea las siguientes | La herramienta exige la siguiente o dos aprobaciones firmadas. Se recupera con una actualización de la app | Existe. Sin aprobadores nombrados: no hay excepciones |
| Repudio | No se sabe qué regla causó un aviso | Cada hallazgo incluye regla, versión, versión del conjunto y señales | Existe |
| Divulgación | Nombres de apps en registros | Los errores indican campo y posición, nunca el valor. El núcleo no escribe registros ni usa la red | Existe |
| Divulgación | El archivo para Seguridad cuenta de más | Una sola app, sin respuestas de la persona ni nada que las delate. Se ve entero antes de existir y no se guarda | Motor: existe. Interfaz: *pendiente* |
| Suplantación | Un falso soporte pide a la persona ese archivo | No se ofrece sin un canal de Seguridad comprobado, y el aviso dice que nadie debería pedirlo. No se puede impedir | Parcial |
| Denegación | Un icono enorme agota la memoria al leerlo | No se lee si no hay lista. Antes de activarlo, leerlos en un proceso aparte: uno enorme puede cerrar el proceso. *Sin probar con uno hostil* | *Pendiente* |
| Divulgación | La app señalada ve la pantalla mientras se exporta su informe | Aviso de hacerlo desde otro teléfono. No se puede impedir | Parcial |
| Divulgación | Copia de seguridad con la línea base | Se guarda en `noBackupFilesDir`, que Android excluye de copias y transferencias | Existe |
| Divulgación | La exportación de mediciones sale del laboratorio | App aparte, `testOnly`, por ADB, a su almacenamiento privado, sin el inventario y con un máximo de apps. El CI comprueba que la biblioteca no la incluye | Existe |
| Denegación | Una app hace fallar la lectura de todas | Cada dato se lee por separado y su fallo, incluida la falta de memoria, queda `no_comprobable`. La etiqueta se lee al final. El CI lo prueba con APK sin código. Si aun así una etiqueta cerrara el proceso, la app repite la revisión sin etiquetas | Existe. La lista de la app dibuja iconos por su cuenta y no está cubierta. En emulador, una etiqueta de 120 millones de letras no cerró el proceso: queda recortada o sin leer. Desde Android 15 el sistema ya no la instala |
| Denegación | Una app hace que Android entregue cortada la lista de las demás | Se cruza con una segunda lista | Existe |
| Denegación | JSON enorme, anidado o con miles de elementos | Límite de bytes antes de analizar, límites por lista, condiciones de profundidad 6 y 64 nodos | Existe |
| Denegación | Una observación rechazada deja una app sin revisar | Las demás se revisan, y un aviso dice que falta una | Existe |
| Manipulación | Otra app tapa Qhawak, usa accesibilidad o la depura durante una acción sensible | Se avisa. Con la ventana tapada, tres acciones no se ejecutan. Son avisos, no garantías. Un depurador nativo puede no verse | Motor y recolector: existe. App: *pendiente* |
| Manipulación | Una copia de Qhawak firmada por otro | Se compara su certificado con el esperado. Quien modifica la app también puede quitar esa comprobación | Existe. Certificado de publicación: *pendiente* |
| Manipulación | Reloj movido para falsear la historia | Se compara con las fechas de Android y con la última lectura de cada app. Si no cuadran, se avisa y no se afirma el orden | Existe |
| Manipulación | Una caché vieja o editada tranquiliza | Depende de la app, su fecha y versión, las reglas, los límites y el motor. Si algo no coincide, se analiza otra vez. Una edición coherente no se detecta | Parcial |
| Denegación | Apps que agotan siempre su tiempo impiden analizar las demás | Límite por app, y turno detrás de las de igual riesgo. Con poco tiempo total puede no terminar nunca, y se dice qué falta | Parcial |
| Denegación | Una revisión cortada reemplaza a la última completa | Solo la reemplaza una que leyó todas las apps | Existe |
| Elevación | Fallo de memoria al leer datos hostiles | Crates propios con `forbid(unsafe_code)`. Fuzzing de contrato, línea base, caché, casos, firma, reglas, indicadores y YAML | Existe |

## Evasión

- **Provocar lecturas fallidas.** No reduce la gravedad: la regla queda sin comprobar con su gravedad completa.
- **Provocar un rechazo del contrato.** Un nombre visible de más de 200 caracteres invalida la observación. El recolector lo recorta y sustituye los caracteres rotos. También descarta instaladores con un nombre inválido.
- **Hacerse pasar por app del sistema o gestionada.** `salvo` confía en esas señales. El recolector toma la primera de `FLAG_SYSTEM`, que la app no controla. La segunda nunca la afirma, porque con ADB se puede nombrar dueña del dispositivo a una app espía: la regla avisa igual y anota que ese dato no se comprobó.
- **Ocultar el servicio de accesibilidad.** En Android 8 a 13 basta con no declarar su tipo de respuesta para salir de la lista pública. El recolector lo cruza con Ajustes.
- **Instalarse por ADB en Android 11 a 13.** No queda iniciador, así que ESP-02, TRO-01 y TRO-02 quedan pendientes. ACC-02, experimental, avisa «por revisar».
- **Declarar Google Play como instalador.** `adb install -i` lo permite. Desde Android 11 el iniciador lo delata y el origen pasa a ser «otro». Si no hay iniciador, el origen queda sin comprobar. Ver [0005](decisiones/0005-origen-y-tiendas.md).
- **Volver a firmar o renombrar la app.** Cambiar el certificado o el paquete evita ESP-01. Con solo uno de los dos queda ESP-03, ESP-06 o ESP-07, y en laboratorio ESP-08; con ambos, las reglas de comportamiento, que aún son experimentales.
- **Usar una app de doble uso para vigilar.** No abre P11: da DOB-01, que pide decir si la reconoce. ESP-02 y TRO-01 siguen aplicando.
- **Conservar el icono.** Evita ESP-02. Las demás no dependen de él.
- **Que un instalador malicioso se desinstale después.** Android calla entonces quién instaló la app. Si una revisión anterior vio que venía de fuera de Play, las reglas mantienen su gravedad. Si nunca se vio, avisa ACC-02, alta y experimental, con la guía prudente, y las demás quedan pendientes. Ver [0005](decisiones/0005-origen-y-tiendas.md).
- **Accesibilidad y administración, con icono y sin leer códigos.** Si el origen consta fuera de Play, pregunta ACC-03, experimental. Si está en duda, avisa ACC-02.
- **No declarar la superposición.** Evita TRO-01 y ACC-01. TRO-02, experimental, lo cubre si la app no viene de Play.
- **Venir preinstalada.** Descarta las reglas de comportamiento. El informe lo muestra en `reglas_excluidas`.
- **Usar un nombre de paquete raro.** El contrato admite todo lo que Android instala. Los catálogos propios siguen exigiendo la forma habitual.
- **Declararse biblioteca desde Android 13.** Android niega su ficha a las demás apps. El recolector la detecta por sus accesos y componentes, también si es un teclado o emula una tarjeta, y la observa con lo que se pueda leer. **Una sin ninguno de los rastros que busca solo suma en `sinFicha`** y no se compara con los indicadores.
- **Superar el máximo de 2000 apps.** La revisión devuelve error, no un resultado parcial.

- **Repartir el ataque entre varias apps.** Las cadenas unen a quien instaló con lo instalado, si Android lo dice o se vio antes. Cada app conserva su propio aviso. Dos apps sin relación visible no se unen.
- **Quitar el icono después.** Si una revisión anterior la vio con icono, se dice y desde cuándo. Si nunca se vio, no se sabe.
- **Reinstalarse.** Los accesos de la instalación anterior ya no cuentan para el orden. El aviso de hoy no cambia.

Al menos dos formas de evadir cada regla, con su resultado, en el campo `evasiones` de cada [archivo de regla](../reglas/README.md). Lo que probaron los revisores, en la [entrega 3](revision-entrega-3.md).

## Fuera de alcance

Un sistema comprometido con root puede falsear cualquier lectura. El motor no lo impide ni garantiza un teléfono limpio.
