# Catálogo de reglas

<!-- Generado con `qhawak-lab catalogo`. No editar a mano. -->

## ACC-01 · App con accesos potentes

Esta app consta como instalada desde Google Play, usa un servicio de accesibilidad, pide mostrarse sobre otras apps y puede leer los códigos que llegan por SMS o notificación. Muchas apps útiles lo necesitan, pero venir de Google Play no garantiza que sea segura. Confirma que la reconoces y que necesitas esos accesos.

| Campo | Valor |
| --- | --- |
| Versión | 1 |
| Estado | experimental |
| Clasificación | App por revisar |
| Gravedad | Informativa |
| Confianza | Media |
| Primer paso | Comprobar en Ajustes si se reconoce y se autorizó |
| MITRE ATT&CK Mobile | ninguna |
| Condición | (`accesibilidad.activo` y `superposicion.declarado` y `app.origen_play` y (`sms.concedido` o `notificaciones.activo`)) |
| Salvo | `app.app_del_sistema`, `app.gestionada_por_mdm` |
| Sustituye a | ninguna |

Falsos positivos conocidos:

- Gestores de contraseñas, lectores de pantalla, automatización, asistencia remota y controles parentales.

Cómo se puede burlar. El compilador ejecuta cada caso:

| Manera | Qué ocurre | Otra regla que la ve | De dónde sale | Nota |
| --- | --- | --- | --- | --- |
| no declara que se muestra sobre otras apps | **No se detecta** | Ninguna | Documentación de Android | Límite conocido. Es una regla informativa para apps de Google Play. El perfil muestra los mismos accesos. |
| lee los códigos en la pantalla, sin SMS ni notificaciones | **No se detecta** | Ninguna | Razonamiento, sin comprobar | Límite conocido. El perfil sí dice que puede leer códigos. |

## ACC-02 · App con accesos delicados y origen sin confirmar

Android no confirma quién instaló esta app, y tiene accesos que permiten ver la pantalla y leer códigos o protegerse para que no la quiten. Ocurre, por ejemplo, cuando se instala desde un ordenador o cuando ya no está la app que la instaló. No demuestra que sea maliciosa. Confirma que la reconoces antes de seguir usando el teléfono para el banco.

| Campo | Valor |
| --- | --- |
| Versión | 2 |
| Estado | experimental |
| Clasificación | App por revisar |
| Gravedad | Alta |
| Confianza | Baja |
| Primer paso | No usar el banco en este teléfono, revisar las cuentas y pedir ayuda a Seguridad desde otro teléfono, y no desinstalar todavía |
| MITRE ATT&CK Mobile | ninguna |
| Condición | (`accesibilidad.activo` y `app.origen_sin_confirmar` y (`sms.concedido` o `notificaciones.activo` o `administrador.activo`)) |
| Salvo | `app.app_del_sistema`, `app.gestionada_por_mdm` |
| Sustituye a | ninguna |

Falsos positivos conocidos:

- Una app instalada desde un ordenador por la propia persona o por soporte técnico.
- Una app cuya tienda se desinstaló después.
- Una app instalada antes de actualizar el teléfono a Android 11 y que no se ha actualizado desde entonces.

Cómo se puede burlar. El compilador ejecuta cada caso:

| Manera | Qué ocurre | Otra regla que la ve | De dónde sale | Nota |
| --- | --- | --- | --- | --- |
| solo usa accesibilidad | **No se detecta** | Ninguna | Razonamiento, sin comprobar | Límite conocido. Un solo acceso no basta para avisar. |
| la instala otra app que Android sí registra | **No se detecta** | TRO-02, solo en laboratorio | Documentación de Android | Entonces consta que vino de fuera de Google Play y se cumple otra regla más precisa. |

## ACC-03 · App con control amplio y difícil de retirar

Esta app no consta como instalada desde Google Play, usa un servicio de accesibilidad y es administradora del dispositivo. Puede ver y manejar la pantalla, y Android no deja quitarla sin desactivar antes ese permiso. Muchas apps de empresa y de asistencia lo necesitan. ¿La reconoces y sabes para qué la usas? Si no, no uses el banco en este teléfono, revisa tus cuentas desde otro y pide ayuda a Seguridad desde otro teléfono antes de quitarla.

