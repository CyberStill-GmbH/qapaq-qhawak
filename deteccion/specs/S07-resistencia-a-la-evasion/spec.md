# S07 · Resistencia a la evasión

**En breve.** Cada regla dice cómo se la puede burlar y qué ocurre entonces, y el compilador comprueba qué responde el motor a esas señales. Además, Qhawak avisa si algo puede estar interfiriendo con ella. Son avisos: no impiden nada ni garantizan nada.

## Problema

Quien ataca conoce las reglas. Si una se puede evitar y no se dice, el silencio parece un buen resultado. Y una app con accesibilidad puede ver, tapar o pulsar la propia pantalla de Qhawak.

## Alcance

- Evasiones de cada regla, escritas junto a ella y ejecutadas al compilar.
- Siete maneras generales de esconderse, cada una con su prueba.
- Icono que desaparece después de instalar.
- Avisos sobre la propia Qhawak: firma distinta, depuración, accesibilidad ajena, datos dañados y ventana tapada.

## Fuera de alcance

- Impedir que Qhawak se use si hay un aviso.
- Detectar root o un sistema alterado: S08.
- La pantalla que muestra los avisos: la integra la app (S13).

## Requisitos

### Evasiones por regla

**S07-R01.** Cada regla de apps DEBE declarar al menos dos evasiones, con sus señales, y el compilador DEBE ejecutarlas. Al menos una DEBE burlar la regla. CUANDO falte algo o el resultado real sea otro, la regla NO DEBE compilar.

**S07-R02.** Cada evasión DEBE declarar uno de estos resultados: `detecta`, `incompleto` o `no_detecta`. CUANDO sea `no_detecta`, DEBE decir qué otra regla la ve o que es un límite conocido. También DEBE decir de dónde sale que Android daría esas señales: emulador, documentación o razonamiento. El catálogo generado DEBE mostrarlo todo.

**S07-R03.** CUANDO una evasión nombre otra regla que la ve, el compilador DEBE comprobar que esa regla existe y se cumple con las mismas señales. CUANDO esa regla sea experimental, el catálogo DEBE decir que en publicación no la ve.

### Maneras generales

**S07-R04.** Una señal que no se pudo leer NO DEBE bajar la gravedad ni quitar pasos de protección, contando lo no comprobado. Un acceso que la app no declara no es ilegible: es una evasión de cada regla y se trata en R01.

**S07-R05.** Repartir los accesos entre dos apps DEBE dejar cada una con su propio resultado. El motor NO DEBE sumar señales de dos apps. Lo que falta por ver DEBE constar como límite.

**S07-R06.** Un nombre de paquete o una etiqueta que imiten al sistema NO DEBEN dar trato de app del sistema.

**S07-R07.** CUANDO una app tuviera icono en una revisión y ya no lo tenga, el informe DEBE decirlo, con el último día en que se vio, hasta que la persona lo acepte. NO DEBE decirlo de una app del sistema, de una desactivada, ni si algún dato no se pudo leer. NO DEBE cambiar ninguna regla. DEBE acompañarlo de: «Si no la reconoces, no la quites todavía. Pide ayuda a Seguridad desde otro teléfono».

**S07-R08.** Datos por encima de cualquier límite DEBEN dar un error o un resultado parcial que lo diga. Los de una app NO DEBEN dejar a las demás sin revisar. La única excepción es pasar del máximo de apps: la revisión se rechaza entera, con un error que lo dice.

**S07-R09.** Mover el reloj NO DEBE ocultar un hallazgo, ni cambiar su gravedad o su guía.

**S07-R10.** CUANDO una app cambie durante la revisión, el motor DEBE usar solo datos de un mismo momento o decir que no se pudo comprobar. Vale también si cambia entre leer sus señales y abrir su archivo.

### Avisos sobre Qhawak

Un aviso es presente si alguna lectura lo muestra, y ausente solo si todas se pudieron hacer y ninguna lo muestra.

