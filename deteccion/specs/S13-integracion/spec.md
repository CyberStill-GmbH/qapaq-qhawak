# S13 · Integración con la app

**En breve.** La app usa este motor en desarrollo: recolecta, revisa, enseña el resultado en las pantallas que ya existen y comprueba después. La versión publicada sigue con el motor anterior hasta que se decida la [equivalencia](../../docs/integracion.md#equivalencia). Nunca se mezclan los dos.

## Problema

Todo lo hecho hasta aquí se probó fuera de la app. Al unirlo aparecen riesgos nuevos: que una pantalla presente como resuelto lo que no se pudo comprobar, que un aviso grave quede tapado por otro o que el consejo de la pantalla contradiga al del motor.

## Alcance

- El puerto, la traducción a los hallazgos de la app y la frontera UniFFI.
- El recolector nuevo, sus almacenes y la elección del motor en cada compilación.
- Los casos de respuesta en la frontera, sin pantalla.

## Fuera de alcance

- Pantallas y textos de la app.
- Retirar el motor anterior y cambiar la versión publicada.
- El análisis de archivos (S01, S09), los iconos (S05), el informe para Seguridad (S12) y los avisos sobre la propia Qhawak (S07): necesitan pantallas.

## Requisitos

**S13-R01.** Cada compilación DEBE usar un solo motor. Publicación DEBE usar el anterior hasta que se apruebe el cambio, y desarrollo, el nuevo. Un hallazgo de uno NO DEBE sobrevivir a una revisión del otro.

**S13-R02.** La app DEBE usar solo las reglas activas en publicación, del paquete incluido al compilar. El CI DEBE volver a generarlo y comprobar que es idéntico.

**S13-R03.** Solo un hallazgo confirmado de clasificación `software_espia` DEBE abrir la alerta de espionaje. Una regla que nunca se confirmó, no.

**S13-R04.** El consejo y los pasos DEBEN ser los del motor, con la guía más prudente de la app, en todas las filas de esa app, también después de guardar y volver a abrir. SALVO que la guía sea revisar en Ajustes, la pantalla NO DEBE llevar a la ficha donde se desinstala.

**S13-R05.** Un hallazgo cuya guía sea pedir ayuda, llamar al banco o la prudente NO DEBE poder marcarse como reconocido, ni seguir reconocido si su guía pasa a serlo. Tampoco el aviso de lo que no se comprobó: ocultarlo daría una revisión limpia. Un hallazgo de antes que no se pudo volver a comprobar DEBE tomar la guía de hoy de su app.

**S13-R06.** Lo no comprobado DEBE constar, y NO DEBE salir como correcto. DEBE ir en un solo aviso, no en uno por regla: cientos taparían los que importan. DEBE nombrar lo que faltó. SALVO que solo falte un certificado de supervisión que ninguna fuente publica y ya haya un aviso que lo pregunte: repetir la revisión no lo arreglaría nunca.

**S13-R07.** CUANDO un hallazgo o un acceso anterior ya no se pueda comprobar, porque falta un dato, no se leyó la app o la lista es incompleta, DEBE seguir con su gravedad, su consejo y su alerta, y decir que no se pudo volver a comprobar. Solo DEBE desaparecer si se comprobó.

**S13-R08.** CUANDO haya a la vez algo urgente y algo sin comprobar, el resumen DEBE decir las dos cosas.

**S13-R09.** Los servicios de accesibilidad y las administradoras activas DEBEN constar como accesos, sin alarma. CUANDO no se pueda saber si alguna app tiene uno, y no conste ninguna, la categoría DEBE figurar sin comprobar.

**S13-R10.** Un nombre de app con cualquier carácter NO DEBE alterar otros campos al guardarse, ni perder la marca de alerta, ni confundirse con el texto de Qhawak.

**S13-R11.** Un pánico, un almacén que falla o una observación ilegible NO DEBEN cerrar la app. Una app ilegible NO DEBE impedir revisar las demás. Si no se puede guardar el resultado, DEBE verse igual.

**S13-R12.** CUANDO Android no entregue la lista de apps, DEBE decirse que la revisión falló, y conservarse el resultado anterior.

**S13-R13.** CUANDO una revisión anterior cerrara el proceso, la siguiente NO DEBE leer los nombres de las apps, y DEBE usar los que ya conocía.

**S13-R14.** Los planes de respuesta DEBEN exigir un canal de ayuda verificado. La app publicada NO DEBE poder abrirlos sin él.

**S13-R15.** Un caso DEBE poder abrirse, abandonarse, retomarse y borrarse. Borrar los datos DEBE quitar la línea base, los casos, la revisión guardada y lo que quede en memoria.

**S13-R16.** Las detecciones que esta versión no aplica, el paquete vencido y la atribución de los indicadores DEBEN constar en la lista como información. Un ajuste del teléfono que está bien NO DEBE explicarse como un problema.

**S13-R17.** El inventario NO DEBE salir del teléfono ni escribirse en los registros. La variante personal NO DEBE pedir acceso a Internet.

**S13-R18.** Un APK inofensivo instalado de verdad DEBE recorrer todo en un emulador: recolector, Rust, UniFFI, hallazgo, guía, plan, desinstalación y comprobación.

**S13-R19.** «Volver a comprobar» NO DEBE decir que un hallazgo ya no aparece si la app tiene otro, si su fila sigue en la lista o si no se pudo comprobar.

**S13-R20.** Las revisiones de la pantalla y las periódicas NO DEBEN pisarse. Restaurar lo guardado NO DEBE deshacer algo más nuevo, aunque cambie la hora del teléfono, y una recolección más antigua NO DEBE sustituir a una más reciente.

## Abusos posibles

| Abuso | Respuesta |
| --- | --- |
| Una app con un nombre que imita el formato del archivo guardado | Se escapa. R10 |
| Una app que cierra Qhawak al leer su nombre | La siguiente revisión no lo lee. R13 |
| Quien guía a la persona le pide pulsar «Reconozco esta app» | No se admite en los hallazgos graves. R05 |
| Una app se vuelve ilegible justo antes de comprobar | Sigue con su gravedad, no como resuelta. R07 |
| Una app llena el almacenamiento para que el aviso no se guarde ni se vea | Se ve desde la memoria. R11 |
| Alguien cambia la hora para que vuelva un resultado viejo | Lo guardado solo se usa si no hay nada en memoria. R20 |

## Límites de Android

| Límite | Fuente | Comprobado |
| --- | --- | --- |
| Leer el tipo de conexión exige `ACCESS_NETWORK_STATE`, que no da acceso a Internet | [Permiso](https://developer.android.com/reference/android/Manifest.permission#ACCESS_NETWORK_STATE) | Documentación |
| Una llamada a Android que ya empezó no se puede cancelar | [Límites](../../docs/limites-de-android.md) | Emulador |

## Límites de la app

Exigen cambiar pantallas o textos, y esta entrega no puede.

- Desde Inicio y Accesos se llega al detalle y no a la alerta de espionaje. El consejo del detalle es el mismo.
- «Ver más recomendaciones», en la alerta, incluye un apartado de troyanos que aconseja abrir la ficha de la app.
- El texto de privacidad dice que se revisan el control remoto y el origen. Este motor no los trata solos.
- La lista dibuja iconos de otras apps por su cuenta. R13 no lo cubre.
- El botón «Reconozco esta app» sale también donde no se admite, y al pulsarlo se ve un error.
- Con algo sin comprobar, Inicio dice «No comprobable» y Hallazgos enseña «Por revisar (0)» junto a «1 hallazgo por revisar».
- Si no se pudo guardar, ninguna pantalla lo dice por separado.
- Las apps que no dio tiempo a leer se recuerdan solo mientras el proceso vive. En un teléfono muy lento, la revisión periódica puede dejar siempre las mismas para el final.