| Campo | Valor |
| --- | --- |
| Versión | 1 |
| Estado | experimental |
| Clasificación | App por revisar |
| Gravedad | Media |
| Confianza | Baja |
| Primer paso | Confirmar si la reconoces. Si no la instalaste, pedir ayuda a Seguridad desde otro teléfono antes de desinstalar |
| MITRE ATT&CK Mobile | ninguna |
| Condición | (`accesibilidad.activo` y `administrador.activo` y `app.instalador_fuera_de_play`) |
| Salvo | ninguna |
| Sustituye a | ninguna |

Falsos positivos conocidos:

- Una app de gestión de la empresa instalada a mano o por su propio instalador.
- Una herramienta de asistencia remota que la persona autorizó.
- Un antivirus, un antirrobo o un control parental de otra tienda.
- Una app que viene con el teléfono y se actualiza desde la tienda del fabricante.

Cómo se puede burlar. El compilador ejecuta cada caso:

| Manera | Qué ocurre | Otra regla que la ve | De dónde sale | Nota |
| --- | --- | --- | --- | --- |
| impide que la quiten con accesibilidad, sin ser administradora | **No se detecta** | Ninguna | Razonamiento, sin comprobar | Límite conocido. Con accesibilidad se puede pulsar «Atrás» cuando alguien abre su ficha en Ajustes. |
| Android no registra quién la instaló | Queda sin comprobar, y se dice | ACC-02, solo en laboratorio | Documentación de Android | Android no guarda quién la instaló, por ejemplo al instalarla por ADB. La regla queda sin comprobar y el informe lo dice. |

## DIS-01 · Depuración activada

Este teléfono tiene activada la depuración, por USB o por la red. Con ella, desde un computador autorizado se pueden instalar apps y leer datos. Es información, no un ataque.

| Campo | Valor |
| --- | --- |
| Versión | 1 |
| Estado | experimental |
| Clasificación | Configuración de riesgo |
| Gravedad | Informativa |
| Confianza | Alta |
| Primer paso | Comprobar en Ajustes si se reconoce y se autorizó |
| MITRE ATT&CK Mobile | ninguna |
| Condición | (`dispositivo.depuracion_usb` o `dispositivo.depuracion_inalambrica`) |
| Salvo | ninguna |
| Sustituye a | ninguna |

Falsos positivos conocidos:

- La persona programa, o alguien le reparó el teléfono y la dejó activada.
- La empresa la usa para configurar sus teléfonos.

## DIS-02 · Sin bloqueo de pantalla

Este teléfono no tiene PIN, patrón ni contraseña. Quien lo tenga en la mano puede usarlo entero, también para instalar una app. Es información, no un ataque.

| Campo | Valor |
| --- | --- |
| Versión | 1 |
| Estado | experimental |
| Clasificación | Configuración de riesgo |
| Gravedad | Informativa |
| Confianza | Alta |
| Primer paso | Comprobar en Ajustes si se reconoce y se autorizó |
| MITRE ATT&CK Mobile | ninguna |
| Condición | `dispositivo.sin_bloqueo_pantalla` |
| Salvo | ninguna |
| Sustituye a | ninguna |

Falsos positivos conocidos:

- La persona prefiere no tenerlo, por ejemplo porque le cuesta usarlo.
- Un teléfono compartido en casa o en un mostrador.

## DIS-03 · Certificado raíz añadido

Alguien añadió un certificado raíz a este perfil. Sirven para decidir en qué sitios confía el teléfono. Quien lo creó podría leer parte de la conexión, sobre todo en el navegador. Es normal en teléfonos del trabajo. Es información, no un ataque.

| Campo | Valor |
| --- | --- |
| Versión | 1 |
| Estado | experimental |
| Clasificación | Configuración de riesgo |
| Gravedad | Informativa |
| Confianza | Alta |
| Primer paso | Comprobar en Ajustes si se reconoce y se autorizó |
| MITRE ATT&CK Mobile | ninguna |
| Condición | `dispositivo.certificados_anadidos` |
| Salvo | ninguna |
| Sustituye a | ninguna |

Falsos positivos conocidos:

- Lo puso la empresa o el centro de estudios para su red.
- Un bloqueador de anuncios que la persona instaló.

## DIS-04 · Parche de seguridad antiguo

El parche de seguridad de este teléfono tiene más de un año. Puede tener fallos ya corregidos. Muchos teléfonos dejan de recibir parches. Es información, no un ataque.

