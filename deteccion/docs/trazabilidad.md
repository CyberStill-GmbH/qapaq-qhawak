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

30 de 30 requisitos con prueba.

| Requisito | Estado | Pruebas |
| --- | --- | --- |
| S04-R01 | Hecho | `s04_r01_etapas_cerradas` |
| S04-R02 | Hecho | `s04_r02_engano_no_observable` |
| S04-R03 | Hecho | `s04_r03_orden_posible_no_es_determinante` |
| S04-R04 | Hecho | `s04_r04 CAD-03`<br>`s04_r04_las_cinco_compilan`<br>`s04_r04_tecnicas_vigentes` |
| S04-R05 | Hecho | `s04_r05_actualizacion_vieja_y_acceso_reciente`<br>`s04_r05_desactivada_no_se_oculta`<br>`s04_r05_dice_lo_que_falta`<br>`s04_r05_el_informe_cumple_su_esquema`<br>`s04_r05_no_contradice_al_perfil` |
| S04-R06 | Hecho | `s04_r06_fecha_sin_zona`<br>`s04_r06_intervalos_abiertos` |
| S04-R07 | Hecho | `s04_r07 instalada hace menos de una hora`<br>`s04_r07 reinstalar no cambia la primera fecha`<br>`s04_r07_acceso_entre_revisiones`<br>`s04_r07_reinstalar_empieza_de_nuevo` |
| S04-R08 | Hecho | `s04_r08_ilegible_no_es_sin_acceso` |
| S04-R09 | Hecho | `s04_r09_cambio_de_certificado_sin_aceptar`<br>`s04_r09_contradice_el_inventario`<br>`s04_r09_hecho_en_el_futuro`<br>`s04_r09_reloj_atrasado`<br>`s04_r09_una_revision_cortada_no_es_un_reloj_movido`<br>`s04_r09_viajar_no_es_retroceder` |
| S04-R10 | Hecho | `s04_r10_orden_contrario_no_oculta` |
| S04-R11 | Hecho | `s04_r11_pulsar_atras_no_es_control`<br>`s04_r11_sin_regla_no_hay_cadena` |
| S04-R12 | Hecho | `s04_r12_obligatoria_ilegible`<br>`s04_r12_revision_anterior_con_dudas` |
| S04-R13 | Hecho | `s04_r13_completa_o_incompleta` |
| S04-R14 | Hecho | `s04_r14_quien_actualiza_no_es_origen`<br>`s04_r14_solo_une_instalo` |
| S04-R15 | Hecho | `s04_r15_instalador_retirado` |
| S04-R16 | Hecho | `s04_r16_instalador_nunca_visto` |
| S04-R17 | Hecho | `s04_r17_acc_03_en_cadena` |
| S04-R18 | Hecho | `s04_r18_doble_uso_sigue_igual` |
| S04-R19 | Hecho | `s04_r19_un_hallazgo_con_miembros` |
| S04-R20 | Hecho | `s04_r20_gravedad_no_supera` |
| S04-R21 | Hecho | `s04_r21_agrupar_no_quita_pasos`<br>`s04_r21_conservar_no_se_mezcla`<br>`s04_r21_guia_mas_protectora`<br>`s04_r21_no_desinstalar_lleva_el_aviso` |
| S04-R22 | Hecho | `s04_r22_no_abre_p11` |
| S04-R23 | Hecho | `s04_r23_una_sola_vez` |
| S04-R24 | Hecho | `s04_r24_quien_instalo_a_las_demas_se_ve`<br>`s04_r24_recorte_deja_ver_lo_distinto` |
| S04-R25 | Hecho | `s04_r25_fuera_de_cadena_intacto`<br>`s04_r25_todo_hallazgo_sigue_en_el_informe` |
| S04-R26 | Pendiente | `s04_r26_apagada_en_publicacion`<br>`s04_r26_validador` |
| S04-R27 | Hecho | `s04_r27_orden_indiferente` |
| S04-R28 | Hecho | `s04_r28_confianza_del_titulo`<br>`s04_r28_titulo_de_troyano`<br>`s04_r28_titulo_neutro` |
| S04-R29 | Hecho | `s04_r29_no_atribuye_origen_a_quien_vino_de_play`<br>`s04_r29_quien_instala_no_se_acusa` |
| S04-R30 | Hecho | `s04_r30_el_contexto_va_aparte` |

