# Guías para revisar con el SOC

<!-- Generado con `qhawak-lab guias`. No editar a mano. -->

**En breve.** Estos son todos los textos que ve la persona al seguir un plan. Salen del código, así que lo que se apruebe aquí es lo que se enseña. **Nada está aprobado todavía.** Para pedir un cambio, basta citar el código entre comillas invertidas.

## Qué hace falta de Seguridad

| | Qué | Por qué |
| --- | --- | --- |
| 1 | Al menos un canal de ayuda: nombre, teléfono, horario y fecha en que se comprobó | Sin él, los planes no se activan en la app publicada |
| 2 | Revisar los textos, sobre todo los de violencia de pareja y los de una llamada falsa en curso | Un consejo mal puesto puede poner en peligro a alguien |
| 3 | Decidir cuántos días se guarda un caso cerrado. Propuesta: 90 | Sirve para reabrirlo si la app vuelve. Quien use el teléfono podría verlo |
| 4 | Decir cómo recibe Seguridad los datos de la app | Hoy solo se guardan en el teléfono |
| 5 | ¿Vuelve a avisar una app que la persona decidió conservar cada vez que se actualiza? | Hoy sí. Avisar mucho enseña a no mirar; no avisar deja pasar una actualización dañina |
| 6 | Que lea los textos una organización que acompañe a víctimas de violencia de pareja | Lo recomendó un revisor. Nadie con esa experiencia los ha visto |
| 7 | Nombrar a dos personas que aprueben una excepción de reglas | El procedimiento ya las exige |

**No los inventa este motor.** Los teléfonos deben salir de una fuente oficial.

## Por dónde empieza cada caso

```mermaid
flowchart TB
    accTitle: Primer paso de cada caso
    accDescr: Un posible troyano empieza por cortar la conexión y llamar al banco. El posible espionaje empieza por pedir ayuda. Una duda empieza por preguntar si la reconoce y quién se la pidió. Ninguno empieza por desinstalar.
    A["Posible troyano"] --> B["Cortar la conexión<br/>y llamar al banco"]
    C["Posible espionaje,<br/>supervisión o ambiguo"] --> D["Pedir ayuda desde<br/>otro teléfono"]
    E["Duda"] --> F{"¿La reconoce?"}
    F -->|"No, o no sabe"| D
    F -->|"Sí"| G{"¿Se la pidió alguien?"}
    G -->|"Nadie"| H["Se conserva"]
    G -->|"Un conocido o su trabajo"| D
    G -->|"Un desconocido, el banco,<br/>soporte o no sabe"| I["Cortar, banco y ayuda"]
    B --> J["Quitar accesos, desinstalar,<br/>comprobar y cambiar claves"]
    D --> J
    I --> J
```

*Qué mirar: ninguna flecha lleva directamente a desinstalar.*

**Si teme por su seguridad, o no contesta**, el orden pasa a ser: pedir ayuda, llamar al banco y, al final, cortar la conexión, que es lo que más se nota. Los tres siguen a la vista y ninguno espera a otro. Que teme no queda guardado en el teléfono.

**Si hay alguien conectado ahora y no teme**, cortar la conexión va primero.

**Conservar una app** pregunta siempre quién se la pidió. Si la guio un desconocido, solo Seguridad puede cerrar el caso.

## Guía de cada hallazgo

Se ven siempre, también sin canal de ayuda.

**`revisar_en_ajustes`**

1. Comprueba en Ajustes si lo reconoces y si lo necesitas.

**`pedir_ayuda_antes_de_desinstalar`**

1. No desinstales la app todavía: hacerlo puede avisar a quien la instaló.
2. Pide ayuda a Seguridad desde otro teléfono.

**`confirmar_si_la_reconoces`**

1. ¿La reconoces? Si la instalaste tú y la necesitas, puedes conservarla.
2. Si no la instalaste tú, no la desinstales todavía: hacerlo puede avisar a quien la instaló.
3. En ese caso, pide ayuda a Seguridad desde otro teléfono.

**`cortar_conexion_y_llamar_al_banco`**

1. Corta la conexión: activa el modo avión y apaga el wifi.
2. Llama a tu banco desde otro teléfono.
3. No escribas claves en este teléfono.

**`prudente`**

1. No uses apps bancarias ni escribas claves en este teléfono.
2. Desde otro teléfono, revisa tus cuentas y llama al banco si ves algo raro.
3. Pide ayuda a Seguridad desde otro teléfono.
4. No desinstales la app todavía.

## Pasos

Qué toca ahora.