| Campo | Valor |
| --- | --- |
| Versión | 1 |
| Estado | experimental |
| Clasificación | Configuración de riesgo |
| Gravedad | Informativa |
| Confianza | Alta |
| Primer paso | Comprobar en Ajustes si se reconoce y se autorizó |
| MITRE ATT&CK Mobile | ninguna |
| Condición | `dispositivo.parche_antiguo` |
| Salvo | ninguna |
| Sustituye a | ninguna |

Falsos positivos conocidos:

- Un teléfono que su fabricante ya no actualiza. Sigue sirviendo, con más cuidado.
- Un fabricante que actualiza el sistema sin cambiar esa fecha.

## DOB-01 · App que puede compartir tu ubicación o actividad

Esta app puede compartir tu ubicación o actividad. ¿La reconoces? Si no la instalaste tú, pide ayuda a Seguridad desde otro teléfono antes de quitarla.

| Campo | Valor |
| --- | --- |
| Versión | 1 |
| Estado | activa |
| Clasificación | App de doble uso |
| Gravedad | Media |
| Confianza | Alta |
| Primer paso | Confirmar si la reconoces. Si no la instalaste, pedir ayuda a Seguridad desde otro teléfono antes de desinstalar |
| MITRE ATT&CK Mobile | ninguna |
| Condición | `identidad.doble_uso_confirmado` |
| Salvo | ninguna |
| Sustituye a | ninguna |

Falsos positivos conocidos:

- Un localizador o un antirrobo que la persona instaló para sí misma.
- Un reenvío o un seguimiento acordado con la familia o con el trabajo.

Cómo se puede burlar. El compilador ejecuta cada caso:

| Manera | Qué ocurre | Otra regla que la ve | De dónde sale | Nota |
| --- | --- | --- | --- | --- |
| se firma con otra clave | **No se detecta** | ESP-06; ESP-08, solo en laboratorio | Documentación de Android | Una copia con otra firma no recibe el trato de la app conocida. |
| cambia el nombre y conserva la clave | **No se detecta** | ESP-07 | Documentación de Android | El certificado sigue siendo el conocido. |

## ESP-01 · Posible software espía

Esta app coincide con una app de espionaje conocida: tiene su mismo paquete y su mismo certificado. No la desinstales todavía, porque hacerlo puede avisar a quien la instaló. Pide ayuda a Seguridad desde otro teléfono.

| Campo | Valor |
| --- | --- |
| Versión | 1 |
| Estado | activa |
| Clasificación | Posible software espía |
| Gravedad | Crítica |
| Confianza | Alta |
| Primer paso | Pedir ayuda a Seguridad desde otro teléfono antes de desinstalar: hacerlo puede alertar a quien la instaló |
| MITRE ATT&CK Mobile | T1430, T1636 |
| Condición | `identidad.espionaje_confirmado` |
| Salvo | ninguna |
| Sustituye a | ninguna |

Falsos positivos conocidos:

- Un error en la lista pública de apps de espionaje.
- Una app que la persona instaló a sabiendas.

Cómo se puede burlar. El compilador ejecuta cada caso:

| Manera | Qué ocurre | Otra regla que la ve | De dónde sale | Nota |
| --- | --- | --- | --- | --- |
| se firma con otra clave | **No se detecta** | ESP-06 | Documentación de Android | El nombre de paquete sigue siendo el conocido. |
| cambia el nombre de paquete | **No se detecta** | ESP-03 | Documentación de Android | El certificado sigue siendo el conocido. |
| cambia el nombre y la clave | **No se detecta** | ESP-02, solo en laboratorio | Razonamiento, sin comprobar | Deja de ser una app conocida. Solo la ven las reglas de comportamiento. |

## ESP-02 · Posible app de vigilancia o control remoto

Esta app no muestra un icono, no consta que venga de Google Play y usa un servicio de accesibilidad junto con otro acceso delicado. Esa combinación permite ver y controlar el teléfono. No demuestra que sea maliciosa.

