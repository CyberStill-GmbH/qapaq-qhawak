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