## S05 · Suplantación

12 de 12 requisitos con prueba.

| Requisito | Estado | Pruebas |
| --- | --- | --- |
| S05-R01 | Pendiente | `s05_r01_sin_lista_no_hace_nada` |
| S05-R02 | Hecho | `s05_r02_protegida_completa` |
| S05-R03 | Hecho | `s05_r03_la_original_nunca` |
| S05-R04 | Hecho | `s05_r04_al_reves`<br>`s05_r04_letras_que_se_confunden` |
| S05-R05 | Hecho | `s05_r05_ajuste_por_longitud` |
| S05-R06 | Hecho | `s05_r06_palabras_comunes` |
| S05-R07 | Hecho | `s05_r07 grises del icono`<br>`s05_r07 hay iconos`<br>`s05_r07_cambios_pequenos`<br>`s05_r07_icono_liso` |
| S05-R08 | Hecho | `s05_r08 nombre de la actividad`<br>`s05_r08_en_la_misma_entidad`<br>`s05_r08_fuera_de_play`<br>`s05_r08_mira_lo_que_ve_la_persona`<br>`s05_r08_uno_solo_no_basta` |
| S05-R09 | Hecho | `s05_r09_umbrales_medidos` |
| S05-R10 | Hecho | `s05_r10_ilegible_no_es_ausente` |
| S05-R11 | Hecho | `s05_r11_no_afirma_que_es_falsa` |
| S05-R12 | Hecho | `s05_r12_limites`<br>`s05_r12_sin_panico` |

## S06 · Familias de la región

10 de 10 requisitos con prueba.

| Requisito | Estado | Pruebas |
| --- | --- | --- |
| S06-R01 | Hecho | `s06_r01_ficha_completa` |
| S06-R02 | Pendiente | `s06_r02_etapas_y_peru_con_fuente` |
| S06-R03 | Hecho | `s06_r03_las_fuentes_tampoco`<br>`s06_r03_sin_indicadores` |
| S06-R04 | Hecho | `s06_r04_estable_y_caduca` |
| S06-R05 | Hecho | `s06_r05_los_comportamientos_se_cumplen` |
| S06-R06 | Hecho | `s06_r06_la_persona_no_ve_familias` |
| S06-R07 | Hecho | `s06_r07_no_llegan_al_telefono` |
| S06-R08 | Hecho | `s06_r08_peru` |
| S06-R09 | Hecho | `s06_r09_pago_predeterminado` |
| S06-R10 | Hecho | `s06_r10_tecnicas_vigentes` |

## S07 · Resistencia a la evasión

16 de 16 requisitos con prueba.

