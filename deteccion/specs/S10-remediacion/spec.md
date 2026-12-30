# S10 · Remediación guiada

**En breve.** Lleva a la persona, paso a paso, desde el aviso hasta comprobar que la app ya no está. Ella confirma cada acción; Qhawak solo abre la pantalla correcta y mira el resultado. Con posible espionaje, el primer paso es pedir ayuda desde otro teléfono, nunca desinstalar.

## Problema

El motor ya tiene una [máquina de respuesta](../../docs/respuesta-a-incidentes.md), pero solo dice qué toca. Falta cómo se hace en cada versión de Android, qué pasa si la pantalla no existe, si la app se resiste o si son dos apps a la vez.

## Alcance

- Planes por tipo de hallazgo, sobre la máquina que ya existe.
- Acción del sistema, alternativa, comprobación y fallo de cada paso.
- Casos difíciles y contrato para que el MDM suspenda una app.

## Fuera de alcance

- Pantallas y textos finales: son de la app.
- Buscar restos después de retirar: es S11.
- Implementar el MDM.
- Teléfonos de ayuda y del banco: deben salir de fuentes oficiales y siguen pendientes.

## Requisitos

Los marcados **[app]** solo se pueden probar con la interfaz y se verifican en S13.

### Reglas generales

**S10-R01.** Qhawak NO DEBE desinstalar, quitar accesos ni pulsar nada por la persona. Cada acción DEBE empezar con su confirmación y terminar en una pantalla de Android.

**S10-R02.** El primer paso DEBE salir de la clasificación y la guía del hallazgo:

| Hallazgo | Primer paso | Después |
| --- | --- | --- |
| Guía `cortar_conexion_y_llamar_al_banco` | Cortar la conexión y llamar al banco desde otro teléfono | Retirar accesos, desinstalar, comprobar y cambiar claves desde otro equipo |
| `software_espia` o `app_de_supervision` | Pedir ayuda desde otro teléfono, sin desinstalar | Decidir con apoyo cuándo actuar |
| Guía `prudente` | No usar banca ni escribir claves; revisar cuentas desde otro teléfono | Pedir ayuda |
| `suplantacion` | Pedir ayuda, y también cortar la conexión y llamar al banco. **No se pregunta si la reconoce:** quien instaló una copia de su banco cree que sí | Lo mismo que un troyano |
| `doble_uso`, o `revisar` con otra guía, como ACC-01 y ACC-03 | Preguntar si la reconoce, con R32 | Conservar o pedir ayuda |
| `configuracion_de_riesgo`, que no señala a una app | Explicar el riesgo | Abrir el ajuste y comprobar |

**S10-R03.** Una app identificada como de supervisión (ESP-04) DEBE empezar por pedir ayuda, como hoy. Preguntar si la reconoce puede hacerse después, nunca antes.

**S10-R04.** NINGÚN plan DEBE empezar por desinstalar ni por retirar accesos.

**S10-R05.** CUANDO un caso reúna troyano y espionaje, aunque uno esté sin comprobar, el plan DEBE pedir ayuda y también cortar la conexión y llamar al banco. La persona DEBE poder hacer los dos últimos sin esperar la ayuda.

**S10-R06.** CUANDO la persona no reconozca una app, o no esté segura, el plan DEBE pasar a pedir ayuda.

**S10-R07.** Pedir ayuda DEBE estar disponible en todos los pasos.

**S10-R32.** Antes de aceptar «la reconozco», el plan DEBE preguntar si alguien pidió instalarla o está conectado ahora, y quién. CUANDO sea un desconocido, el banco, soporte o no esté segura, DEBE pasar a cortar la conexión, llamar al banco y pedir ayuda. CUANDO sea alguien que conoce, DEBE pasar primero a pedir ayuda, sin cortar la conexión. En esos casos NO DEBE cerrarlo. Conservar una app, en cualquier paso, DEBE hacer antes la misma pregunta. CUANDO la guiara un desconocido, no esté segura o hubiera alguien conectado, NO DEBE poder conservarla ella sola: el caso lo cierra Seguridad. CUANDO fuera alguien que conoce o su trabajo, solo después de recibir ayuda.