**S07-R11.** El motor DEBE evaluar cinco avisos, y ningún otro: firma distinta, depuración, accesibilidad ajena, datos dañados y ventana tapada. Cada uno DEBE valer presente, ausente o `no_comprobable`.

**S07-R12.** CUANDO no se conozca la huella oficial de la app, el aviso de firma DEBE ser `no_comprobable`. NO DEBE inventarse una ni aprenderse de la que está instalada.

**S07-R13.** El aviso de accesibilidad ajena DEBE dar el paquete de cada app que la tiene y decir que un lector de pantalla también aparece. DEBE decir que, si no se reconoce, no se quite todavía y se pida ayuda a Seguridad desde otro teléfono. NO DEBE llamarlas peligrosas.

**S07-R14.** Un aviso NO DEBE bloquear la revisión, cambiar un hallazgo ni decir que el teléfono está comprometido. La ausencia de avisos NO DEBE presentarse como garantía.

**S07-R15.** [app] Antes de una acción sensible, la interfaz DEBE volver a pedir los avisos y rechazar un toque que llegue con la ventana tapada, explicando por qué y cómo seguir. Sin toque, como con un lector de pantalla, DEBE pedir una segunda confirmación y no rechazar. Son sensibles solo tres: aceptar cambios, descartar un caso y borrar los datos. Pedir ayuda, leer la guía y cancelar NO DEBEN rechazarse nunca.

**S07-R16.** Los avisos y las apps que nombran NO DEBEN guardarse, registrarse, salir del teléfono ni mostrarse como notificación.

## Abusos posibles

| Abuso | Respuesta |
| --- | --- |
| Volver a firmar Qhawak y repartir una copia que calla | Quien la altera también puede quitar el aviso. **No se impide.** R14 |
| Dejar la revisión sin terminar con una app enorme | Topes por app y resultado parcial. R08 |
| Taparla con una ventana para que se pulse otra cosa | El toque se rechaza. R15 |
| Quitar el icono días después de instalarse | Se dice. R07. Si nunca se la vio con icono, **no se sabe** |
| Taparla con una ventana de accesibilidad | Android la considera de confianza y no avisa. Con accesibilidad ajena, o sin saberlo, «ventana tapada» nunca vale ausente |
| Leer el propio aviso en pantalla y reaccionar | **No se impide.** Por eso los pasos piden otro teléfono |
| Pulsar por la persona con accesibilidad | Se avisa de quién la tiene. **No se puede distinguir su toque.** R13 |
| Dar por aprobada una evasión con un resultado inventado | Lo ejecuta el compilador. R01, R03 |

## Límites de Android

| Límite | Fuente | Comprobado |
| --- | --- | --- |
| Una app sabe si el toque llegó con la ventana tapada por `FLAG_WINDOW_IS_OBSCURED`, y si lo estaba en parte desde API 29 | [`MotionEvent`](https://developer.android.com/reference/android/view/MotionEvent#FLAG_WINDOW_IS_OBSCURED) | Documentación |
| Desde API 31, Android descarta muchos toques que atraviesan ventanas ajenas | [Cambios de Android 12](https://developer.android.com/about/versions/12/behavior-changes-all#untrusted-touch-events) | Documentación |
| Una pulsación hecha con accesibilidad (`ACTION_CLICK`) no pasa por la pantalla, así que esos avisos no la ven | [`AccessibilityNodeInfo`](https://developer.android.com/reference/android/view/accessibility/AccessibilityNodeInfo#ACTION_CLICK) | Documentación |
| Las ventanas de accesibilidad (`TYPE_ACCESSIBILITY_OVERLAY`) son de confianza: no activan esos avisos ni se bloquean | [`InputDispatcher`](https://android.googlesource.com/platform/frameworks/native/+/refs/heads/android14-release/services/inputflinger/dispatcher/InputDispatcher.cpp) | Código de Android 14 |
| `Debug.isDebuggerConnected` dice si hay un depurador. Con root se puede falsear | [`Debug`](https://developer.android.com/reference/android/os/Debug#isDebuggerConnected()) | Documentación; lo de root es razonamiento propio |