| Requisito | Estado | Pruebas |
| --- | --- | --- |
| S07-R01 | Hecho | `s07_r01_exige_dos_evasiones`<br>`s07_r01_todas_las_reglas_del_repositorio` |
| S07-R02 | Hecho | `s07_r02_lo_que_no_se_ve_se_explica` |
| S07-R03 | Hecho | `s07_r03_la_otra_regla_debe_cumplirse` |
| S07-R04 | Hecho | `s07_r04_no_poder_leer_no_rebaja` |
| S07-R05 | Hecho | `s07_r05_repartir_no_suma` |
| S07-R06 | Hecho | `s07_r06_nombre_del_sistema` |
| S07-R07 | Hecho | `s07_r07 desactivada en Ajustes`<br>`s07_r07 habilitada`<br>`s07_r07 la otra no`<br>`s07_r07_icono_que_no_se_sabe`<br>`s07_r07_icono_retirado`<br>`s07_r07_icono_tras_cambiar_el_certificado` |
| S07-R08 | Hecho | `s07_r08_datos_enormes` |
| S07-R09 | Hecho | `s07_r09_reloj_movido` |
| S07-R10 | Hecho | `s07_r10 de dos momentos solo queda lo que se vio`<br>`s07_r10_cambio_durante_la_lectura`<br>`s07_r10_senales_y_archivo_de_dos_momentos` |
| S07-R11 | Hecho | `s07_r11 sin accesibilidad ajena`<br>`s07_r11_lo_ilegible_no_es_ausente` |
| S07-R12 | Hecho | `s07_r12_sin_huella_no_se_sabe` |
| S07-R13 | Hecho | `s07_r13 accesibilidad ajena`<br>`s07_r13_lector_de_pantalla` |
| S07-R14 | Hecho | `s07_r14_no_cambia_la_revision` |
| S07-R15 | Pendiente | `s07_r15 toque tapado` |
| S07-R16 | Hecho | `s07_r16_no_se_guarda` |

## S08 · Estado del dispositivo

12 de 12 requisitos con prueba.

| Requisito | Estado | Pruebas |
| --- | --- | --- |
| S08-R01 | Hecho | `s08_r01_nueve_datos`<br>`s08_r01_un_telefono_corriente_no_queda_incompleto` |
| S08-R02 | Hecho | `s08_r02_solo_informan` |
| S08-R03 | Hecho | `s08_r03 al quitarlo`<br>`s08_r03 certificado añadido`<br>`s08_r03 con uno`<br>`s08_r03 sin ninguno` |
| S08-R04 | Pendiente | `s08_r04_antiguedad_del_parche` |
| S08-R05 | Hecho | `s08_r05_root_nunca_descartado` |
| S08-R06 | Hecho | `s08_r06 con administración`<br>`s08_r06_con_administracion` |
| S08-R07 | Hecho | `s08_r07_no_toca_las_apps` |
| S08-R08 | Hecho | `s08_r08_solo_con_relacion` |
| S08-R09 | Hecho | `s08_r09_sin_identificadores` |
| S08-R10 | Hecho | `s08_r10_sin_regla` |
| S08-R11 | Hecho | `s08_r11_cada_regla_abre_su_ajuste` |
| S08-R12 | Hecho | `s08_r12 otro perfil deja la duda` |

## S09 · Revisión inteligente

17 de 17 requisitos con prueba.

| Requisito | Estado | Pruebas |
| --- | --- | --- |
| S09-R01 | Hecho | `s09_r01_las_senales_no_salen_de_la_cache` |
| S09-R02 | Hecho | `s09_r02_cancelar_no_la_saca_de_la_lista`<br>`s09_r02_que_apps_se_analizan`<br>`s09_r02_version_ilegible_se_abre_sin_guardar` |
| S09-R03 | Hecho | `s09_r03_a_medias_no_es_analizado`<br>`s09_r03_sin_analizar_no_es_limpia` |
| S09-R04 | Hecho | `s09_r04 primero lo pendiente y lo delicado`<br>`s09_r04_primero_lo_urgente` |
| S09-R05 | Hecho | `s09_r05_la_profunda_no_rebaja` |
| S09-R06 | Hecho | `s09_r06 pero sí la de actualización`<br>`s09_r06_cualquier_cambio_invalida` |
| S09-R07 | Hecho | `s09_r07_identidad_incompleta` |
| S09-R08 | Hecho | `s09_r08_que_se_guarda` |
| S09-R09 | Hecho | `s09_r09_lleva_su_fecha` |
| S09-R10 | Hecho | `s09_r10_sin_hallazgos_y_se_borra` |
| S09-R11 | Hecho | `s09_r11_bytes_al_azar`<br>`s09_r11_danada_se_descarta`<br>`s09_r11_ida_y_vuelta`<br>`s09_r11_la_semilla_es_valida` |
| S09-R12 | Hecho | `s09_r12_olvida_las_desinstaladas` |
| S09-R13 | Hecho | `s09_r13_progreso_real` |
| S09-R14 | Pendiente | `s09_r14_cancelar_dice_lo_que_falta`<br>`s09_r14_una_app_enorme_no_gasta_el_tiempo_de_todas`<br>`s09_r14_unas_lentas_no_dejan_a_otra_sin_turno` |
| S09-R15 | Hecho | `s09_r15_lista_cortada_no_reemplaza`<br>`s09_r15_sin_terminar_no_reemplaza` |
| S09-R16 | Hecho | `s09_r16_nunca_dice_que_es_actual` |
| S09-R17 | Hecho | `s09_r17_el_informe_lleva_fecha` |