**S10-R33.** CUANDO la persona diga que no tiene otro teléfono, el plan DEBE ofrecer otra vía: uno prestado, una agencia o alguien de confianza. NO DEBE sugerir usar el banco ni cambiar claves en este. Con la ayuda ya recibida, NO DEBE impedir seguir.

**S10-R34.** CUANDO haya posible espionaje, vigilancia, supervisión, doble uso o se llegue por R32, el plan DEBE avisar, antes de cortar la conexión y antes de retirar accesos, de que otra persona podría notarlo, y preguntar si teme por su seguridad. CUANDO la persona tema o no responda, DEBE proponer primero pedir ayuda y, si hay posible troyano, llamar al banco, todo desde otro teléfono y sin tocar este. Cortar la conexión DEBE seguir a la vista, en último lugar: puede haber alguien conectado ahora. Un posible troyano sin nada más no pregunta. CUANDO pueda haber un troyano, DEBE preguntar también si hay alguien al teléfono o manejando la pantalla, y decir que cuelgue. Que teme NO DEBE quedar guardado: solo que no teme.

### Retirar y desinstalar

**S10-R08.** Los accesos DEBEN retirarse en este orden: accesibilidad, administrador, notificaciones y superposición. Los que la app no tenga se omiten. Uno `no_comprobable` DEBE mostrarse como «compruébalo tú», no omitirse. Antes de quitar la accesibilidad, DEBE avisar a quien use la app para leer la pantalla o manejar el teléfono de que no la apague.