| Campo | Valor |
| --- | --- |
| Versión | 3 |
| Estado | experimental |
| Clasificación | Posible app de vigilancia o control remoto |
| Gravedad | Alta |
| Confianza | Media |
| Primer paso | No usar el banco en este teléfono, revisar las cuentas y pedir ayuda a Seguridad desde otro teléfono, y no desinstalar todavía |
| MITRE ATT&CK Mobile | T1453, T1517, T1628.001 |
| Condición | (`accesibilidad.activo` y `app.sin_icono_visible` y `app.instalador_fuera_de_play` y (`notificaciones.activo` o `sms.concedido` o `administrador.activo`)) |
| Salvo | `app.app_del_sistema`, `app.gestionada_por_mdm` |
| Sustituye a | ACC-03, TRO-02 |

Desde una tienda del fabricante verificada pasa a «App sin icono con accesos delicados», gravedad media y guía prudente: Esta app viene de la tienda del fabricante, no muestra un icono y usa un servicio de accesibilidad junto con otro acceso delicado. Confirma que la reconoces antes de seguir usando el teléfono para el banco.

Falsos positivos conocidos:

- Una herramienta de accesibilidad o de asistencia instalada desde fuera de Google Play.
- Una app de empresa que se instaló a mano.

Cómo se puede burlar. El compilador ejecuta cada caso:

| Manera | Qué ocurre | Otra regla que la ve | De dónde sale | Nota |
| --- | --- | --- | --- | --- |
| muestra un icono con otro nombre | **No se detecta** | TRO-02, solo en laboratorio | Razonamiento, sin comprobar | Deja de estar oculta, pero conserva los accesos y la guía prudente. |
| no usa accesibilidad y se queda con ubicación y micrófono | **No se detecta** | Ninguna | Razonamiento, sin comprobar | Límite conocido. Muchas apps legítimas tienen esos permisos. El perfil y la lista de accesos sí los muestran. |
| Android no registra quién la instaló | Queda sin comprobar, y se dice | ACC-02, solo en laboratorio | Documentación de Android | Android no guarda quién la instaló, por ejemplo al instalarla por ADB. La regla queda sin comprobar y el informe lo dice. |
| viene instalada con el sistema del teléfono | **No se detecta** | Ninguna | Razonamiento, sin comprobar | Límite conocido. Exige modificar el sistema o que venga de fábrica. La regla figura como excluida, no como limpia. |

## ESP-03 · Su certificado coincide con el de una app de espionaje

Esta app está firmada con el mismo certificado que una app de espionaje conocida, así que puede ser del mismo autor. No demuestra que espíe. Pide ayuda a Seguridad desde otro teléfono antes de quitarla.

| Campo | Valor |
| --- | --- |
| Versión | 1 |
| Estado | activa |
| Clasificación | App por revisar |
| Gravedad | Media |
| Confianza | Media |
| Primer paso | No usar el banco en este teléfono, revisar las cuentas y pedir ayuda a Seguridad desde otro teléfono, y no desinstalar todavía |
| MITRE ATT&CK Mobile | ninguna |
| Condición | `identidad.solo_certificado` |
| Salvo | ninguna |
| Sustituye a | ninguna |

Falsos positivos conocidos:

- Otra app legítima del mismo desarrollador.
- Un error en la lista pública de apps de espionaje.

Cómo se puede burlar. El compilador ejecuta cada caso:

| Manera | Qué ocurre | Otra regla que la ve | De dónde sale | Nota |
| --- | --- | --- | --- | --- |
| se firma con otra clave y cambia el nombre | **No se detecta** | Ninguna | Documentación de Android | Límite conocido. Sin identidad conocida quedan las reglas de comportamiento. |
| el certificado no se puede leer | Queda sin comprobar, y se dice | Ninguna | Razonamiento, sin comprobar | La regla queda sin comprobar y el informe lo dice. |

## ESP-04 · App de supervisión

Esta app permite que otra persona supervise o controle el teléfono. Puede ser un control parental o un soporte acordado. Si no la reconoces, pide ayuda a Seguridad desde otro teléfono antes de quitarla.

| Campo | Valor |
| --- | --- |
| Versión | 1 |
| Estado | activa |
| Clasificación | App de supervisión |
| Gravedad | Alta |
| Confianza | Alta |
| Primer paso | Pedir ayuda a Seguridad desde otro teléfono antes de desinstalar: hacerlo puede alertar a quien la instaló |
| MITRE ATT&CK Mobile | ninguna |
| Condición | `identidad.supervision_confirmada` |
| Salvo | ninguna |
| Sustituye a | ninguna |

