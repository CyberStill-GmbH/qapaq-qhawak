# S02 · Perfil de capacidades

**En breve.** Traduce permisos y accesos técnicos a ocho frases que se entienden: leer la pantalla, tocar por la persona, interceptar códigos, cubrir otras apps, instalar apps, impedir su retirada, ocultarse y usar NFC. Dice si cada una está pedida, concedida o activa, y con qué evidencia. No es una alerta: describe.

## Problema

«Tiene `BIND_ACCESSIBILITY_SERVICE`» no le dice nada a una persona, y tampoco distingue un lector de pantalla de un troyano que solo vigila bancos. Android permite saber más: qué puede hacer el servicio, qué eventos recibe y de qué apps.

## Alcance

- Las ocho capacidades, en cuatro estados: declarado, concedido, activo y no comprobable.
- El detalle de cada servicio de accesibilidad y de NFC.
- El origen de la app, el de hoy y el recordado, como contexto del perfil.

## Fuera de alcance

- Decidir si la app es maliciosa. Eso es de las reglas.
- Saber si la app **usó** la capacidad.
- La lista de bancos: llega con la aprobación de apps protegidas (S05). Sin ella, R10 informa cuántas apps vigila y si son todas, no si son bancos.

## Requisitos

### Capacidades

**S02-R01.** El perfil DEBE contener siempre las ocho capacidades, cada una con su nivel más alto comprobado y sus evidencias.

**S02-R02.** CUANDO una evidencia necesaria para un nivel no se pudo leer, ese nivel DEBE valer `no_comprobable`. NO DEBE valer `ausente` ni ocultarse.

**S02-R03.** Una capacidad DEBE calcularse solo con estas fuentes:

| Capacidad | Declarada | Concedida | Activa |
| --- | --- | --- | --- |
| `leer_pantalla` | Servicio de accesibilidad con `canRetrieveWindowContent` o `canTakeScreenshot`. Con cualquier aviso, o si actúa como teclado, **parcial**: casi todos traen texto | Servicio autorizado en Ajustes | Igual que declarada, con el servicio enlazado |
| `tocar_por_la_persona` | Servicio de accesibilidad con `canPerformGestures` o `canRetrieveWindowContent`. Con cualquier otro, **parcial**: solo Atrás, Inicio y similares | Igual | Igual que declarada, con el servicio enlazado |
| `interceptar_codigos` | Permiso de SMS, servicio de notificaciones, o servicio de accesibilidad con contenido de ventana, captura, avisos de texto o de notificación, o modo teclado. Con otros avisos, **parcial** | Alguno concedido | Notificaciones activas, o ese servicio de accesibilidad enlazado |
| `cubrir_otras_apps` | `SYSTEM_ALERT_WINDOW`, o servicio de accesibilidad | Acceso concedido, o servicio autorizado | Accesibilidad activa. La superposición sola no se puede comprobar |
| `instalar_apps` | `REQUEST_INSTALL_PACKAGES` | Acceso concedido | No se puede comprobar |
| `impedir_su_retirada` | Receptor de administrador, o servicio de accesibilidad | Administrador activo, o servicio autorizado | Administrador activo, o **cualquier** servicio de accesibilidad enlazado |
| `ocultarse` | `no_aplica` | `no_aplica` | Sin icono visible. `no_aplica` si es del sistema |
| `usar_nfc`: emular una tarjeta | Servicio con `BIND_NFC_SERVICE` | `no_aplica`: Android no pide permiso a la persona | No se puede comprobar |
| `usar_nfc`: leer una tarjeta | Permiso `NFC` | `no_aplica` | No se puede comprobar |

- `canRetrieveWindowContent` permite también pulsar botones con `performAction`, aunque la app no pida gestos. Por eso cuenta en las dos primeras filas.
- **Un servicio sin ninguna capacidad no es inofensivo.** Los eventos traen el texto que se escribe y el contenido de los avisos, y `performGlobalAction` puede pulsar «Atrás» para sacar a la persona de Ajustes.
- `usar_nfc` muestra por separado emular y leer. Leer es corriente en apps legítimas y pesa como contexto.

