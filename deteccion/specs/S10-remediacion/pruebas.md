# S10 · Pruebas

**En breve.** La máquina se prueba sin Android, también con eventos en cualquier orden. Las pantallas del sistema, en emulador. Los fabricantes solo se pueden probar con teléfonos reales. *Ninguna prueba nueva existe todavía.*

| Requisito | Prueba | Entrada | Resultado esperado |
| --- | --- | --- | --- |
| R01 | `s10_r01_sin_acciones_silenciosas` | Todas las `FichaPaso` | Solo abren pantallas. El módulo no llama a API de desinstalación ni de gestos |
| R02 | `s10_r02_primer_paso_por_tipo` | Todas las reglas publicadas y una por clasificación | El primer paso de la tabla. ACC-01 pregunta si la reconoce |
| R03 | `s10_r03_supervision_pide_ayuda` | ESP-04 | Primer paso: pedir ayuda |
| R04 | `s10_r04_nunca_empieza_por_retirar` | Propiedad: hallazgos al azar | El primer paso no es accesos ni desinstalar |
| R05 | `s10_r05_troyano_y_espionaje` | TRO-01 y ESP-02 sin comprobar | Pide ayuda. Conexión y banco disponibles sin haberla recibido |
| R06 | `s10_r06_no_la_reconoce` | DOB-01, ACC-01 y ACC-03 con «no la conozco» y «no estoy segura» | Pedir ayuda |
| R07 | `s10_r07_ayuda_siempre` | Propiedad: cualquier paso | El evento de ayuda se acepta |
| R08 | `s10_r08_orden_de_accesos` | Los cuatro; solo dos; uno `no_comprobable` | El orden fijado, sin los ausentes, y «compruébalo tú» |
| R09 | `s10_r09_ficha_completa` | Todos los pasos por API 26 a 37 | Cuatro datos en cada uno |
| R09 | `s10_r09_pantallas_en_emulador` | Cada acción, en la matriz de API | Se abre o devuelve `SinPantalla`. Rótulo: emulador |
| R10 | `s10_r10_sin_pantalla_da_indicaciones` | `SinPantalla` dos veces | Indicaciones y ayuda. El paso sigue pendiente |
| R11 | `s10_r11_pantalla_falsa` | App sintética que atiende `ACCESSIBILITY_SETTINGS` | Se abre la del sistema. Si no la hay, `NoEsDelSistema` |
| R12 | `s10_r12_observado_o_dicho` | Accesibilidad con «ya lo hice» y activa; superposición en Android 10 | Sigue pendiente; y completado «según la persona» |
| R13 | `s10_r13_administradora_no_se_desinstala` | Administrador activo tras retirar accesibilidad | No ofrece desinstalar |
| R14 | `s10_r14_dialogo_cerrado` | Diálogo cerrado con la app presente; inventario incompleto; ausente con dueño del dispositivo | No cuenta como retirada en ninguno. En el último, solo si la persona lo confirma |
| R15 | `s10_r15_cada_caso_tiene_salida` | Un caso por fila | La salida de la tabla |
| R16 | `s10_r16_tercer_intento_bloquea` | Tres vueltas con el acceso activo | `Bloqueada` y pedir ayuda |
| R17 | `s10_r17_ultimo_recurso` | Propiedad: cualquier camino | Modo seguro y restablecer solo tras `Bloqueada` y ayuda recibida. El texto avisa de los datos |
| R18 | `s10_r18_reinstalada_revisa_instalador` | Caso retirado, vuelve la app y el grafo conoce al instalador | Reabierto. El instalador figura en el plan |
| R19 | `s10_r19_orden_de_grupo` | CAD-01 con dos hallazgos | Proteger una vez, accesos de ambas, instalador, la otra |
| R20 | `s10_r20_instalador_sin_hallazgo` | Instalador sin hallazgo: «lo conozco», «no lo conozco» y «no estoy segura» | Sigue; y en los otros dos, ayuda y quitar el permiso de instalar antes de desinstalar la otra |
| R21 | `s10_r21_instalador_retirado` | CAD-01 con instalador `retirado` | Lo dice. El caso sigue abierto |
| R22 | `s10_r22_continua_tras_cierre` | Fallo al guardar en cada paso; y cierre del proceso | No avanza sin guardar. Al volver mira el teléfono |
| R23 | `s10_r23_evidencia_opcional` | Saltarla en cada camino, y después leer un dato nuevo | Se llega al final. No se vuelve a pedir ni se repiten los accesos |
| R23 | `s10_r23_aviso_antes_de_guardar` | Espionaje: aceptar y rechazar el aviso, mirando todos los almacenes | Al rechazar, no se escribe ningún caso, y la línea base no contiene identificadores de reglas |
| R23 | `s10_r23_caso_sin_evidencia` | Caso con la evidencia omitida; después, una regla nueva | El archivo no contiene origen ni instalador. Se reabre como hoy |
| R24 | `s10_r24_borrar_siempre` | Propiedad: cualquier paso | El caso se borra |
| R25 | `s10_r25_recuperar_sin_promesas` | Caso retirado | Otro equipo primero, reconectar después. Sin «limpio» |
| R26 | `s10_r26_pantallas_protegidas` | **[app]** Pantallas de Qhawak, con una ventana superpuesta y otra de accesibilidad | Se anota qué bloquea cada versión. Se prueba en S13 |
| R27 | `s10_r27_abandonar_no_calma` | Plan abandonado y revisión nueva | Mismo hallazgo y gravedad |
| R28 | `s10_r28_contrato_mdm_minimo` | Ejemplos válidos e inválidos del esquema | Rechaza campos de más, sin certificado o sin caducidad. Admite `es_administradora` |
| R29 | `s10_r29_espionaje_exige_seguridad` | `posible_espionaje` y `ambiguo` sin referencia; con un simple «sí» | Rechazadas |
| R30 | `s10_r30_mdm_no_cierra` | Respuesta `aceptada` con la app presente | El paso sigue pendiente |
| R31 | `s10_r31_mdm_no_se_ofrece` | Todos los planes | Ninguno menciona el MDM |
| R32 | `s10_r32_se_la_pidieron` | DOB-01, ACC-03 y NFC-01 con «la reconozco» y: un desconocido, el banco, «no estoy segura» y «alguien que conozco» | Los tres primeros: conexión, banco y ayuda. El último: ayuda primero, sin cortar. Ninguno se cierra |
| R33 | `s10_r33_sin_otro_telefono` | «No tengo otro» en cada paso que lo pide | Otra vía. Ningún texto sugiere el banco en este teléfono |
| R34 | `s10_r34_avisa_antes_de_actuar` | Espionaje solo; con troyano; DOB-01; llegada por R32. Con temor, sin temor y sin respuesta | Aviso antes de cortar y de retirar en todos. Con temor o sin respuesta, primero ayuda |
| R35 | `s10_r35_bloqueada_sigue_protegiendo` | Bloqueada con troyano y sin él | Los consejos siguen a la vista |
| R36 | `s10_r36_sin_canal_no_hay_planes` | Compilación publicada sin canal de ayuda; y paquete de reglas | Los planes nuevos quedan apagados y siguen las guías de hoy. Las reglas se empaquetan igual |

Las pruebas actuales de la máquina siguen valiendo, salvo las que exigen entregar evidencia: se cambian con el ADR 0015 y se dice cuáles.

## Legítimos

Asistencia remota de la empresa, control parental reconocido, MDM y lector de pantalla: el plan termina en «conservar», sin retirar nada.

## Evasiones

| Evasión | Resultado esperado |
| --- | --- |
| La app vuelve a activar la accesibilidad entre dos pasos | Regresa a accesos. `evasion_recupera_accesos` |
| Cambia de icono y nombre durante el plan | El caso sigue al paquete y al certificado. `evasion_cambia_de_nombre` |

## Solo con teléfonos reales

La pantalla de administradores, el modo seguro y desactivar apps preinstaladas en Samsung, Xiaomi, Motorola y otros. **No verificado.**