**S10-R09.** Cada paso DEBE tener acción del sistema, alternativa, comprobación y qué hacer si falla, según la [tabla de pasos](diseno.md#pasos). Un paso sin los cuatro datos NO DEBE compilar.

**S10-R10.** CUANDO ninguna pantalla del sistema responda a la acción ni a su alternativa, el paso DEBE dar las indicaciones por escrito y ofrecer ayuda. NO DEBE darse por hecho.

**S10-R11.** Antes de abrir una pantalla, la app DEBE comprobar que la atiende una app del sistema y abrir ese componente concreto. Si la atiende otra, DEBE usar la alternativa.

**S10-R12.** Un paso comprobable DEBE completarse solo con lo que se observa en el teléfono. Uno no comprobable DEBE completarse con la palabra de la persona y quedar anotado así.

**S10-R13.** CUANDO la app siga siendo administradora, el plan NO DEBE ofrecer desinstalarla: Android lo rechaza. DEBE volver al paso del administrador.

**S10-R14.** Cerrar el diálogo de desinstalación NO DEBE contar como retirada. Solo cuenta que la app falte en un inventario completo. CUANDO no se pueda comprobar, la persona DEBE poder decir que la desinstaló y seguir hasta cambiar las claves; el caso termina como «sin comprobar», nunca como retirada. CUANDO el teléfono tenga dueño del dispositivo o del perfil, su ausencia DEBE valer `no_comprobable` salvo que la persona confirme que la desinstaló: la administración puede ocultar apps.

### Casos difíciles

**S10-R15.** El plan DEBE reconocer estos casos y tener una salida para cada uno: la app cierra Ajustes, es administradora, es dueña del dispositivo o del perfil, viene preinstalada, puede estar en otro perfil o se reinstala. La salida está en la [tabla de casos](diseno.md#casos-difíciles).

**S10-R16.** Al tercer intento fallido, o en un caso sin salida en el teléfono, el plan DEBE quedar `bloqueada` y pasar a pedir ayuda.

**S10-R17.** El modo seguro y el restablecimiento de fábrica DEBEN ofrecerse solo tras quedar `bloqueada` y con ayuda de Seguridad ya recibida. El segundo DEBE advertir que borra los datos y que restaurar una copia puede devolver la app.

**S10-R18.** CUANDO una app retirada vuelva a aparecer, el caso DEBE reabrirse, aunque hoy ninguna regla la señale, salvo que su firma sea otra, y el plan DEBE incluir la app que la instaló, si el grafo la conoce.

**S10-R35.** Mientras un caso esté `bloqueada`, DEBE seguir visible el consejo de no usar el banco en este teléfono y, si hay posible troyano, de mantenerlo sin conexión, si ya la cortó. También DEBE verse el de cambiar las claves desde otro teléfono, igual que al cerrarse porque Seguridad se encarga: por esos caminos no se llega al paso que lo pide.

**S10-R36.** La app NO DEBE publicarse con los planes de S10 sin al menos un canal de ayuda verificado por Seguridad. Esta condición NO DEBE bloquear la publicación de reglas ni indicadores. Mientras no haya canal, DEBEN seguir valiendo las guías de hoy.

### Varias apps

**S10-R19.** CUANDO un grupo de S04 tenga varias apps, cada una DEBE conservar su caso, y el plan DEBE ordenar los pasos: primero los de proteger a la persona, una sola vez; después los accesos de todas; después desinstalar la que instala, si tiene hallazgo propio; y al final las demás.

**S10-R20.** Un instalador con hallazgo propio DEBE tener su caso, aunque la persona lo reconozca. Un instalador sin hallazgo propio NO DEBE recibir un plan de retirada automático. DEBE preguntarse si la persona lo reconoce. CUANDO no lo reconozca o no esté segura, el plan DEBE pedir ayuda y ofrecer quitarle el permiso de instalar apps **antes** de desinstalar la otra.

**S10-R21.** CUANDO el instalador ya no esté, el plan DEBE decirlo y NO DEBE dar el caso por resuelto por eso.

### Estado y evidencia

**S10-R22.** Cada cambio de paso DEBE guardarse antes de mostrarse, salvo que la persona haya elegido no guardar nada (R23). Al volver, el plan DEBE continuar y mirar otra vez el teléfono.

**S10-R23.** Entregar evidencia a Seguridad DEBE ser opcional. Saltarla NO DEBE bloquear ningún paso, y un dato nuevo NO DEBE volver a pedirla ni repetir la retirada de accesos. Sin evidencia, el caso DEBE guardar solo lo imprescindible para continuar y reabrirse: paquete, certificados, paso, versión, accesos vistos e identificadores de las reglas. CUANDO haya posible espionaje, vigilancia o supervisión, DEBE avisar **antes de crear el caso** de lo que guarda y de que otra persona podría verlo en este teléfono, y permitir seguir los consejos sin guardar el caso. CUANDO un caso ya guardado pase a pedir ayuda, DEBE avisarlo entonces y dejar borrarlo.

**S10-R24.** La persona DEBE poder borrar el caso en cualquier momento.

**S10-R25.** «Recuperar» DEBE recomendar cambiar las claves desde otro equipo y reconectar el teléfono solo después. El cierre se refiere a esa app. NO DEBE decir que el teléfono está limpio.

**S10-R26.** **[app]** Las pantallas de Qhawak DEBEN impedir capturas y ventanas superpuestas donde Android lo permita, y sus avisos NO DEBEN revelar el motivo. Esa protección NO DEBE describirse como válida para Ajustes ni para el diálogo de desinstalar, que son de Android.

**S10-R27.** Abandonar el plan NO DEBE reducir la gravedad ni ocultar el aviso.

### Equipos administrados

**S10-R28.** El contrato del MDM DEBE pedir la suspensión de una app concreta, por paquete y certificado, con caso, motivo cerrado y caducidad. NO DEBE incluir el inventario. DEBE prever la respuesta `es_administradora`, porque Android no permite suspender una app que administra el dispositivo.

**S10-R29.** CUANDO haya posible espionaje o el caso sea ambiguo, la solicitud DEBE llevar la referencia de una decisión de Seguridad que el receptor pueda comprobar, porque suspender la app también puede alertar a quien vigila. Una afirmación de quien la envía NO DEBE bastar.

**S10-R30.** Una respuesta del MDM NO DEBE completar un paso por sí sola: DEBE comprobarse en el teléfono.

**S10-R31.** Mientras no exista integración, el contrato DEBE quedar sin implementar y ninguna pantalla DEBE ofrecerlo.

## Abusos posibles

| Abuso | Respuesta |
| --- | --- |
| La app maliciosa se ofrece como «Ajustes» para recibir la acción | Solo se abre un componente del sistema. R11 |
| Cierra Ajustes o pulsa «Atrás» con accesibilidad | Cuenta como intento fallido, y al tercero se pide ayuda. R15, R16 |
| Dibuja encima un botón falso | Se protegen solo las pantallas de Qhawak, desde Android 12 frente a ventanas de otras apps. R26. **Un troyano con accesibilidad puede tapar Ajustes o pulsar en él**: por eso se retira primero la accesibilidad y al tercer fallo se pide ayuda |
| Convencer a la persona, por teléfono, de que responda «la reconozco» | Pregunta por quién pidió instalarla. R32. Si la siguen guiando y miente, **el plan no puede saberlo** |
| Quien vigila lee el caso | Evidencia opcional, textos neutros y borrado. R23, R24, R26 |
| Reinstalarse tras retirarla | Se reabre y se revisa el instalador. R18 |
| Simular que ya no está | Se comprueba con el inventario. Si es incompleto o hay dueño del dispositivo, no se da por retirada. R14 |
| Usar el MDM para callar a la víctima | Exige a Seguridad si hay espionaje. R29 |

## Límites de Android

| Límite | Fuente | Comprobado |
| --- | --- | --- |
| Ninguna acción pública abre la ficha de un servicio de accesibilidad: es del sistema y, desde Android 10, exige un permiso reservado. Solo se puede abrir la lista | [`Settings.java`](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/android16-release/core/java/android/provider/Settings.java) y [manifiesto de Ajustes](https://android.googlesource.com/platform/packages/apps/Settings/+/refs/heads/android16-release/AndroidManifest.xml) | AOSP 8, 10, 11, 13 y 16 |
| No hay acción pública para los administradores. AOSP exporta `com.android.settings/.DeviceAdminSettings` en 8, 10, 11, 13 y 16 | Manifiesto de Ajustes | AOSP. Falta en cada fabricante |
| La ficha de notificaciones existe desde API 30. Antes, solo la lista, desde API 22 | [`Settings`](https://developer.android.com/reference/android/provider/Settings) | Documentación y AOSP |
| La superposición admite el paquete solo hasta Android 10. Desde el 11 abre la lista | Igual | Documentación |
| Toda acción de Ajustes puede faltar en un equipo | Igual | Documentación |
| Pedir la desinstalación exige `REQUEST_DELETE_PACKAGES` a las apps para Android 9 o posterior | [`UninstallerActivity`](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/android16-release/packages/PackageInstaller/src/com/android/packageinstaller/UninstallerActivity.java) | AOSP 16 |
| Android no desinstala una app que sea administradora activa | [`DeletePackageHelper`](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/android16-release/services/core/java/com/android/server/pm/DeletePackageHelper.java) | AOSP 16 |
| La dueña del dispositivo no se puede desactivar ni desinstalar | [`DevicePolicyManager`](https://developer.android.com/reference/android/app/admin/DevicePolicyManager) | Documentación |
| No se pueden suspender, entre otras, las apps administradoras ni el lanzador activo | Igual, `setPackagesSuspended` | Documentación |
| Cómo se ve en el inventario una app archivada, desde Android 15 | *Sin comprobar* | Pendiente |
| Solo la propia app puede retirarse como administradora por código | Igual, `removeActiveAdmin` | Documentación |
| Una app puede mostrar un aviso cuando se le quita la administración | [`DeviceAdminReceiver`](https://developer.android.com/reference/android/app/admin/DeviceAdminReceiver) | Documentación |
| `setHideOverlayWindows` existe desde API 31, exige `HIDE_OVERLAY_WINDOWS` y vale solo para la ventana propia. No se ha comprobado si alcanza a las ventanas de accesibilidad | [`Window`](https://developer.android.com/reference/android/view/Window) | Documentación |
| El restablecimiento borra todos los datos del teléfono | [Ayuda de Android](https://support.google.com/android/answer/6088915) | Documentación |
| El modo seguro, su acceso y su efecto cambian por fabricante | *Sin fuente oficial comprobada* | Pendiente: no se redactan instrucciones hasta tenerla |
