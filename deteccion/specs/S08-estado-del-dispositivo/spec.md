# S08 · Estado del dispositivo

**En breve.** Describe nueve datos del teléfono, explica por qué importan y cuándo son normales, por ejemplo en uno de la empresa. Es información, no una alarma. Solo se menciona junto a un ataque si tiene que ver con él.

## Problema

Un teléfono sin bloqueo, con la depuración activada o con un certificado raíz añadido es más fácil de atacar. También puede ser la configuración normal de una empresa o de quien programa. Contarlo como un peligro asustaría sin motivo.

## Alcance

- Bloqueo de pantalla, parche, certificados raíz añadidos, VPN, administración, depuración por USB e inalámbrica, opciones de desarrollador e indicios de root.
- Reglas informativas y el ajuste que abre cada una.
- Contexto de una cadena, si guarda relación.

## Fuera de alcance

- Demostrar que no hay root. Con root se puede falsear cualquier lectura.
- Play Integrity: exige red.
- Decir de quién es un certificado o una VPN.

## Requisitos

**S08-R01.** El informe DEBE incluir los nueve datos, cada uno con su estado, por qué importa y cuándo es normal. Lo que no se pudo leer DEBE decirse. NO DEBE recomendar un cambio sin el aviso de que otra persona puede notarlo.

Lo que falta del teléfono NO DEBE hacer que la revisión de las apps conste como incompleta: Android nunca deja descartar el root, y pasaría siempre.

**S08-R02.** Las reglas del dispositivo DEBEN ser informativas y de clasificación `configuracion_de_riesgo`. NO DEBEN usar un puntaje ni resumirse en uno.

**S08-R03.** De los certificados raíz añadidos solo DEBE leerse si hay alguno. NO DEBE salir ni su nombre ni su contenido.

**S08-R04.** La antigüedad del parche DEBE calcularse con la fecha de la revisión. CUANDO el reloj sea anterior al parche, DEBE quedar sin comprobar. Un reloj atrasado menos que eso puede esconder que es antiguo: *es un límite*.

**S08-R05.** NO DEBE decirse nunca que el teléfono no tiene root: sin indicios, queda sin comprobar, aunque la observación diga «ausente».

**S08-R06.** Con administración activa, el informe DEBE decir que varios de estos ajustes pueden ser de la empresa.

**S08-R07.** Un dato del dispositivo NO DEBE cambiar la gravedad, la guía ni el estado de ninguna app.

**S08-R08.** Un dato del dispositivo solo DEBE mencionarse en una cadena si guarda relación con ella, según una [tabla cerrada](diseno.md#relación-con-una-cadena). NO DEBE completar etapas, cambiar su título ni su orden, ni sugerir qué pasó: solo cómo está hoy.

**S08-R09.** La observación NO DEBE incluir identificadores, modelo ni fabricante.

**S08-R10.** Las opciones de desarrollador por sí solas, la VPN, la administración y los indicios de root NO DEBEN tener una regla: los primeros son normales en demasiados teléfonos, y el último no tiene un ajuste que lo corrija ni puede descartarse. Solo se describen.

**S08-R11.** Cada regla DEBE llevar al ajuste que la corrige, con [S10](../S10-remediacion/spec.md), y avisar antes de que otra persona podría notar el cambio.

**S08-R12.** CUANDO haya otro perfil, no encontrar certificados añadidos ni administración en este DEBE quedar sin comprobar.

## Abusos posibles

| Abuso | Respuesta |
| --- | --- |
| Alarmar para que la persona instale una app «de limpieza» | Solo información, y abre Ajustes de Android |
| Quien vigila usa el certificado raíz para leer el tráfico | Se dice que hay uno y cómo verlo. Quitarlo puede avisarle: lo dice |
| Ocultar root | No se afirma su ausencia. R05 |

## Límites de Android

| Límite | Fuente | Comprobado |
| --- | --- | --- |
| Una app corriente puede ver si hay certificados raíz añadidos: en el almacén `AndroidCAStore`, su nombre empieza por `user:` | [`TrustedCertificateStore`](https://android.googlesource.com/platform/external/conscrypt/+/refs/heads/main/platform/src/main/java/org/conscrypt/TrustedCertificateStore.java) | Código de AOSP. Emulador: tarea 2 |
| Desde Android 7, las apps no confían en esos certificados si no lo piden. Navegadores y apps de empresa pueden hacerlo | [Configuración de seguridad de red](https://developer.android.com/privacy-and-security/security-config) | Documentación |
| Android 17 puede ocultar la depuración | [Límites](../../docs/limites-de-android.md) | Emulador |
| La fecha del parche la declara el fabricante | [`Build.VERSION.SECURITY_PATCH`](https://developer.android.com/reference/android/os/Build.VERSION) | Documentación |