## S10 · Remediación guiada

35 de 36 requisitos con prueba.

| Requisito | Estado | Pruebas |
| --- | --- | --- |
| S10-R01 | Hecho | `s10_r01 abrir el diálogo no la desinstala`<br>`s10_r01_sin_acciones_silenciosas` |
| S10-R02 | Hecho | `s10_r02_configuracion_se_explica_y_se_abre`<br>`s10_r02_primer_paso_por_tipo` |
| S10-R03 | Hecho | `s10_r03_supervision_dice_que_podra_conservarla`<br>`s10_r03_supervision_pide_ayuda` |
| S10-R04 | Hecho | `s10_r04_nunca_empieza_por_retirar` |
| S10-R05 | Hecho | `s10_r05_troyano_y_espionaje` |
| S10-R06 | Hecho | `s10_r06_no_la_reconoce` |
| S10-R07 | Hecho | `s10_r07_ayuda_siempre` |
| S10-R08 | Hecho | `s10_r08_ilegible_no_desaparece`<br>`s10_r08_orden_de_accesos` |
| S10-R09 | Pendiente | `s10_r09 notificaciones de la app`<br>`s10_r09_ficha_completa`<br>`s10_r09_kotlin_abre_las_mismas_pantallas` |
| S10-R10 | Hecho | `s10_r10_sin_pantalla_da_indicaciones` |
| S10-R11 | Hecho | `s10_r11 la falsa se ofrece`<br>`s10_r11 y no se elige` |
| S10-R12 | Hecho | `s10_r12_observado_o_dicho` |
| S10-R13 | Hecho | `s10_r13_administradora_no_se_desinstala`<br>`s10_r13_evasion_recupera_accesos` |
| S10-R14 | Hecho | `s10_r14_dialogo_cerrado` |
| S10-R15 | Pendiente | `s10_r15_app_del_sistema_desactivada`<br>`s10_r15_cada_caso_tiene_salida` |
| S10-R16 | Hecho | `s10_r16_retirada_ya_no_esta_bloqueada`<br>`s10_r16_tercer_intento_bloquea` |
| S10-R17 | Pendiente | `s10_r17_solo_tras_bloqueo_y_ayuda`<br>`s10_r17_ultimo_recurso` |
| S10-R18 | Hecho | `s10_r18_reinstalada_revisa_instalador` |
| S10-R19 | Hecho | `s10_r19_el_banco_de_otra_app`<br>`s10_r19_orden_de_grupo` |
| S10-R20 | Hecho | `s10_r20_ayuda_comun_con_salida`<br>`s10_r20_instalador_con_aviso_sin_caso`<br>`s10_r20_instalador_conservado`<br>`s10_r20_instalador_sin_hallazgo` |
| S10-R21 | Hecho | `s10_r21_instalador_retirado` |
| S10-R22 | Hecho | `s10_r22_abre_los_casos_antiguos`<br>`s10_r22_continua_tras_cierre`<br>`s10_r22_evasion_cambia_de_nombre`<br>`s10_r22_json_tocado`<br>`s10_r22_todo_junto` |
| S10-R23 | Hecho | `s10_r23_aviso_antes_de_guardar`<br>`s10_r23_caso_sin_evidencia`<br>`s10_r23_el_temor_no_se_guarda`<br>`s10_r23_evidencia_opcional`<br>`s10_r23_pasa_a_doble_uso_y_avisa`<br>`s10_r23_reabrir_avisa` |
| S10-R24 | Hecho | `s10_r24_borrar_siempre` |
| S10-R25 | Pendiente | `s10_r25_claves_y_reconexion`<br>`s10_r25_recuperar_sin_promesas` |
| S10-R26 | Pendiente: se prueba en la app | — |
| S10-R27 | Hecho | `s10_r27_abandonar_no_calma` |
| S10-R28 | Hecho | `s10_r28_contrato_mdm_minimo` |
| S10-R29 | Hecho | `s10_r29_espionaje_exige_seguridad` |
| S10-R30 | Hecho | `s10_r30_mdm_no_cierra` |
| S10-R31 | Hecho | `s10_r31_mdm_no_se_ofrece` |
| S10-R32 | Hecho | `s10_r32_guiada_no_se_conserva`<br>`s10_r32_llamada_en_curso`<br>`s10_r32_se_la_pidieron`<br>`s10_r32_troyano_conservado_pregunta` |
| S10-R33 | Pendiente | `s10_r33_sin_otro_telefono`<br>`s10_r33_sin_otro_telefono_no_atrapa` |
| S10-R34 | Pendiente | `s10_r34_avisa_antes_de_actuar`<br>`s10_r34_no_apagar_un_lector_de_pantalla_sin_avisar` |
| S10-R35 | Hecho | `s10_r35_bloqueada_sigue_protegiendo`<br>`s10_r35_cerrar_no_tranquiliza` |
| S10-R36 | Pendiente | `s10_r36_sin_canal_no_hay_planes` |

