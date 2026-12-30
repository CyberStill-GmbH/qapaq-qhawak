# S10 · Pruebas

**En breve.** La máquina se prueba sin Android, también con eventos en cualquier orden. Las pantallas del sistema, en emulador. Los fabricantes solo se pueden probar con teléfonos reales. Las de la máquina están en `remediacion.rs`, y las del MDM en `contrato.rs`.

| Requisito | Prueba | Entrada | Resultado esperado |
| --- | --- | --- | --- |
| R01 | `s10_r01_sin_acciones_silenciosas` | Todas las `FichaPaso` | Solo abren pantallas. El módulo no llama a API de desinstalación ni de gestos |
| R02 | `s10_r02_primer_paso_por_tipo` | Todas las reglas publicadas y una por clasificación | El primer paso de la tabla. ACC-01 pregunta si la reconoce |
| R02 | `s10_r02_configuracion_se_explica_y_se_abre` | Un hallazgo de configuración sintético | Explicación, ajuste y comprobación. Sin caso |
| R03 | `s10_r03_supervision_pide_ayuda` | ESP-04 | Primer paso: pedir ayuda |
| R04 | `s10_r04_nunca_empieza_por_retirar` | Propiedad: hallazgos al azar | El primer paso no es accesos ni desinstalar |
| R05 | `s10_r05_troyano_y_espionaje` | TRO-01 y ESP-02 sin comprobar | Pide ayuda. Conexión y banco disponibles sin haberla recibido |
| R06 | `s10_r06_no_la_reconoce` | DOB-01, ACC-01 y ACC-03 con «no la conozco» y «no estoy segura» | Pedir ayuda |
| R07 | `s10_r07_ayuda_siempre` | Propiedad: cualquier paso | El evento de ayuda se acepta |
| R08 | `s10_r08_orden_de_accesos` | Los cuatro; solo dos; uno `no_comprobable` | El orden fijado, sin los ausentes, y «compruébalo tú» |
| R09 | `s10_r09_ficha_completa` | Todos los pasos por API 26 a 37 | Cuatro datos en cada uno |
| R09 | `s10_r09_kotlin_abre_las_mismas_pantallas` | Los nombres de Kotlin y de Rust | Iguales |
| R10 | `s10_r10_sin_pantalla_da_indicaciones` | `SinPantalla` dos veces | Indicaciones y ayuda. El paso sigue pendiente |
| R12 | `s10_r12_observado_o_dicho` | Accesibilidad con «ya lo hice» y activa; superposición en Android 10 | Sigue pendiente; y completado «según la persona» |
| R13 | `s10_r13_administradora_no_se_desinstala` | Administrador activo tras retirar accesibilidad | No ofrece desinstalar |
| R14 | `s10_r14_dialogo_cerrado` | Diálogo cerrado con la app presente; inventario incompleto; ausente con dueño del dispositivo | No cuenta como retirada en ninguno. En el último, solo si la persona lo confirma |
| R15 | `s10_r15_cada_caso_tiene_salida` | Un caso por fila | La salida de la tabla |
| R16 | `s10_r16_tercer_intento_bloquea` | Tres vueltas con el acceso activo | `Bloqueada` y pedir ayuda |
| R17 | `s10_r17_ultimo_recurso` | Propiedad: cualquier camino | Modo seguro y restablecer solo tras `Bloqueada` y ayuda recibida. El texto avisa de los datos |
| R17 | `s10_r17_solo_tras_bloqueo_y_ayuda` | Propiedad: cualquier camino | Lo mismo. Cortar la conexión, siempre a la vista si puede ser un troyano |
| R18 | `s10_r18_reinstalada_revisa_instalador` | Caso retirado, vuelve la app y el grafo conoce al instalador | Reabierto. El instalador figura en el plan |
| R19 | `s10_r19_orden_de_grupo` | CAD-01 con dos hallazgos | Proteger una vez, accesos de ambas, instalador, la otra |
| R20 | `s10_r20_instalador_sin_hallazgo` | Instalador sin hallazgo: «lo conozco», «no lo conozco» y «no estoy segura» | Sigue; y en los otros dos, ayuda y quitar el permiso de instalar antes de desinstalar la otra |
| R20 | `s10_r20_instalador_con_aviso_sin_caso` | Instalador con hallazgo: «la reconozco» | `con_aviso`, y pide abrir su caso |
| R20 | `s10_r20_ayuda_comun_con_salida` | No reconoce al instalador de un troyano | Pide ayuda, y se puede dar por recibida |
| R19 | `s10_r19_el_banco_de_otra_app` | El banco ya avisado por otra app | Se pide otra vez |
| R21 | `s10_r21_instalador_retirado` | CAD-01 con instalador `retirado` | Lo dice. El caso sigue abierto |
| R22 | `s10_r22_continua_tras_cierre` | Fallo al guardar en cada paso; y cierre del proceso | No avanza sin guardar. Al volver mira el teléfono |
| R22 | `s10_r22_abre_los_casos_antiguos` | Nueve archivos con el formato de la entrega 3 | Se abren en el mismo paso |
| R23 | `s10_r23_evidencia_opcional` | Saltarla en cada camino, y después leer un dato nuevo | Se llega al final. No se vuelve a pedir ni se repiten los accesos |
| R23 | `s10_r23_aviso_antes_de_guardar` | Espionaje: aceptar y rechazar el aviso, mirando todos los almacenes | Al rechazar, no se escribe ningún caso, y la línea base no contiene identificadores de reglas |
| R23 | `s10_r23_caso_sin_evidencia` | Caso con la evidencia omitida; después, una regla nueva | El archivo no contiene origen ni instalador. Se reabre como hoy |
| R23 | `s10_r23_el_temor_no_se_guarda` | «Temo por mi seguridad» | No está en el archivo |
| R23 | `s10_r23_pasa_a_doble_uso_y_avisa` | Un caso sin aviso suma una regla de doble uso | Avisa de que está guardado |
| R24 | `s10_r24_borrar_siempre` | Propiedad: cualquier paso | El caso se borra |
| R25 | `s10_r25_recuperar_sin_promesas` | Caso retirado | Otro equipo primero, reconectar después. Sin «limpio» |
| R26 | `s10_r26_pantallas_protegidas` | **[app]** Pantallas de Qhawak, con una ventana superpuesta y otra de accesibilidad | Se anota qué bloquea cada versión. Se prueba en S13 |
| R27 | `s10_r27_abandonar_no_calma` | Plan abandonado y revisión nueva | Mismo hallazgo y gravedad |
| R28 | `s10_r28_contrato_mdm_minimo` | Ejemplos válidos e inválidos del esquema | Rechaza campos de más, sin certificado o sin caducidad. Admite `es_administradora` |
| R29 | `s10_r29_espionaje_exige_seguridad` | `posible_espionaje` y `ambiguo` sin referencia; con un simple «sí» | Rechazadas |
| R30 | `s10_r30_mdm_no_cierra` | Respuesta `aceptada` con la app presente | El paso sigue pendiente |
| R31 | `s10_r31_mdm_no_se_ofrece` | Todos los planes | Ninguno menciona el MDM |
| R32 | `s10_r32_se_la_pidieron` | DOB-01, ACC-03 y NFC-01 con «la reconozco» y: un desconocido, el banco, «no estoy segura» y «alguien que conozco» | Los tres primeros: conexión, banco y ayuda. El último: ayuda primero, sin cortar. Ninguno se cierra |
| R32 | `s10_r32_llamada_en_curso` | «Hay alguien conectado», sin temor | Dice que cuelgue. Cortar, primero. Pedir ayuda puede ir antes |
| R32 | `s10_r32_guiada_no_se_conserva` | La guio un desconocido y quiere conservarla, también tras volver a pedir ayuda | Rechazado |
| R32 | `s10_r32_troyano_conservado_pregunta` | Conservar un posible troyano | Antes pregunta quién se la pidió |
| R33 | `s10_r33_sin_otro_telefono_no_atrapa` | Sin otro teléfono, con ayuda recibida | Sigue, con el consejo a la vista |
| R33 | `s10_r33_sin_otro_telefono` | «No tengo otro» en cada paso que lo pide | Otra vía. Ningún texto sugiere el banco en este teléfono |
| R34 | `s10_r34_avisa_antes_de_actuar` | Espionaje solo; con troyano; DOB-01; llegada por R32. Con temor, sin temor y sin respuesta | Aviso antes de cortar y de retirar en todos. Con temor o sin respuesta, primero ayuda |
| R34 | `s10_r34_no_apagar_un_lector_de_pantalla_sin_avisar` | Lector de pantalla de fuera de Play | Avisa y puede conservarlo |
| R35 | `s10_r35_cerrar_no_tranquiliza` | Seguridad se encarga, con la app instalada | Siguen los consejos |
| R35 | `s10_r35_bloqueada_sigue_protegiendo` | Bloqueada con troyano y sin él | Los consejos siguen a la vista |
| R36 | `s10_r36_sin_canal_no_hay_planes` | Compilación publicada sin canal de ayuda; y paquete de reglas | Los planes nuevos quedan apagados y siguen las guías de hoy. Las reglas se empaquetan igual |