| Código | Texto |
| --- | --- |
| `reconocer` | Decir si reconoces la app y si la necesitas |
| `quien_la_pidio` | Decir si alguien te pidió instalarla, o está conectado ahora, y quién |
| `pedir_ayuda` | Pedir ayuda a Seguridad desde otro teléfono. No desinstales la app todavía |
| `cortar_conexion` | Activar el modo avión y apagar el wifi |
| `llamar_al_banco` | Llamar a tu banco desde otro teléfono, al número de tu tarjeta. No al que te dieron en una llamada o un mensaje |
| `usar_otro_telefono` | Usar otro teléfono para el banco, las claves y hablar de esto |
| `guardar_evidencia` | Decidir si guardas los datos de la app para entregárselos a Seguridad. Puedes saltarlo |
| `quitar_accesos` | Quitarle los accesos, uno por uno y en orden |
| `desinstalar` | Desinstalarla con el diálogo de Android |
| `comprobar` | Comprobar que ya no está instalada |
| `recuperar_cuentas` | Cambiar tus claves y revisar tus cuentas desde otro teléfono |
| `cerrado` | Este caso está cerrado. Solo trata de esta app |

## Avisos junto a un paso

Se muestran antes de que la persona actúe.

| Código | Texto |
| --- | --- |
| `podrian_notarlo` | Si alguien te vigila, puede notar este paso. Hazlo cuando te sientas a salvo |
| `otra_via` | Si no tienes otro teléfono, pide prestado uno a alguien de confianza o ve a una agencia de tu banco o financiera |
| `no_usar_el_banco` | No uses apps bancarias ni escribas claves en este teléfono |
| `seguir_sin_conexion` | Mantén este teléfono sin conexión |
| `reconectar` | Vuelve a conectar este teléfono solo después de cambiar las claves |
| `cuelga` | Si hay alguien al teléfono contigo, o manejando tu pantalla, cuelga ahora |
| `si_la_necesitas` | Si usas esta app para leer la pantalla o manejar el teléfono, no la apagues: pide ayuda a Seguridad o elige conservarla |
| `podras_conservarla` | Si la pusiste tú y la necesitas, como un control parental, díselo a Seguridad. Después podrás conservarla |
| `confirma_con_tu_trabajo` | Pregunta en tu trabajo si es suya, por un contacto que ya tenías. No uses el que te dio quien te pidió instalarla |
| `claves_compartidas` | Si alguien conoce tus claves o comparte tus cuentas, puede notar el cambio. Decídelo antes con quien te ayuda |
| `cambiar_claves` | Cambia tus claves desde otro teléfono, aunque la app siga aquí |
| `evidencia_se_pierde` | Si lo saltas y desinstalas, Seguridad no podrá ver esos datos |
| `se_guarda_aqui` | Para continuar después, Qhawak guarda en este teléfono el nombre de la app, su firma, su versión, sus accesos, los avisos y por dónde vas. Quien use este teléfono podría verlo. Puedes seguir sin guardarlo o borrarlo cuando quieras |
| `no_puedes_desinstalarla` | Venía con el teléfono: intenta desactivarla en su ficha |

## Preguntas junto a un paso

Se pueden dejar sin contestar. Sin respuesta, se actúa con la mayor prudencia.

| Código | Texto |
| --- | --- |
| `teme` | ¿Temes por tu seguridad si alguien nota lo que haces en este teléfono? Si dices que sí, no queda guardado aquí |
| `hay_alguien` | ¿Hay alguien al teléfono contigo, o manejando tu pantalla, ahora mismo? |

## ¿Alguien te pidió instalarla?

Se pregunta siempre antes de aceptar «la reconozco»: a la víctima de una llamada falsa le hicieron instalarla.

| Código | Texto |
| --- | --- |
| `nadie` | Nadie. La instalé yo, por mi cuenta, y nadie está conectado |
| `alguien_conocido` | Alguien que conozco |
| `mi_trabajo` | Mi trabajo |
| `desconocido` | Alguien que no conozco, o que dijo ser del banco o de soporte |
| `no_esta_segura` | No estoy segura o seguro |

## Accesos que se quitan, en este orden

La accesibilidad primero: con ella, la app puede deshacer los demás pasos.

| Código | Texto |
| --- | --- |
| `accesibilidad` | Apaga su servicio de accesibilidad |
| `administrador` | Desactívala como administradora del teléfono |
| `notificaciones` | Quítale el acceso a las notificaciones |
| `superposicion` | Quítale el permiso de mostrarse sobre otras apps |

## Qué pantalla abre cada paso

Qhawak solo la abre. Si la primera no existe se prueba la segunda, y si tampoco, se explica por escrito.

