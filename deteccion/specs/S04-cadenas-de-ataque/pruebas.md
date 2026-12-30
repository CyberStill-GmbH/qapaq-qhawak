# S04 · Pruebas

**En breve.** Cada cadena tiene un caso que la reconoce, un legítimo parecido, uno incompleto y dos evasiones. Están en `cli/tests/cadenas.rs`, con las reglas y las cadenas reales.

| Requisito | Prueba | Entrada | Resultado esperado |
| --- | --- | --- | --- |
| R01 | `s04_r01_etapas_cerradas` | Cadena con una etapa inventada | El compilador la rechaza |
| R02 | `s04_r02_engano_no_observable` | Las cinco cadenas | Engaño `no_observable` o sin declarar |
| R03 | `s04_r03_orden_posible_no_es_determinante` | Actualización y acceso en la misma ventana entre revisiones; y otro par sin cruce | `Posible` y texto «posiblemente»; `Seguro` y «primero… después». Misma confianza en los dos |
| R04 | `s04_r04_las_cinco_compilan` | Los YAML de CAD-01 a CAD-05 | Compilan |
| R04 | `s04_r04_tecnicas_vigentes` | Parejas de la tabla y datos de ATT&CK 20.2; una pareja válida pero fuera de la tabla | Todas existen, ninguna retirada. La de fuera no compila |
| R05 | `s04_r05_dice_lo_que_falta` | CAD-01 sin ningún acceso a códigos | «No se vio que pueda leer códigos» |
| R05 | `s04_r05_no_contradice_al_perfil` | ACC-03 sin SMS: accesibilidad que lee la pantalla; solo con eventos; con alcance ilegible | Observada, observada y `no_comprobable`. Nunca la frase anterior |
| R06 | `s04_r06_intervalos_abiertos` | Todas las combinaciones de extremos ausentes | La fila de la tabla de tiempo |
| R06 | `s04_r06_fecha_sin_zona` | Dos revisiones en días seguidos | `Posible`: con la zona desconocida pueden cruzarse |
| R07 | `s04_r07_acceso_entre_revisiones` | Sin SMS el día 1, con SMS el 9 y otra revisión el 10 | Entre el 1 y el 9, también el día 10. Si nunca constó sin él, desde la instalación |
| R08 | `s04_r08_ilegible_no_es_sin_acceso` | Día 1 sin, día 5 `no_comprobable`, día 9 con | Entre el día 1 y el 9 |
| R09 | `s04_r09_reloj_atrasado` | La revisión nueva es anterior a la última | Extremos abiertos y aviso de reloj |
| R09 | `s04_r09_hecho_en_el_futuro` | Reloj adelantado, actualización y reloj devuelto | La actualización queda sin extremos. CAD-05 se reconoce con orden desconocido |
| R09 | `s04_r09_contradice_el_inventario` | Instalada «antes» de un inventario completo en el que no estaba | Sin extremos y aviso de reloj |
| R09 | `s04_r09_viajar_no_es_retroceder` | Un día menos en la fecha local, con el instante posterior | Sin aviso de reloj |
| R10 | `s04_r10_orden_contrario_no_oculta` | TRO-01 con todos sus accesos ganados, con seguridad, antes de la actualización | Sin CAD-05. TRO-01 intacta |
| R11 | `s04_r11_sin_regla_no_hay_cadena` | Propiedad: grafos al azar sin hallazgos | Ningún grupo |
| R11 | `s04_r11_pulsar_atras_no_es_control` | TRO-02 con un servicio sin capacidades | Sin CAD-02 ni T1516 |
| R12 | `s04_r12_obligatoria_ilegible` | TRO-01, TRO-02 y ACC-03 en Android 10, sin iniciador | Ninguna cadena ni título. Hallazgos iguales, con la nota |
| R13 | `s04_r13_completa_o_incompleta` | CAD-01 con todo; y sin ocultamiento | «Completa» e «incompleta» |
| R14 | `s04_r14_solo_une_instalo` | Dos apps con el mismo certificado, el mismo día y los mismos accesos | Dos hallazgos separados |
| R14 | `s04_r14_quien_actualiza_no_es_origen` | A instala B, C la actualiza | CAD-01 con A. C no figura como origen |
| R15 | `s04_r15_instalador_retirado` | Instalador visto en la revisión 1 y ausente en la 2 | CAD-01, con fecha y «ya no está». Sin decir quién lo quitó |
| R16 | `s04_r16_instalador_nunca_visto` | B con accesos de ACC-02 y sin origen | Sin CAD-01. «No se sabe quién la instaló». ACC-02 alta y prudente |
| R17 | `s04_r17_acc_03_en_cadena` | B con ACC-03, instalada por A | CAD-01 con ACC-03 en control. Clasificación `revisar`, gravedad media y título neutro |
| R18 | `s04_r18_doble_uso_sigue_igual` | DOB-01 en CAD-02; y ESP-04 en CAD-03 | `doble_uso` con su pregunta; `app_de_supervision` con pedir ayuda |
| R19 | `s04_r19_un_hallazgo_con_miembros` | TRO-01 y ACC-03 sustituida | Un grupo. Los dos nombres en la lista |
| R20 | `s04_r20_gravedad_no_supera` | Propiedad: grupos al azar | Igual a la mayor de los miembros |
| R21 | `s04_r21_guia_mas_protectora` | B con TRO-01 instalada por A con ESP-06 | Guía combinada prudente **y** los pasos cortar la conexión, llamar al banco y pedir ayuda |
| R21 | `s04_r21_agrupar_no_quita_pasos` | Propiedad: grupos al azar | Todo paso de protección de cada miembro está en la unión, en el orden fijado |
| R21 | `s04_r21_conservar_no_se_mezcla` | TRO-01 en una app y ACC-03 en otra | «Puedes conservarla» solo aparece junto a la segunda |
| R22 | `s04_r22_no_abre_p11` | CAD-03 con ESP-02 y con ESP-01 | P11 solo con ESP-01 |
| R23 | `s04_r23_una_sola_vez` | Un hallazgo en CAD-01 y CAD-05 | Un grupo con las dos cadenas |
| R24 | `s04_r24_recorte_deja_ver_lo_distinto` | Muchas apps con TRO-01 y una con ESP-04, por encima del tope | La de ESP-04 se ve. Total correcto y lista completa en el informe |
| R25 | `s04_r25_fuera_de_cadena_intacto` | ACC-01 suelta | Igual que hoy |
| R28 | `s04_r28_titulo_neutro` | Tienda que instala un antirrobo con ACC-03; app sin icono con ESP-03 | Título sin «troyano», «espía» ni «vigilante» |
| R28 | `s04_r28_titulo_de_troyano` | B con TRO-01 instalada por A; y otro con ESP-01 y TRO-01 | «Posible troyano», sin nombrar a A; y las dos cosas |
| R28 | `s04_r28_confianza_del_titulo` | CAD-01 solo con ACC-03; CAD-03 con ESP-04 | Confianza de `ControlAmplio` y de `Supervision`, nombradas así |
| R25 | `s04_r25_todo_hallazgo_sigue_en_el_informe` | Propiedad: con y sin cadenas | El mismo informe, salvo las historias |
| R05 | `s04_r05_el_informe_cumple_su_esquema` | Informes con cadenas, notas y reloj movido | Cumplen el esquema JSON |
| R05 | `s04_r05_desactivada_no_se_oculta` | Tienda desactivada en Ajustes | No cuenta como oculta |
| R05 | `s04_r05_actualizacion_vieja_y_acceso_reciente` | Actualizada, dos revisiones limpias y accesos después | CAD-05, y dice que pueden no tener relación |
| R07 | `s04_r07_reinstalar_empieza_de_nuevo` | Desinstalada y vuelta a instalar desde otra app | CAD-01, sin aviso de reloj ni «la instaló» |
| R09 | `s04_r09_una_revision_cortada_no_es_un_reloj_movido` | Se actualiza antes de una revisión que no llega a leerla | Sin aviso de reloj |
| R09 | `s04_r09_cambio_de_certificado_sin_aceptar` | Otra clave, sin aceptar, y accesos después | CAD-05, sin aviso de reloj |
| R12 | `s04_r12_revision_anterior_con_dudas` | La revisión anterior dejó una regla pendiente | Sin CAD-05 y con nota |
| R21 | `s04_r21_no_desinstalar_lleva_el_aviso` | TRO-01 con el icono ilegible; ESP-03 sin icono | El aviso de vigilancia, primero |
| R24 | `s04_r24_quien_instalo_a_las_demas_se_ve` | Administradora que instaló siete apps | Se ve. Cuenta las apps plegadas |
| R29 | `s04_r29_no_atribuye_origen_a_quien_vino_de_play` | Instalador recordado de Play y no leído hoy | Entrada sin comprobar |
| R29 | `s04_r29_quien_instala_no_se_acusa` | Tienda sin hallazgo que instaló a B con TRO-01 | La tienda, sin gravedad ni clasificación. Lo dice |
| R26 | `s04_r26_apagada_en_publicacion` | Paquete de publicación | Sin cadenas. Informe idéntico al actual, byte a byte |
| R26 | `s04_r26_validador` | Cadena que declara gravedad; cadena sin regla obligatoria | Rechazadas |
| R27 | `s04_r27_orden_indiferente` | Propiedad: apps en cualquier orden | Bytes idénticos |
| R30 | `s04_r30_el_contexto_va_aparte` | CAD-03 instalada por ADB, con y sin todos los datos del teléfono | El mismo grupo, salvo `contexto` |

