# S03 · Pruebas

**En breve.** Observaciones sintéticas y líneas base escritas a mano. *La lista completa, generada, está en [trazabilidad](../../docs/trazabilidad.md).*

| Requisito | Prueba | Entrada | Resultado esperado |
| --- | --- | --- | --- |
| R01 | `s03_r01_nodos_y_sentido_de_cada_relacion` | Observación con todo | Solo los seis tipos |
| R02 | La misma prueba y `s03_r02_contiene_lo_incrustado` | Un caso por fila | Origen y destino de la tabla. Ninguna `se_parece_a` |
| R03 | `s03_r03_observada_o_deducida` | Dos apps con un certificado y un instalador recordado | `firmo` observada hoy, propuesta deducida de dos `firmo`, `instalo` con la fecha recordada |
| R04 | `s03_r04_ilegible_no_une` | Iniciador `no_comprobable` y sin recuerdo | Sin `instalo`. Aparece en `sin_comprobar` |
| R05 | `s03_r05_recuerda_dos_iniciadores` | A instala B; después C la actualiza | Primero A, último C, cada uno con su fecha |
| R05 | `s03_r05_linea_base_anterior` | Línea base sin el campo nuevo | Se lee. Sin nodo instalador recordado, y el origen sigue contando |
| R06 | `s03_r06_instalador_retirado` | Revisión 1 con instalador; revisión 2 sin él, inventario completo | Nodo `retirado` e `instalo` con la fecha de la revisión 1 |
| R06 | `s03_r06_los_dos_retirados` | A instala B, C la actualiza y las dos se desinstalan | Las dos en el grafo, cada una con su fecha |
| R07 | `s03_r07_inventario_incompleto` | Igual, sin inventario | `sin_confirmar` |
| R08 | `s03_r08_otro_con_el_mismo_nombre` | Se instala otra app con ese paquete y otro certificado | Dos cosas distintas. La nueva no recibe la relación |
| R09 | `s03_r09_certificado_nuevo_descarta` | La app señalada cambia de certificado; y otro caso, ilegible | Descartada en el primero, conservada en el segundo |
| R09 | `s03_r09_rotar_la_clave_no_borra_al_instalador` | La app cambia de clave con el permiso de la anterior; después, sin él | Se conserva; se olvida |
| R10 | `s03_r10_favorable_no_une` | Google Play recordado y hoy perdido | Sin relación |
| R11 | `s03_r11_instalador_del_sistema` | `com.android.shell`, el instalador de Android y una tienda preinstalada sin verificar | «A mano» en los dos primeros. «Venía con el teléfono» en la tercera |
| R11 | `s03_r11_no_se_propone_google_play` | Google Play sin confirmar, y uno falso | Nada en el primero. El falso, sí |
| R12 | `s03_r12_lo_informativo_no_propone` | Hallazgo informativo con otra app del mismo certificado | Sin propuestas |
| R12 | `s03_r12_certificado_no_culpa` | App con ESP-01 y otra con el mismo certificado | La otra, solo propuesta. Sus hallazgos no cambian |
| R13 | `s03_r13_certificado_publico` | Clave pública de AOSP; app del sistema; certificado ilegible | Ninguna propuesta |
| R14 | `s03_r14_toda_senal_clasificada` | Catálogo completo de señales, con un `match` sin caso general | Coincide con la tabla fijada. Una señal nueva no compila |
| R15 | `s03_r15_una_raiz_una_vez` | `sms` declarado, concedido y con referencia de código, más `cambio_permisos_concedidos` | Un indicio de apoyo y un contexto |
| R15 | `s03_r15_propiedad_repetir_no_suma` | Propiedad: repetir evidencias de la misma raíz | Misma confianza |
| R15 | `s03_r15_codigo_con_acceso_solo_declarado` | SMS solo declarado y `SmsManager` como método | Contexto |
| R16 | `s03_r16_tabla_de_combinaciones` | Un caso por fila y sus bordes | La confianza de la fila |
| R16 | `s03_r16_contenido_oculto_no_sube` | Asistencia remota con accesibilidad que lee y toca, con y sin protector comercial | «Baja» en los dos |
| R17 | `s03_r17_contexto_no_eleva` | Propiedad: añadir cualquier número de contextos | Misma confianza |
| R18 | `s03_r18_doble_uso_no_es_troyano` | App de asistencia remota identificada, sin más | Alta para doble uso. Sin respaldo para troyano |
| R19 | `s03_r19_dice_a_cuanto_llegaria` | Propiedad: hacer `no_comprobable` una señal | No sube. La cobertura la nombra y da la confianza que tendría con ella |
| R19 | `s03_r19_la_primera_revision_no_infla_la_confianza` | Primera revisión | El certificado anterior no figura como duda |
| R20 | `s03_r20_no_toca_gravedad_ni_guia` | Propiedad: con y sin correlación | Gravedad y guía idénticas. Confianza igual o mayor |
| R21 | `s03_r21_acc_03_dos_raices` | ACC-03 con capacidades enlazadas, solo del manifiesto y sin ninguna | Dos raíces. Media en los dos primeros; baja en el tercero, «media si se comprobara» |
| R22 | `s03_r22_recorta_por_prioridad` | Más apps que el tope, con el hallazgo y su instalador sin hallazgo al final | Se conservan los dos y su relación. `recortado` |
| R23 | `s03_r23_orden_indiferente` | Propiedad: apps y señales en cualquier orden | Bytes idénticos |
| R24 | `s03_r24_ciclos_terminan` | A instaló B y B instaló A | Termina con dos relaciones |
| R26 | `s03_r26_actualizacion_no_borra_al_primero` | A instala B; B se actualiza sola; y con el instalador de Android; y con Google Play | A se conserva en los dos primeros y se olvida en el tercero |
| R27 | `s03_r27_no_se_instala_sola` | Iniciador igual a la propia app | Sin `instalo`. «Se actualizó a sí misma» |
| R28 | `s03_r28_android_10_sin_instalador` | API 26 a 29 con instalador declarado | Sin `instalo`. Lo dice |
| R25 | `s03_r25_informe_minimo` | Cien apps, un hallazgo | Solo los nodos unidos a él |

## Legítimos parecidos

Tienda alternativa que instala veinte apps sin hallazgos; dos apps de un mismo fabricante; app instalada desde el navegador; app con protector comercial. Resultado: sin propuestas ni hallazgos nuevos.

## Evasiones

| Evasión | Resultado esperado |
| --- | --- |
| Instalar y borrar el instalador entre dos revisiones | Sin nodo instalador. ACC-02 si tiene los accesos. `evasion_instalador_nunca_visto` |
| Volver a firmar cada copia | Sin certificado compartido. `evasion_un_certificado_por_app` documenta el límite |