## S11 · Comprobación posterior

15 de 15 requisitos con prueba.

| Requisito | Estado | Pruebas |
| --- | --- | --- |
| S11-R01 | Hecho | `s11_r01_cuatro_resultados`<br>`s11_r01_resuelto_solo_si_consta_todo` |
| S11-R02 | Hecho | `s11_r02_lista_incompleta`<br>`s11_r02_revision_anterior_no_cuenta`<br>`s11_r02_sin_hora_del_dialogo` |
| S11-R03 | Hecho | `s11_r03 al desinstalar no queda nada`<br>`s11_r03 con accesos`<br>`s11_r03 una lista ilegible deja la duda`<br>`s11_r03_accesos_vivos` |
| S11-R04 | Hecho | `s11_r04 con administración`<br>`s11_r04_con_administracion`<br>`s11_r04_no_se_leyo_si_era_del_sistema`<br>`s11_r04_venia_con_el_telefono` |
| S11-R05 | Hecho | `s11_r05 archivada`<br>`s11_r05_archivada` |
| S11-R06 | Hecho | `s11_r06_apps_que_instalo`<br>`s11_r06_quien_la_trajo_en_la_segunda_revision`<br>`s11_r06_quien_la_trajo_sigue_ahi` |
| S11-R07 | Hecho | `s11_r07_misma_firma`<br>`s11_r07_rota_su_firma` |
| S11-R08 | Pendiente | `s11_r08_legitima_una_tienda_retirada`<br>`s11_r08_un_resto_no_es_malware` |
| S11-R09 | Hecho | `s11_r09_lo_que_falta_se_dice`<br>`s11_r09_se_quita_el_permiso_de_instalar`<br>`s11_r09_sin_permiso_de_instalar` |
| S11-R10 | Hecho | `s11_r10_dos_maneras_de_no_saber` |
| S11-R11 | Hecho | `s11_r11_no_guarda_nada` |
| S11-R12 | Hecho | `s11_r12_vuelve` |
| S11-R13 | Pendiente | `s11_r13_sin_promesas` |
| S11-R14 | Hecho | `s11_r14_otro_perfil` |
| S11-R15 | Hecho | `s11_r15_no_cambia_nada_mas` |

## S12 · Informe para el SOC

12 de 12 requisitos con prueba.

