# Trazabilidad

**En breve.** Qué prueba comprueba cada requisito. Lo genera `qhawak-lab trazabilidad`; no se edita a mano. Que exista una prueba con ese nombre no demuestra que pruebe lo correcto: eso se revisa aparte.

## S01 · Análisis estático del APK

24 de 24 requisitos con prueba.

| Requisito | Estado | Pruebas |
| --- | --- | --- |
| S01-R01 | Hecho | `s01_r01_no_escribe_en_disco` |
| S01-R02 | Hecho | `s01_r02 casi todas se pueden leer`<br>`s01_r02_lee_todas_las_piezas` |
| S01-R03 | Hecho | `s01_r03_pieza_ilegible_deja_parcial` |
| S01-R04 | Pendiente | `s01_r04_bomba_de_descompresion`<br>`s01_r04_limite_agotado_es_parcial`<br>`s01_r04_relleno_hostil_no_multiplica_la_lectura` |
| S01-R05 | Hecho | `s01_r05_limite_al_azar_nunca_dice_no_vista`<br>`s01_r05_no_vista_no_es_ausente` |
| S01-R06 | Hecho | `s01_r06 la identidad no cambia sola`<br>`s01_r06_actualizada_dos_veces_no_comprobable`<br>`s01_r06_actualizada_una_vez_repite` |
| S01-R07 | Hecho | `s01_r07_cancelar_detiene` |
| S01-R08 | Hecho | `s01_r08_bytes_al_azar_no_rompen`<br>`s01_r08_cada_anomalia`<br>`s01_r08_descriptor_de_datos_es_legitimo` |
| S01-R09 | Hecho | `s01_r09_metodo_falso_se_lee_como_android` |
| S01-R10 | Hecho | `s01_r10_muchas_anomalias_cuentan_una` |
| S01-R11 | Hecho | `s01_r11_compara_manifiesto` |
| S01-R12 | Hecho | `s01_r12_permiso_implicito_es_contexto` |
| S01-R13 | Hecho | `s01_r13_bloque_de_firma_y_comentario`<br>`s01_r13_busca_por_contenido`<br>`s01_r13_relleno_de_herramientas_es_legitimo` |
| S01-R14 | Hecho | `s01_r14_bibliotecas_normales` |
| S01-R15 | Hecho | `s01_r15_incrustado_que_no_cabe`<br>`s01_r15_no_entra_en_el_segundo_nivel` |
| S01-R16 | Hecho | `s01_r16_apk_de_reloj_es_solo_apoyo` |
| S01-R17 | Hecho | `s01_r17_entropia_ignora_comprimidos` |
| S01-R18 | Hecho | `s01_r18_cada_referencia`<br>`s01_r18_dex_041` |
| S01-R19 | Hecho | `s01_r19_textos_no_afirman_uso` |
| S01-R20 | Hecho | `s01_r20_codigo_opaco` |
| S01-R21 | Hecho | `s01_r21_orden_indiferente` |
| S01-R22 | Hecho | `s01_r22_errores_sin_contenido` |
| S01-R23 | Hecho | `s01_r23_parcial_no_baja_nada` |
| S01-R24 | Hecho | `s01_r24_no_dice_limpia` |

## S02 · Perfil de capacidades

19 de 19 requisitos con prueba.