Falsos positivos conocidos:

- Un control parental o un soporte remoto que la persona conoce y acepta.

Cómo se puede burlar. El compilador ejecuta cada caso:

| Manera | Qué ocurre | Otra regla que la ve | De dónde sale | Nota |
| --- | --- | --- | --- | --- |
| se firma con otra clave | **No se detecta** | ESP-06; ESP-08, solo en laboratorio | Documentación de Android | Una copia con otra firma no recibe el trato de la app conocida. |
| cambia el nombre y la clave | **No se detecta** | Ninguna | Documentación de Android | Límite conocido. Sin identidad conocida quedan las reglas de comportamiento. |

## ESP-06 · Su nombre de paquete coincide con el de una app de espionaje

Esta app usa el mismo nombre de paquete que una app de espionaje conocida, pero no se pudo confirmar que sea ella. Cualquiera puede elegir ese nombre. Pide ayuda a Seguridad desde otro teléfono antes de quitarla.

| Campo | Valor |
| --- | --- |
| Versión | 2 |
| Estado | activa |
| Clasificación | App por revisar |
| Gravedad | Media |
| Confianza | Baja |
| Primer paso | No usar el banco en este teléfono, revisar las cuentas y pedir ayuda a Seguridad desde otro teléfono, y no desinstalar todavía |
| MITRE ATT&CK Mobile | ninguna |
| Condición | (`identidad.solo_paquete` o `identidad.firma_distinta_no_espia`) |
| Salvo | ninguna |
| Sustituye a | ninguna |

Si solo se cumple `identidad.firma_distinta_no_espia` pasa a «App sin identidad confirmada», gravedad informativa y primer paso «Confirmar si la reconoces. Si no la instalaste, pedir ayuda a Seguridad desde otro teléfono antes de desinstalar»: No pudimos confirmar la identidad de esta app. ¿La reconoces?

Falsos positivos conocidos:

- Otra app que eligió el mismo nombre de paquete.
- Una versión legítima de una app de supervisión o de ubicación cuya firma no publica la fuente.

Cómo se puede burlar. El compilador ejecuta cada caso:

| Manera | Qué ocurre | Otra regla que la ve | De dónde sale | Nota |
| --- | --- | --- | --- | --- |
| cambia el nombre y conserva la clave | **No se detecta** | ESP-03 | Documentación de Android | El certificado sigue siendo el conocido. |
| cambia el nombre y la clave | **No se detecta** | Ninguna | Documentación de Android | Límite conocido. Sin identidad conocida quedan las reglas de comportamiento. |

## ESP-07 · Coincide en parte con una app de supervisión o de doble uso

El nombre de paquete o la firma de esta app coincide con los de una app conocida que permite supervisar el teléfono o compartir la ubicación, pero no se pudo confirmar que sea ella. ¿La reconoces? Si no la instalaste tú, pide ayuda a Seguridad desde otro teléfono antes de quitarla.

| Campo | Valor |
| --- | --- |
| Versión | 1 |
| Estado | activa |
| Clasificación | App por revisar |
| Gravedad | Media |
| Confianza | Baja |
| Primer paso | Confirmar si la reconoces. Si no la instalaste, pedir ayuda a Seguridad desde otro teléfono antes de desinstalar |
| MITRE ATT&CK Mobile | ninguna |
| Condición | (`identidad.solo_paquete_no_espia` o `identidad.solo_certificado_doble_uso`) |
| Salvo | ninguna |
| Sustituye a | ninguna |

Falsos positivos conocidos:

- Un control parental o un localizador que la persona conoce y acepta.
- Otra app que eligió el mismo nombre de paquete.
- Otra app legítima del mismo autor.

Cómo se puede burlar. El compilador ejecuta cada caso:

| Manera | Qué ocurre | Otra regla que la ve | De dónde sale | Nota |
| --- | --- | --- | --- | --- |
| cambia el nombre y la clave | **No se detecta** | Ninguna | Documentación de Android | Límite conocido. Sin identidad conocida quedan las reglas de comportamiento. |
| el certificado no se puede leer | Queda sin comprobar, y se dice | Ninguna | Razonamiento, sin comprobar | La regla queda sin comprobar y el informe lo dice. |

## ESP-08 · Nombre conocido con una firma que no tenemos registrada