**S02-R04.** CUANDO una capacidad dependa de dos accesos, la explicación DEBE nombrar cada uno. Cada acceso DEBE tener una sola raíz, la misma en todas las capacidades que sostiene, para que [S03](../S03-grafo-de-evidencias/spec.md) no lo cuente dos veces.

**S02-R05.** Una referencia de código de S01 DEBE añadirse a una capacidad ya declarada, concedida o activa. NO DEBE crear una capacidad ni subir su nivel. Su fuerza la decide S03.

### Accesibilidad

**S02-R06.** El recolector DEBE entregar, por cada servicio de accesibilidad: capacidades, tipos de evento, si actúa como teclado, apps objetivo y, desde API 31, si se declara herramienta de accesibilidad. Los datos del servicio enlazado y los del manifiesto DEBEN viajar por separado.

**S02-R07.** CUANDO las apps objetivo sean `null`, el perfil DEBE decir «todas las apps».

**S02-R08.** CUANDO el servicio esté autorizado y no se pueda leer su configuración enlazada, las **capacidades** DEBEN tomarse del manifiesto, porque la app no puede cambiarlas en marcha, y el **alcance** (eventos y apps objetivo) DEBE ser `no_comprobable`, porque sí puede. `interceptar_codigos` por eventos queda entonces `no_comprobable`, no `ausente`.

**S02-R09.** CUANDO la configuración enlazada sea distinta de la del manifiesto, el perfil DEBE mostrar las dos y anotar la diferencia con fuerza `contexto`.

**S02-R10.** CUANDO las apps objetivo sean concretas, el perfil DEBE indicar cuántas son y cuántas están instaladas. CUANDO exista la lista aprobada de apps protegidas, DEBE indicar además cuántas figuran en ella.

**S02-R11.** Declararse herramienta de accesibilidad DEBE mostrarse como dato de la app y tener fuerza `contexto`. NO DEBE bajar ninguna gravedad: lo declara la propia app.

### ACC-03, origen e instalador retirado

**S02-R12.** CUANDO la accesibilidad y la administración estén activas a la vez, el perfil DEBE mostrar «control amplio», con los dos accesos, y `impedir_su_retirada` como activa. Se cumple con las mismas señales de acceso que ACC-03, tenga la app el origen que tenga.

**S02-R13.** El perfil NO DEBE rebajar, sustituir ni silenciar ACC-01, ACC-02, ACC-03 ni ninguna otra regla, ni siquiera cuando el servicio de accesibilidad tenga pocas capacidades.

**S02-R14.** El perfil DEBE mostrar el origen de hoy, como «la instaló o actualizó», y si Android ya no lo dice, el recordado con su fecha, **solo si era adverso**. Uno favorable, como Google Play, NO DEBE mostrarse. El recordado NO DEBE presentarse como si fuera el de hoy, y se conserva si Android verificó que la clave anterior autorizó la nueva.

**S02-R15.** CUANDO el origen se perdió y no hay uno adverso recordado, el perfil DEBE decir «no se sabe quién la instaló o actualizó», o «venía con el teléfono» si es del sistema, y NO DEBE tratarlo como origen conocido, ni bueno ni malo.

### Presupuesto

**S02-R19.** El detalle de accesibilidad y NFC DEBE tener un presupuesto de bytes por app, incluido en el límite de la observación, y recortarse antes que cualquier señal que ya exista. DEBE recortarse en este orden: listas de apps objetivo y después servicios no autorizados. Las capacidades y los eventos de los servicios **autorizados** NO DEBEN recortarse: se envían unidos en un solo resumen si no caben por separado. Todo lo recortado DEBE valer `no_comprobable`. La **lectura** también DEBE tener tope: una app NO DEBE poder agotar el tiempo de las demás.

### NFC y resultado

**S02-R16.** CUANDO la app emule una tarjeta, el perfil DEBE indicar si alguno de sus grupos declara ser de pagos y si es la app de pago elegida. Lo que no se pueda leer queda `no_comprobable`.

**S02-R17.** Una app con capacidades altas y ningún hallazgo DEBE describirse sin palabras de acusación. El perfil NO DEBE tener gravedad ni color propios. Cada frase DEBE decir solo lo que abarca lo comprobado.