| Requisito | Estado | Pruebas |
| --- | --- | --- |
| S02-R01 | Hecho | `s02_r01 leer`<br>`s02_r01 tocar`<br>`s02_r01_siempre_ocho` |
| S02-R02 | Hecho | `s02_r02_ilegible_no_es_ausente`<br>`s02_r02_sin_detalle_no_aparece_ningun_no` |
| S02-R03 | Hecho | `s02_r03_nfc_que_solo_lee`<br>`s02_r03_no_aplica_no_es_no`<br>`s02_r03_pulsar_sin_pedir_gestos`<br>`s02_r03_servicio_sin_capacidades`<br>`s02_r03_tabla_de_fuentes` |
| S02-R04 | Hecho | `s02_r04_una_raiz_por_acceso` |
| S02-R05 | Hecho | `s02_r05_codigo_no_crea_capacidad` |
| S02-R06 | Hecho | `s02_r06 cada marca de Android tiene su nombre`<br>`s02_r06 declarada`<br>`s02_r06 en marcha`<br>`s02_r06 herramienta` |
| S02-R07 | Hecho | `s02_r07 separa la lista como Android`<br>`s02_r07 sin lista o con una vacia son todas` |
| S02-R08 | Hecho | `s02_r08 sin tipo: declarada`<br>`s02_r08 sin tipo: en marcha`<br>`s02_r08_autorizado_sin_enlazar`<br>`s02_r08_sin_ningun_detalle` |
| S02-R09 | Hecho | `s02_r09 anota el cambio`<br>`s02_r09 declarada`<br>`s02_r09 en marcha`<br>`s02_r09 leer todas`<br>`s02_r09_cambio_en_marcha`<br>`s02_r09_el_cambio_en_marcha_es_contexto` |
| S02-R10 | Hecho | `s02_r10 cuenta las apps y las instaladas`<br>`s02_r10_cuenta_objetivos` |
| S02-R11 | Hecho | `s02_r11_herramienta_no_rebaja` |
| S02-R12 | Hecho | `s02_r12_control_amplio`<br>`s02_r12_control_amplio_con_cualquier_origen`<br>`s02_r12_control_amplio_en_duda` |
| S02-R13 | Hecho | `s02_r13_no_toca_las_reglas` |
| S02-R14 | Hecho | `s02_r14_instalador_retirado` |
| S02-R15 | Hecho | `s02_r15_sin_registro_anterior` |
| S02-R16 | Hecho | `s02_r16_nfc_de_pagos` |
| S02-R17 | Pendiente | `s02_r17_la_frase_no_afirma_mas_de_lo_que_abarca`<br>`s02_r17_las_descripciones_no_acusan`<br>`s02_r17_legitimas_sin_acusar`<br>`s02_r17_ninguna_explicacion_acusa_ni_tranquiliza` |
| S02-R18 | Hecho | `s02_r18_orden_indiferente` |
| S02-R19 | Hecho | `s02_r19 lo que cabe no se toca`<br>`s02_r19 los senuelos no esconden el servicio autorizado`<br>`s02_r19 si no caben los autorizados se unen sin perder lo que pueden hacer`<br>`s02_r19 una lista de espacios no agota el tiempo`<br>`s02_r19 una lista larga dice cuantas son y no cuales`<br>`s02_r19 unidos ya no se sabe si alguno cambio en marcha`<br>`s02_r19_lo_omitido_no_es_ausente` |

## S03 · Grafo de evidencias

28 de 28 requisitos con prueba.

| Requisito | Estado | Pruebas |
| --- | --- | --- |
| S03-R01 | Hecho | `s03_r01_nodos_y_sentido_de_cada_relacion` |
| S03-R02 | Hecho | `s03_r02_contiene_lo_incrustado` |
| S03-R03 | Hecho | `s03_r03_lo_que_android_ya_no_dice_no_es_de_hoy`<br>`s03_r03_observada_o_deducida` |
| S03-R04 | Hecho | `s03_r04_ilegible_no_une` |
| S03-R05 | Hecho | `s03_r05_linea_base_anterior`<br>`s03_r05_recuerda_dos_iniciadores` |
| S03-R06 | Hecho | `s03_r06_instalador_retirado`<br>`s03_r06_los_dos_retirados` |
| S03-R07 | Hecho | `s03_r07_inventario_incompleto` |
| S03-R08 | Hecho | `s03_r08_otro_con_el_mismo_nombre` |
| S03-R09 | Hecho | `s03_r09 sin cambio de clave`<br>`s03_r09_certificado_nuevo_descarta`<br>`s03_r09_rotar_la_clave_no_borra_al_instalador` |
| S03-R10 | Hecho | `s03_r10_favorable_no_une` |
| S03-R11 | Hecho | `s03_r11_instalador_del_sistema`<br>`s03_r11_no_se_propone_google_play` |
| S03-R12 | Hecho | `s03_r12_certificado_no_culpa`<br>`s03_r12_lo_informativo_no_propone` |
| S03-R13 | Hecho | `s03_r13_certificado_publico` |
| S03-R14 | Hecho | `s03_r14_cada_regla_tiene_su_hipotesis`<br>`s03_r14_toda_senal_clasificada` |
| S03-R15 | Hecho | `s03_r15_codigo_con_acceso_solo_declarado`<br>`s03_r15_propiedad_repetir_no_suma`<br>`s03_r15_una_raiz_una_vez` |
| S03-R16 | Hecho | `s03_r16_contenido_oculto_no_sube`<br>`s03_r16_tabla_de_combinaciones` |
| S03-R17 | Hecho | `s03_r17_contexto_no_eleva` |
| S03-R18 | Hecho | `s03_r18_doble_uso_no_es_troyano` |
| S03-R19 | Hecho | `s03_r19_dice_a_cuanto_llegaria`<br>`s03_r19_la_primera_revision_no_infla_la_confianza` |
| S03-R20 | Hecho | `s03_r20_no_toca_gravedad_ni_guia` |
| S03-R21 | Hecho | `s03_r21_acc_03_dos_raices` |
| S03-R22 | Hecho | `s03_r22_nunca_pasa_los_topes`<br>`s03_r22_recorta_por_prioridad` |
| S03-R23 | Hecho | `s03_r23_orden_indiferente` |
| S03-R24 | Hecho | `s03_r24_ciclos_terminan` |
| S03-R25 | Hecho | `s03_r25_informe_minimo`<br>`s03_r25_la_tienda_del_telefono_no_lleva_las_demas_apps` |
| S03-R26 | Hecho | `s03_r26_actualizacion_no_borra_al_primero` |
| S03-R27 | Hecho | `s03_r27_no_se_instala_sola` |
| S03-R28 | Hecho | `s03_r28_android_10_sin_instalador` |

