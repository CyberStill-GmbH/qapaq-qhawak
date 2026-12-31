# S11 · Comprobación posterior

**En breve.** Después de retirar una app, dice si de verdad ya no está y si dejó algo detrás: apps que instaló, apps con la misma firma o la propia app archivada. «Resuelto» se refiere a ese aviso, nunca al teléfono.

## Problema

S10 termina cuando la app falta en la lista de Android. Eso no basta. Puede haber instalado otra, estar archivada u oculta por la administración, o volver más tarde. Y si algo no se pudo mirar, decir «resuelto» sería mentir.

## Alcance

- Comprobar que la app no está y que ningún acceso sigue a su nombre.
- Buscar restos entre las apps instaladas.
- Repetir la comprobación en cada revisión mientras se guarde el caso.

## Fuera de alcance

- Archivos sueltos en la memoria compartida: Qhawak no pide permiso para leerlos.
- Otros perfiles y otros usuarios del teléfono. Android no deja verlos.
- Cambios que hizo la app en cuentas o en otras apps. De las cuentas se ocupa «recuperar», en S10.

## Requisitos

**S11-R01.** La comprobación DEBE dar uno de cuatro resultados: `resuelto`, `resuelto_con_restos`, `sigue_presente` o `no_se_pudo_comprobar`.

**S11-R02.** Solo DEBE darse por retirada una app que falte en un inventario completo. Un inventario incompleto, o de antes de desinstalarla, DEBE dar `no_se_pudo_comprobar` y NO DEBE contar como intento fallido.

**S11-R03.** CUANDO un acceso de accesibilidad, notificaciones o administración siga a nombre de una app que falta en la lista, o no se pueda leer, NO DEBE darse por retirada. DEBE decir que algo no cuadra, sin afirmar que se oculta.

**S11-R04.** CUANDO el teléfono tenga dueño del dispositivo o del perfil, o no se sepa, el resultado DEBE ser `no_se_pudo_comprobar`, aunque la persona diga que la desinstaló. Igual si la app venía con el teléfono, o no se sabe. CUANDO conste desactivada, DEBE decirlo y no contar como intento fallido. Su palabra permite seguir el plan hasta cambiar las claves (S10-R14), no afirmar que ya no está.

**S11-R05.** Una app archivada DEBE constar como resto. Se fue su código, pero quedan sus datos y se puede restaurar con un toque.

**S11-R06.** DEBE constar como resto toda app instalada de la que aún conste que la instaló o actualizó la retirada, y la app que trajo a la retirada, si consta y no venía con el teléfono. CUANDO no conste quién la trajo, el resultado DEBE ser `no_se_pudo_comprobar`.

**S11-R07.** DEBE constar como resto toda app con un certificado en común con la retirada. Cuentan también los que tuvo antes. Un certificado público, que usa mucha gente, NO DEBE relacionar a dos apps.

**S11-R08.** Un resto NO DEBE presentarse como malware ni aconsejar desinstalarlo, salvo terminar de borrar la propia app retirada si quedó archivada. CUANDO tenga su propio aviso, DEBE remitir a los pasos de ese aviso. CUANDO no, DEBE preguntar si la persona la reconoce y, si no, pedir ayuda.

**S11-R09.** CUANDO falte un dato necesario para buscar restos, el resultado DEBE ser `no_se_pudo_comprobar`, decir qué faltó y mostrar los restos que sí se encontraron. NO DEBE quedar en `resuelto`. CUANDO la retirada pudiera haber instalado otras sin dejar constancia, DEBE avisarlo.

**S11-R10.** Los motivos DEBEN distinguir «no se sabe si la app sigue» de «la app ya no está, pero no se pudo buscar todo».

**S11-R11.** Los datos para buscar restos DEBEN salir del caso y de la línea base. La comprobación NO DEBE guardar nada nuevo ni incluir el inventario.

**S11-R12.** CUANDO la app vuelva, DEBE dar `sigue_presente`, aunque hoy ninguna regla la señale. CUANDO su firma sea otra puede ser la app original: NO DEBE darse por buena ni pedir que se quite, y el resultado DEBE ser `no_se_pudo_comprobar`.

**S11-R13.** Ningún texto DEBE decir que el teléfono está limpio, seguro o protegido. `resuelto` DEBE decir que se refiere a esa app.

**S11-R14.** El resultado DEBE decir que solo se miró este perfil. CUANDO haya otro, DEBE pedir que se mire también ahí.

**S11-R15.** Un resto NO DEBE cambiar la gravedad de ninguna app ni abrir un caso por sí solo.

## Abusos posibles

| Abuso | Respuesta |
| --- | --- |
| La app instala otra antes de irse | Consta si alguna revisión vio quién la instaló, o si Android aún lo dice. R06 |
| La segunda app va con otra firma y Android ya no dice quién la instaló | No se puede relacionar. Consta como dato que faltó, o como aviso si lo hizo a través de Android. R09 |
| Se archiva en vez de desinstalarse | Consta como resto. R05 |
| Se oculta con la administración del dispositivo | No se da por retirada. R04 |
| Hacer que muchas apps parezcan restos, con una firma compartida | Las firmas públicas no cuentan y ningún resto se llama malware. R07, R08 |

## Límites de Android

| Límite | Fuente | Comprobado |
| --- | --- | --- |
| Una app archivada no tiene código y conserva sus datos. No sale en la lista normal: hay que pedirla, con `MATCH_ARCHIVED_PACKAGES` desde API 35. La marca puede dar menos datos de las demás, así que se pide solo esa app | [`PackageManager.java`](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/android16-release/core/java/android/content/pm/PackageManager.java) | AOSP 16 |
| Al desinstalar una app, Android borra sus servicios de la lista de accesibilidad | [`AccessibilityManagerService`](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/android16-release/services/accessibility/java/com/android/server/accessibility/AccessibilityManagerService.java), `onPackageRemovedLocked` | AOSP 16. Emulador: tarea 4 |
| Al desinstalar a quien instaló una app, Android deja de decirlo | [Límites](../../docs/limites-de-android.md) | Emulador |
| Si una app pide instalar otra al instalador de Android, consta el instalador, no ella. `originatingPackageName` se oculta a las apps corrientes | [`ComputerEngine`](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/android16-release/services/core/java/com/android/server/pm/ComputerEngine.java), `getInstallSourceInfo` | AOSP 16 |
| Si una app hecha para Android 7 o anterior puede pedir instalar sin declararlo | *Sin comprobar* | Pendiente |
| Las apps de otro perfil no se ven | [Límites](../../docs/limites-de-android.md) | Documentación |