## Por cadena

| Cadena | Reconoce | Legítimo parecido | Incompleta |
| --- | --- | --- | --- |
| CAD-01 | A instala B, y B cumple TRO-01 | Tienda alternativa que instala un gestor de contraseñas, sin hallazgo, o un antirrobo con ACC-03: título neutro | Sin robo de códigos. Con el instalador nunca visto no hay cadena |
| CAD-02 | DOB-01 con accesibilidad que toca | Asistencia remota de la empresa: mismo resultado, solo pregunta | Sin robo de códigos. Con el detalle de accesibilidad ilegible no hay cadena |
| CAD-03 | ESP-02 sin icono | Control parental identificado: ESP-04, mantiene «supervisión» | Sin administración. Con el icono no comprobable no hay cadena |
| CAD-04 | NFC-01 y notificaciones | Cartera o transporte de fuera de Play: pregunta, media | Sin robo de códigos |
| CAD-05 | Versión nueva, SMS ganado y TRO-01 | Actualización de mensajería que pide cámara: sin regla no hay cadena | Sin robo de códigos. Sin revisión anterior no hay cadena |

## Evasiones

| Evasión | Resultado esperado |
| --- | --- |
| Instalador que delega en el instalador de Android | El iniciador es del sistema: sin CAD-01. TRO-01 avisa. `evasion_instalador_de_android` |
| Actualizar en dos pasos: primero la versión, luego el acceso | CAD-05 si hubo una revisión sin señalar, y sigue en la revisión siguiente sin cambios. `evasion_actualizacion_en_dos_pasos` |
| App de asistencia remota instalada desde Play | Ningún hallazgo. `evasion_asistencia_desde_play` documenta el hueco |
| App que lee tarjetas y no las emula | Ningún hallazgo. `evasion_nfc_solo_lee` documenta el límite |
| Tres apps en fila | Solo dos saltos. `evasion_tres_apps` documenta el límite |
| Adelantar el reloj antes de instalar | Reloj no fiable, orden desconocido. `evasion_reloj_adelantado` |