Esta app tiene el mismo nombre de paquete que una app conocida de supervisión o de ubicación, con una firma que no tenemos registrada. Puede ser otra versión legítima. ¿La reconoces? Si no la instalaste tú, pide ayuda a Seguridad desde otro teléfono antes de quitarla.

| Campo | Valor |
| --- | --- |
| Versión | 3 |
| Estado | experimental |
| Clasificación | App por revisar |
| Gravedad | Media |
| Confianza | Baja |
| Primer paso | Confirmar si la reconoces. Si no la instalaste, pedir ayuda a Seguridad desde otro teléfono antes de desinstalar |
| MITRE ATT&CK Mobile | ninguna |
| Condición | `identidad.firma_distinta_no_espia` |
| Salvo | ninguna |
| Sustituye a | ESP-06 |

Falsos positivos conocidos:

- Una versión legítima cuya firma no publica la fuente.
- Una app de código abierto que la persona compiló.

Cómo se puede burlar. El compilador ejecuta cada caso:

| Manera | Qué ocurre | Otra regla que la ve | De dónde sale | Nota |
| --- | --- | --- | --- | --- |
| usa otro nombre de paquete | **No se detecta** | Ninguna | Documentación de Android | Límite conocido. Deja de imitar a la app conocida, así que tampoco aprovecha su nombre. |
| el certificado no se puede leer | Queda sin comprobar, y se dice | Ninguna | Razonamiento, sin comprobar | La regla queda sin comprobar y el informe lo dice. |

## NFC-01 · App que puede hacer de tarjeta, de fuera de Google Play

Esta app no consta como instalada desde Google Play y puede hacer de tarjeta por NFC, el sistema de los pagos sin contacto. Lo necesitan las carteras, el transporte y el control de acceso. También lo usan apps que copian el pago de una tarjeta. No demuestra que lo haga. ¿La reconoces y sabes para qué la usas?

| Campo | Valor |
| --- | --- |
| Versión | 1 |
| Estado | experimental |
| Clasificación | App por revisar |
| Gravedad | Media |
| Confianza | Baja |
| Primer paso | Confirmar si la reconoces. Si no la instalaste, pedir ayuda a Seguridad desde otro teléfono antes de desinstalar |
| MITRE ATT&CK Mobile | T1644 |
| Condición | (`app.emula_tarjeta_nfc` y `app.instalador_fuera_de_play`) |
| Salvo | `app.app_del_sistema`, `app.gestionada_por_mdm` |
| Sustituye a | ninguna |

Falsos positivos conocidos:

- Una cartera, una app de transporte o una llave de acceso instalada desde otra tienda o por la empresa.
- Una herramienta de desarrollo o de lectura de tarjetas que la persona instaló.

Cómo se puede burlar. El compilador ejecuta cada caso:

| Manera | Qué ocurre | Otra regla que la ve | De dónde sale | Nota |
| --- | --- | --- | --- | --- |
| lee la tarjeta de la víctima en vez de hacer de tarjeta | **No se detecta** | Ninguna | Documentación de Android | Límite conocido. Leer no exige declarar un servicio, así que Android no lo muestra igual. El análisis del archivo puede ver que usa el lector. |
| se publica en Google Play | **No se detecta** | Ninguna | Razonamiento, sin comprobar | Límite conocido. Avisar de toda cartera de Google Play no ayudaría a nadie. |
| Android no registra quién la instaló | Queda sin comprobar, y se dice | Ninguna | Documentación de Android | Android no guarda quién la instaló, por ejemplo al instalarla por ADB. La regla queda sin comprobar y el informe lo dice. |

## NFC-02 · App de fuera de Google Play elegida para pagar sin contacto

Esta app no consta como instalada desde Google Play y es la que usa el teléfono para pagar sin contacto. Puede ser tu cartera de otra tienda. También hay estafas en las que piden instalar una app así y acercar el teléfono a un cajero: el dinero que se ingresa va a otra cuenta. Si alguien te pidió hacerlo, no lo hagas y llama a tu banco. ¿La reconoces?