| Paso | Android 8 a 10 | Desde Android 11 | Si no está | Cómo se comprueba | Si falla |
| --- | --- | --- | --- | --- | --- |
| Apaga su servicio de accesibilidad | Servicios de accesibilidad | Servicios de accesibilidad | Ajustes | Se mira el teléfono | Volver a intentarlo. Al tercer intento, pedir ayuda |
| Desactívala como administradora del teléfono | Apps de administración del dispositivo | Apps de administración del dispositivo | Seguridad | Se mira el teléfono | Volver a intentarlo. Al tercer intento, pedir ayuda |
| Quítale el acceso a las notificaciones | Apps que leen las notificaciones | Acceso a notificaciones de esa app | Apps que leen las notificaciones | Se mira el teléfono | Volver a intentarlo. Al tercer intento, pedir ayuda |
| Quítale el permiso de mostrarse sobre otras apps | Mostrar esa app sobre otras | Apps que se muestran sobre otras | Información de la app | Se mira el teléfono. Hasta Android 10, lo dice la persona | Volver a intentarlo. Al tercer intento, pedir ayuda |
| Quítale el permiso de instalar apps | Permitir que esa app instale otras | Permitir que esa app instale otras | Seguridad | Se mira el teléfono. Hasta Android 10, lo dice la persona | Explicarlo por escrito y ofrecer ayuda. No darlo por hecho |
| Desactívala, si venía con el teléfono | Información de la app | Información de la app | Ajustes | Consta como desactivada | Pedir ayuda a Seguridad desde otro teléfono |
| Desinstálala | Diálogo para desinstalar | Diálogo para desinstalar | Información de la app | Ya no está en la lista de apps | Mirar otra vez sus accesos: alguno puede impedirlo |
| Activa el modo avión y apaga el wifi | Modo avión | Modo avión | Redes e internet | Lo dice la persona | Explicarlo por escrito y ofrecer ayuda. No darlo por hecho |
| Ajuste de riesgo: «Depuración USB activada» | Opciones de desarrollador | Opciones de desarrollador | Ajustes | Se mira el teléfono | Explicarlo por escrito y ofrecer ayuda. No darlo por hecho |
| Ajuste de riesgo: «Depuración inalámbrica activada» | Opciones de desarrollador | Opciones de desarrollador | Ajustes | Se mira el teléfono | Explicarlo por escrito y ofrecer ayuda. No darlo por hecho |
| Ajuste de riesgo: «Opciones de desarrollador activadas» | Opciones de desarrollador | Opciones de desarrollador | Ajustes | Se mira el teléfono | Explicarlo por escrito y ofrecer ayuda. No darlo por hecho |
| Ajuste de riesgo: «Sin PIN, patrón ni contraseña» | Seguridad | Seguridad | Ajustes | Se mira el teléfono | Explicarlo por escrito y ofrecer ayuda. No darlo por hecho |
| Ajuste de riesgo: «La red activa pasa por una VPN» | VPN | VPN | Ajustes | Se mira el teléfono | Explicarlo por escrito y ofrecer ayuda. No darlo por hecho |
| Ajuste de riesgo: «Hay indicios de acceso root» | Ninguna: se explica por escrito | Ninguna: se explica por escrito | Ninguna: se explica por escrito | Se mira el teléfono | Explicarlo por escrito y ofrecer ayuda. No darlo por hecho |
| Ajuste de riesgo: «Hay algún certificado raíz añadido» | Seguridad | Seguridad | Ajustes | Se mira el teléfono | Explicarlo por escrito y ofrecer ayuda. No darlo por hecho |
| Ajuste de riesgo: «Alguien administra el teléfono o este perfil» | Apps de administración del dispositivo | Apps de administración del dispositivo | Ajustes | Se mira el teléfono | Explicarlo por escrito y ofrecer ayuda. No darlo por hecho |
| Ajuste de riesgo: «Su parche de seguridad tiene más de un año» | Ajustes | Ajustes | Ninguna: se explica por escrito | Se mira el teléfono | Explicarlo por escrito y ofrecer ayuda. No darlo por hecho |

## Cuando no se puede seguir en el teléfono

Se vuelve a pedir ayuda. Siguen a la vista no usar el banco aquí y cambiar las claves desde otro teléfono.

| Código | Texto |
| --- | --- |
| `intentos` | Se intentó tres veces y no se pudo quitar |
| `duena_del_dispositivo` | Administra todo el teléfono, y Android no deja quitarla |
| `del_sistema` | Venía con el teléfono y no se puede desinstalar |
| `otro_perfil` | Está en otro perfil, que Qhawak no puede ver |

## Último recurso