## S04 · Cadenas de ataque

0 de 29 requisitos con prueba.

| Requisito | Estado | Pruebas |
| --- | --- | --- |
| S04-R01 | Pendiente | — |
| S04-R02 | Pendiente | — |
| S04-R03 | Pendiente | — |
| S04-R04 | Pendiente | — |
| S04-R05 | Pendiente | — |
| S04-R06 | Pendiente | — |
| S04-R07 | Pendiente | — |
| S04-R08 | Pendiente | — |
| S04-R09 | Pendiente | — |
| S04-R10 | Pendiente | — |
| S04-R11 | Pendiente | — |
| S04-R12 | Pendiente | — |
| S04-R13 | Pendiente | — |
| S04-R14 | Pendiente | — |
| S04-R15 | Pendiente | — |
| S04-R16 | Pendiente | — |
| S04-R17 | Pendiente | — |
| S04-R18 | Pendiente | — |
| S04-R19 | Pendiente | — |
| S04-R20 | Pendiente | — |
| S04-R21 | Pendiente | — |
| S04-R22 | Pendiente | — |
| S04-R23 | Pendiente | — |
| S04-R24 | Pendiente | — |
| S04-R25 | Pendiente | — |
| S04-R26 | Pendiente | — |
| S04-R27 | Pendiente | — |
| S04-R28 | Pendiente | — |
| S04-R29 | Pendiente | — |

## S10 · Remediación guiada

0 de 36 requisitos con prueba.

| Requisito | Estado | Pruebas |
| --- | --- | --- |
| S10-R01 | Pendiente | — |
| S10-R02 | Pendiente | — |
| S10-R03 | Pendiente | — |
| S10-R04 | Pendiente | — |
| S10-R05 | Pendiente | — |
| S10-R06 | Pendiente | — |
| S10-R07 | Pendiente | — |
| S10-R08 | Pendiente | — |
| S10-R09 | Pendiente | — |
| S10-R10 | Pendiente | — |
| S10-R11 | Pendiente | — |
| S10-R12 | Pendiente | — |
| S10-R13 | Pendiente | — |
| S10-R14 | Pendiente | — |
| S10-R15 | Pendiente | — |
| S10-R16 | Pendiente | — |
| S10-R17 | Pendiente | — |
| S10-R18 | Pendiente | — |
| S10-R19 | Pendiente | — |
| S10-R20 | Pendiente | — |
| S10-R21 | Pendiente | — |
| S10-R22 | Pendiente | — |
| S10-R23 | Pendiente | — |
| S10-R24 | Pendiente | — |
| S10-R25 | Pendiente | — |
| S10-R26 | Pendiente: se prueba en la app | — |
| S10-R27 | Pendiente | — |
| S10-R28 | Pendiente | — |
| S10-R29 | Pendiente | — |
| S10-R30 | Pendiente | — |
| S10-R31 | Pendiente | — |
| S10-R32 | Pendiente | — |
| S10-R33 | Pendiente | — |
| S10-R34 | Pendiente | — |
| S10-R35 | Pendiente | — |
| S10-R36 | Pendiente | — |