**Pruebas anteriores que cambiaron con el ADR 0015**, en `maquina.rs` y `respuesta.rs`: las que entregaban la evidencia la saltan; las que cerraban con «la reconozco» contestan además quién se la pidió; y sin contestar si teme, el banco va antes que cortar la conexión.

## En emulador

`comprobar-en-emulador.sh`, de Android 8 a 17. R09: hay una pantalla del sistema para cada acción, y cuatro se abren de verdad: accesibilidad, administradores, ficha de la app y desinstalar. R11: una app sintética se ofrece como pantalla de accesibilidad y no se elige. R01: abrir el diálogo no desinstala.

Además, `s10_r22_todo_junto` y `s10_r22_json_tocado` mezclan al azar eventos, revisiones, grupos y archivos alterados.

## Legítimos

Asistencia remota de la empresa, control parental reconocido, MDM y lector de pantalla: el plan termina en «conservar», sin retirar nada.

## Evasiones

| Evasión | Resultado esperado |
| --- | --- |
| La app vuelve a activar la accesibilidad entre dos pasos | Regresa a accesos. `s10_r13_evasion_recupera_accesos` |
| Cambia de icono y nombre durante el plan | El caso sigue al paquete y al certificado. `s10_r22_evasion_cambia_de_nombre` |

## Solo con teléfonos reales

La pantalla de administradores, el modo seguro y desactivar apps preinstaladas en Samsung, Xiaomi, Motorola y otros. **No verificado.**