**S02-R18.** El mismo conjunto de señales, en cualquier orden, DEBE dar el mismo perfil.

## Abusos posibles

| Abuso | Respuesta |
| --- | --- |
| Declarar pocas apps y ampliarlas ya en marcha | Se lee la configuración enlazada. Entre revisiones **no se ve**: límite conocido. R08, R09 |
| Vigilar una lista larga para esconder los bancos | Se muestra el número total y el de protegidas. R10 |
| Presentarse como herramienta de accesibilidad | No rebaja nada. R11 |
| Repartir capacidades entre dos apps | Cada perfil muestra lo suyo. Los une S03 si hay relación observada |
| Declarar un servicio sin capacidades y usar solo eventos y «Atrás» | Cuenta. R03 |
| No declarar el tipo de respuesta para salir de la lista de enlazados | Las capacidades se toman del manifiesto. R08 |
| Muchos servicios con listas largas para que se rechace la observación o para esconder el que importa | Se recorta el detalle, nunca las señales ni lo que puede hacer un servicio autorizado. R19 |
| Recibir solo avisos de ventana o de pulsación, o actuar como teclado sin ninguna capacidad | Cuenta como lectura parcial. R03 |
| Miles de servicios, una lista con miles de espacios o un archivo enorme para agotar el tiempo | Topes de lectura. R19 |
| Declarar una categoría de NFC falsa | **No se detecta.** El texto dice que lo declara la app. R16 |
| Pedir solo `canRetrieveWindowContent` y pulsar botones | Cuenta como `tocar_por_la_persona`. R03 |

## Límites de Android

| Límite | Fuente | Comprobado |
| --- | --- | --- |
| `getCapabilities` existe desde API 18, gestos desde 24, captura desde 30 e `isAccessibilityTool` desde 31 | [`AccessibilityServiceInfo`](https://developer.android.com/reference/android/accessibilityservice/AccessibilityServiceInfo) | Documentación |
| `packageNames` y `eventTypes` pueden cambiar mientras el servicio funciona. `null` equivale a todas | Igual | Documentación |
| Solo pueden cambiar en marcha los eventos, las apps objetivo, las opciones y los tiempos. Las capacidades no | [`AccessibilityServiceInfo.java`, `updateDynamicallyConfigurableProperties`](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/android16-release/core/java/android/accessibilityservice/AccessibilityServiceInfo.java) | AOSP 16. Otras versiones, sin comprobar |
| Los avisos de ventana, pulsación y foco también traen texto. `FLAG_INPUT_METHOD_EDITOR`, desde API 33, da el campo de texto sin exigir ninguna capacidad | [`AccessibilityEvent.java`](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/android16-release/core/java/android/view/accessibility/AccessibilityEvent.java) y la conexión citada abajo | AOSP 16 |
| Los eventos entregan el texto nuevo, el anterior y el aviso mostrado | [`AccessibilityEvent`](https://developer.android.com/reference/android/view/accessibility/AccessibilityEvent) | Documentación |
| `performGlobalAction` no exige ninguna capacidad | [`AbstractAccessibilityServiceConnection.java`](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/android16-release/services/accessibility/java/com/android/server/accessibility/AbstractAccessibilityServiceConnection.java) | AOSP 16 |
| La lista de servicios activos da la configuración de los que están enlazados, no la del manifiesto | [`AccessibilityManagerService`, Android 16](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/android16-release/services/accessibility/java/com/android/server/accessibility/AccessibilityManagerService.java) | AOSP y emulador, también con un cambio en marcha |
| Android 8 a 13 omite de esa lista los servicios sin tipo de respuesta | [Límites](../../docs/limites-de-android.md) | Emulador |
| Los grupos de NFC están en los metadatos del servicio, con categoría `payment` u `other` | [`HostApduService`](https://developer.android.com/reference/android/nfc/cardemulation/HostApduService) | Documentación |
| Una app corriente no puede saber si otra dibuja encima ahora mismo | Ninguna API pública encontrada | Sin fuente que lo niegue |