Solo con el caso bloqueado y con Seguridad ya acompañando.

| Código | Texto |
| --- | --- |
| `modo_seguro` | Arrancar en modo seguro. Cambia en cada fabricante: Seguridad te dirá cómo |
| `restablecer` | Restablecer el teléfono. Borra todo lo que tiene: fotos, mensajes y apps. Restaurar después una copia puede traer la app de vuelta |

## Quién instaló la app

Cuando dos apps están relacionadas.

| Código | Texto |
| --- | --- |
| `con_aviso` | Tiene su propio aviso. Se desinstala antes, para que no vuelva a instalar la otra |
| `por_reconocer` | Instaló o actualizó una app con un aviso. No significa que sea mala. ¿La reconoces? |
| `reconocida` | La reconoces. No hay que tocarla |
| `no_reconocida` | No la reconoces. No la desinstales todavía: pide ayuda y quítale el permiso de instalar apps |
| `ya_no_esta` | Ya no está instalada. Eso no resuelve el aviso de la otra app |
| `sin_confirmar` | No se pudo confirmar si sigue instalada |

## ¿Reconoces a quien la instaló?

Solo si no tiene un aviso propio.

| Código | Texto |
| --- | --- |
| `la_reconoce` | La reconozco y la uso |
| `no_la_reconoce` | No la reconozco, o no estoy segura o seguro |

## Resultado de la comprobación

Después de desinstalar.

| Código | Texto |
| --- | --- |
| `resuelto` | La app de este aviso ya no está, y no se encontró nada relacionado con ella. Esto no dice nada de las demás apps |
| `resuelto_con_restos` | La app de este aviso ya no está, pero quedan cosas relacionadas con ella. Revísalas |
| `sigue_presente` | Sigue instalada |
| `no_se_pudo_comprobar` | No se pudo comprobar todo |

## Qué faltó por comprobar

Con uno solo de estos, nunca se dice «resuelto».

| Código | Texto |
| --- | --- |
| `revision_anterior` | La revisión es anterior a la desinstalación. Hay que hacer otra |
| `lista_incompleta` | Android no dio la lista completa de apps |
| `accesos_vivos` | Ya no sale en la lista, pero algún permiso puede seguir a su nombre. Algo no cuadra |
| `administracion` | Este teléfono puede estar administrado, y quien lo administra puede ocultar apps. En un teléfono del trabajo siempre sale esto: no significa que haya algo malo |
| `otra_firma` | Hay una app con el mismo nombre, pero hecha por otro autor. Puede ser la original. Comprueba que la instalaste tú desde la tienda oficial |
| `del_sistema` | Pudo venir con el teléfono, y entonces seguiría ahí, desactivada |
| `archivada` | No se sabe si Android guardó sus datos para restaurarla |
| `su_firma` | No se pudo buscar otras apps del mismo autor |
| `firmas_de_otras` | De alguna app no se pudo saber el autor |
| `apps_sin_leer` | Alguna app no se pudo revisar |
| `quien_la_trajo` | No consta qué app la instaló, y podría seguir aquí. Si la que quitaste vuelve a aparecer, pide ayuda a Seguridad desde otro teléfono |
| `quien_instalo` | De alguna app no se sabe quién la instaló, y la que quitaste podía instalar otras |

## Avisos de la comprobación

No cambian el resultado.

| Código | Texto |
| --- | --- |
| `otro_perfil` | Solo se miró este perfil. Si usas otro, como el de trabajo, búscala también ahí |
| `pudo_instalar_otras` | Pudo instalar otras apps sin que quede constancia. Mira si hay alguna que no reconozcas |

## Restos

Nunca se llaman malware ni se aconseja desinstalarlos.

| Código | Texto |
| --- | --- |
| `archivada` | Android la archivó: quedan sus datos y se puede restaurar. Termina de borrarla en Ajustes |
| `la_instalo` | La instaló o actualizó la app que quitaste |
| `la_trajo` | Instaló o actualizó la app que quitaste, y podría volver a hacerlo |
| `misma_firma` | Es del mismo autor que la app que quitaste. Puede ser de la misma empresa |

## Cómo termina un caso

Se refiere a esa app, nunca a todo el teléfono.

| Código | Texto |
| --- | --- |
| `conservada` | La persona decidió conservar la app |
| `retirada` | La app ya no está instalada |
| `desactivada` | La desactivaste. Venía con el teléfono y sigue en él, sin funcionar |
| `sin_comprobar` | Nos dijiste que la quitaste, y no se pudo comprobar |
| `derivada` | Seguridad sigue el caso con la persona. La app puede seguir instalada |