| Campo | Valor |
| --- | --- |
| Versión | 1 |
| Estado | experimental |
| Clasificación | App por revisar |
| Gravedad | Alta |
| Confianza | Baja |
| Primer paso | Confirmar si la reconoces. Si no la instalaste, pedir ayuda a Seguridad desde otro teléfono antes de desinstalar |
| MITRE ATT&CK Mobile | T1644 |
| Condición | (`app.emula_tarjeta_nfc` y `app.pago_predeterminado` y `app.instalador_fuera_de_play`) |
| Salvo | `app.app_del_sistema`, `app.gestionada_por_mdm` |
| Sustituye a | NFC-01 |

Falsos positivos conocidos:

- Una cartera instalada desde la tienda del fabricante o de la empresa.
- Una app de transporte o de un banco instalada desde su propia página.

Cómo se puede burlar. El compilador ejecuta cada caso:

| Manera | Qué ocurre | Otra regla que la ve | De dónde sale | Nota |
| --- | --- | --- | --- | --- |
| no pide ser la elegida, y la víctima la abre al pagar | **No se detecta** | NFC-01, solo en laboratorio | Razonamiento, sin comprobar | NFC-01 sigue preguntando por ella, con menos gravedad. |
| lee la tarjeta de la víctima en vez de hacer de tarjeta | **No se detecta** | Ninguna | Documentación de Android | Límite conocido. Leer una tarjeta solo exige un permiso muy común, y Android no dice qué app está leyendo. |
| teléfono con Android 15 o posterior | Queda sin comprobar, y se dice | NFC-01, solo en laboratorio | Documentación de Android | Desde Android 15 solo cada app sabe si es la cartera elegida. NFC-01 sigue preguntando por ella. |

## SUP-01 · Posible imitación de la app de una entidad conocida

Esta app se parece a la de una entidad conocida, pero no lleva su firma ni consta como instalada desde Google Play. Puede ser una imitación hecha para quedarse con tus claves, o una app legítima con un nombre y un icono parecidos. No escribas claves en ella. Llama a la entidad desde otro teléfono, al número de tu tarjeta.

| Campo | Valor |
| --- | --- |
| Versión | 1 |
| Estado | inactiva |
| Clasificación | Posible suplantación |
| Gravedad | Alta |
| Confianza | Media |
| Primer paso | No usar el banco en este teléfono, revisar las cuentas y pedir ayuda a Seguridad desde otro teléfono, y no desinstalar todavía |
| MITRE ATT&CK Mobile | T1655.001 |
| Condición | (`app.instalador_fuera_de_play` y al menos 2 de (`app.nombre_parecido`, `app.icono_parecido`, `app.paquete_de_protegida`)) |
| Salvo | `app.app_del_sistema` |
| Sustituye a | ninguna |

Falsos positivos conocidos:

- Una app antigua o de otro país de la misma entidad, firmada con otra clave.
- Una app de terceros que usa el nombre y el logotipo de la entidad para algo legítimo, como cupones.

Cómo se puede burlar. El compilador ejecuta cada caso:

| Manera | Qué ocurre | Otra regla que la ve | De dónde sale | Nota |
| --- | --- | --- | --- | --- |
| imitación publicada en Google Play | **No se detecta** | Ninguna | Razonamiento, sin comprobar | Límite conocido. Allí hay muchas apps legítimas con nombres e iconos parecidos, y la guía pide dejar de usar el banco en el teléfono. |
| cambia bastante el icono | **No se detecta** | Ninguna | Razonamiento, sin comprobar | Límite conocido. Un nombre parecido, solo, señalaría a muchas apps legítimas. |
| nombre e icono propios, y pantallas falsas sobre la app del banco | **No se detecta** | Ninguna | Razonamiento, sin comprobar | No imita nada a la vista. Lo miran las reglas de comportamiento, como TRO-01. |

## TRO-01 · Posible troyano bancario

Esta app no consta como instalada desde Google Play, pide mostrarse sobre otras apps, usa un servicio de accesibilidad y puede leer los códigos que llegan por SMS o notificación. Los troyanos bancarios usan esa combinación. No demuestra que sea uno ni que haya ocurrido algo.

| Campo | Valor |
| --- | --- |
| Versión | 2 |
| Estado | experimental |
| Clasificación | Posible troyano bancario |
| Gravedad | Crítica |
| Confianza | Media |
| Primer paso | Cortar la conexión y llamar al banco desde otro teléfono |
| MITRE ATT&CK Mobile | T1417.002, T1453, T1517, T1636.004 |
| Condición | (`accesibilidad.activo` y `superposicion.declarado` y `app.instalador_fuera_de_play` y (`sms.concedido` o `notificaciones.activo`)) |
| Salvo | `app.app_del_sistema`, `app.gestionada_por_mdm` |
| Sustituye a | ACC-03 |