| Requisito | Estado | Pruebas |
| --- | --- | --- |
| S12-R01 | Hecho | `s12_r01_una_sola_app` |
| S12-R02 | Hecho | `s12_r02_instalador_si_acepta` |
| S12-R03 | Hecho | `s12_r03_sin_identificadores` |
| S12-R04 | Hecho | `s12_r04_app_ya_retirada`<br>`s12_r04_cambio_de_firma`<br>`s12_r04_lo_necesario` |
| S12-R05 | Hecho | `s12_r05_cobertura` |
| S12-R06 | Pendiente: se prueba en la app | `s12_r06_solo_tras_aceptar` |
| S12-R07 | Hecho | `s12_r07_cada_dato_tiene_nombre`<br>`s12_r07_vista_igual_al_archivo` |
| S12-R08 | Pendiente | `s12_r08_avisa_siempre` |
| S12-R09 | Hecho | `s12_r09_sin_respuestas_de_la_persona` |
| S12-R10 | Hecho | `s12_r10_mismos_bytes` |
| S12-R11 | Hecho | `s12_r11_sin_afirmaciones` |
| S12-R12 | Hecho | `s12_r12_no_guarda_nada` |

## S13 · Integración con la app

20 de 20 requisitos con prueba.

| Requisito | Estado | Pruebas |
| --- | --- | --- |
| S13-R01 | Hecho | `s13_r01_nada_del_otro_motor` |
| S13-R02 | Hecho | `s13_r02_la_app_de_quien_supervisa_no_da_aviso`<br>`s13_r02_paquete_incluido` |
| S13-R03 | Hecho | `s13_r03_solo_software_espia_abre_la_alerta` |
| S13-R04 | Hecho | `s13_r04_consejo_del_motor`<br>`s13_r04_las_filas_de_antes_siguen_el_consejo_de_hoy`<br>`s13_r04_lo_que_venia_con_el_telefono` |
| S13-R05 | Hecho | `s13_r05_lo_grave_no_se_reconoce` |
| S13-R06 | Hecho | `s13_r06_en_un_telefono_real_hay_un_solo_aviso_de_lo_no_comprobado`<br>`s13_r06_lo_que_falta_se_ve_en_la_lista`<br>`s13_r06_un_solo_aviso`<br>`s13_r06_una_supervision_que_nadie_puede_confirmar` |
| S13-R07 | Hecho | `s13_r07_lo_que_ya_no_se_comprueba`<br>`s13_r07_un_acceso_que_no_se_pudo_comprobar_sigue` |
| S13-R08 | Hecho | `s13_r08_urgente_e_incompleta` |
| S13-R09 | Hecho | `s13_r09_accesos`<br>`s13_r09_ninguna_categoria_comprobada` |
| S13-R10 | Hecho | `s13_r10_el_nombre_no_se_confunde_con_el_texto`<br>`s13_r10_nombres_hostiles` |
| S13-R11 | Hecho | `s13_r11_no_se_cae`<br>`s13_r11_un_panico_deja_lo_anterior` |
| S13-R12 | Hecho | `s13_r12_sin_lista` |
| S13-R13 | Hecho | `s13_r13_tras_un_cierre` |
| S13-R14 | Hecho | `s13_r14_sin_canal_no_hay_plan` |
| S13-R15 | Hecho | `s13_r15_abrir_retomar_y_borrar` |
| S13-R16 | Hecho | `s13_r16_lo_que_no_se_busca`<br>`s13_r16_un_ajuste_correcto_no_asusta` |
| S13-R17 | Hecho | `s13_r17_sin_registros` |
| S13-R18 | Hecho | `s13_r18_desinstalar_y_comprobar`<br>`s13_r18_recorrido_completo` |
| S13-R19 | Hecho | `s13_r19_no_dice_resuelto` |
| S13-R20 | Hecho | `s13_r20_cada_recoleccion_lleva_su_orden`<br>`s13_r20_cambiar_la_hora_no_trae_lo_viejo`<br>`s13_r20_no_se_pisan` |