Desde una tienda del fabricante verificada pasa a «App con accesos potentes de la tienda del fabricante», gravedad media y guía prudente: Esta app viene de la tienda del fabricante y reúne accesos que permiten ver la pantalla y leer códigos. Confirma que la reconoces antes de seguir usando el teléfono para el banco.

Falsos positivos conocidos:

- Una app de automatización, un gestor de contraseñas o un bloqueador de llamadas instalado desde fuera de Google Play.
- Una herramienta de asistencia remota que la persona autorizó.

Cómo se puede burlar. El compilador ejecuta cada caso:

| Manera | Qué ocurre | Otra regla que la ve | De dónde sale | Nota |
| --- | --- | --- | --- | --- |
| no declara que se muestra sobre otras apps | **No se detecta** | TRO-02, solo en laboratorio | Documentación de Android | Un servicio de accesibilidad puede dibujar encima sin ese permiso. Pasa a ser una posible app de vigilancia o control remoto, con guía prudente. |
| Android no registra quién la instaló | Queda sin comprobar, y se dice | ACC-02, solo en laboratorio | Documentación de Android | Android no guarda quién la instaló, por ejemplo al instalarla por ADB. La regla queda sin comprobar y el informe lo dice. |
| lee los códigos en la pantalla o los reparte con otra app | **No se detecta** | Ninguna | Razonamiento, sin comprobar | Límite conocido. Con accesibilidad se puede leer un código en pantalla sin SMS ni notificaciones. El motor no suma los accesos de dos apps. El perfil sí dice que puede leer códigos. |
| usa un nombre de paquete parecido al del sistema | Se detecta igual | Ninguna | Razonamiento, sin comprobar | El nombre no es una señal: solo cuenta si Android dice que venía con el teléfono. |

## TRO-02 · Posible app de control remoto

Esta app no consta como instalada desde Google Play, usa un servicio de accesibilidad y puede leer los códigos que llegan por SMS o notificación. Esa combinación permite manejar el teléfono a distancia. No demuestra que lo haga ni que sea maliciosa.

| Campo | Valor |
| --- | --- |
| Versión | 2 |
| Estado | experimental |
| Clasificación | Posible app de vigilancia o control remoto |
| Gravedad | Alta |
| Confianza | Media |
| Primer paso | No usar el banco en este teléfono, revisar las cuentas y pedir ayuda a Seguridad desde otro teléfono, y no desinstalar todavía |
| MITRE ATT&CK Mobile | T1453, T1517, T1636.004 |
| Condición | (`accesibilidad.activo` y `app.instalador_fuera_de_play` y (`sms.concedido` o `notificaciones.activo`)) |
| Salvo | `superposicion.declarado`, `app.app_del_sistema`, `app.gestionada_por_mdm` |
| Sustituye a | ACC-03 |

Desde una tienda del fabricante verificada pasa a «App con accesos delicados de la tienda del fabricante», gravedad media y guía prudente: Esta app viene de la tienda del fabricante, usa un servicio de accesibilidad y puede leer códigos. Confirma que la reconoces antes de seguir usando el teléfono para el banco.

Falsos positivos conocidos:

- Una herramienta de accesibilidad, de automatización o de asistencia instalada desde fuera de Google Play.
- Un bloqueador de llamadas o de SMS de otra tienda.

Cómo se puede burlar. El compilador ejecuta cada caso:

| Manera | Qué ocurre | Otra regla que la ve | De dónde sale | Nota |
| --- | --- | --- | --- | --- |
| lee los códigos en la pantalla, sin SMS ni notificaciones | **No se detecta** | Ninguna | Razonamiento, sin comprobar | Límite conocido. Se ven igual que muchas ayudas de accesibilidad. El perfil sí dice que puede leer códigos. |
| Android no registra quién la instaló | Queda sin comprobar, y se dice | ACC-02, solo en laboratorio | Documentación de Android | Android no guarda quién la instaló, por ejemplo al instalarla por ADB. La regla queda sin comprobar y el informe lo dice. |
