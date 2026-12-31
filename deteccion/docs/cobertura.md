# Cobertura

## Detección

**Nada de esto se ha probado en un teléfono.** ESP-02, TRO-01, TRO-02 y ACC-02 se han probado de principio a fin en emulador, con el recolector. También que el riesgo se mantiene al desinstalar la app que instaló a otra. Las demás pruebas usan apps sintéticas y, para las reglas de identidad, los indicadores reales importados.

| Amenaza | Regla | Estado | Prueba | Límite |
| --- | --- | --- | --- | --- |
| App de espionaje conocida | ESP-01 · **abre P11** | Activa | `cada_familia_de_espionaje_confirmada_abre_p11_venga_de_donde_venga` | 106 de 149 familias. En Traccar, todo salvo la app de su autor |
| Coincidencia parcial | ESP-03, ESP-06 · revisar | Activa | `una_coincidencia_parcial_no_abre_p11` | Un paquete se puede imitar |
| App de supervisión | ESP-04 | Activa | `la_supervision_solo_anula_el_espionaje_confirmado`, `la_app_de_quien_supervisa_no_es_un_aviso_y_la_del_supervisado_si` | 13 de 27 familias. No distingue el papel del teléfono, salvo en MMGuardian |
| App de doble uso | DOB-01 | Activa | `traccar_del_autor_es_doble_uso_y_solo_anula_esp_01`, `el_resto_de_traccar_sigue_como_espionaje`, `no_hay_mas_reclasificaciones_que_las_probadas` | Solo la [revisada](../firmas/reclasificacion.yaml) |
| Coincidencia parcial con una de supervisión o de doble uso | ESP-07 y ESP-06 activas, ESP-08 experimental · revisar | Ver regla | `una_supervision_sin_certificado_publicado_se_muestra_por_revisar`, `una_firma_desconocida_no_queda_en_silencio_en_publicacion`, `otra_app_del_autor_de_una_de_doble_uso_se_muestra_por_revisar` | Un paquete se puede imitar |
| Vigilancia o control remoto | ESP-02 | Experimental | `espionaje_y_troyano_a_la_vez_dan_la_guia_prudente` | Exige que no haya icono |
| Troyano bancario | TRO-01 | Experimental | `el_troyano_exige_leer_los_codigos_no_solo_pedirlo` | Exige accesibilidad activa |
| Control remoto sin declarar la superposición | TRO-02 | Experimental | `tro_02_cubre_lo_que_tro_01_deja_sin_duplicarlo` | Exige accesibilidad activa, y SMS concedido o lectura de notificaciones |
| Accesos delicados con el origen en duda, como lo instalado por ADB en Android 11 a 13 | ACC-02 · revisar | Experimental | `lo_instalado_por_adb_se_avisa_aunque_android_lo_calle`, `un_origen_nunca_visto_es_alto_por_revisar_y_protege_las_cuentas` | No acusa: pide revisarla |
| Control amplio y difícil de retirar: accesibilidad y administración fuera de Play | ACC-03 · revisar | Experimental | `acc_03_pregunta_por_el_control_amplio_sin_acusar`, `acc_03_queda_como_evidencia_de_las_mas_graves` | No acusa. Avisa también de apps legítimas de la empresa |
| Accesos potentes en una app de Play | ACC-01 · informativa | Experimental | `una_app_de_play_con_accesos_potentes_solo_se_informa` | No es una alarma |
| Emula una tarjeta y viene de fuera de Play | NFC-01 · revisar | Experimental | Los tres casos de su YAML y `cad_04_rele_nfc` | Pregunta. Una cartera legítima se ve igual |
| Elegida para pagar y de fuera de Play: relé inverso | NFC-02 · revisar | Experimental | `s06_r09_pago_predeterminado` | Solo hasta Android 14. Una cartera de otra tienda se ve igual |
| Imita a una entidad protegida | SUP-01 | **Inactiva** | `cli/tests/suplantacion.rs`, con una entidad inventada | Sin lista no compara nada. No ve las de Google Play |
| Ajustes que facilitan un ataque | DIS-01 a DIS-04 · informativas | Experimentales | `cli/tests/dispositivo.rs` | No señalan a ninguna app |
| Varios avisos de una misma historia | [CAD-01 a CAD-05](cadenas-de-ataque.md) | Experimentales | `cli/tests/cadenas.rs` | No detectan: explican reglas ya cumplidas |
| Acceso suelto u origen | Ninguna, por diseño | | `software_espia_exige_dos_accesos_distintos` | Lo impone el validador |

Las experimentales **no se incluyen en publicación**. Mientras tanto, una app publicada no avisa de troyanos ni de vigilancia desconocida, y el informe lo declara en `detecciones_sin_activar`.

## Huecos conocidos

| Hueco | Por qué | Qué falta |
| --- | --- | --- |
| **Fraude con NFC por lectura** | NFC-01 y NFC-02 solo ven apps que hacen de tarjeta. El permiso para leer es demasiado común | Investigar una combinación fiable |
| **41 familias de espionaje sin paquete o sin certificado** | 22 publican solo el paquete, 2 solo el certificado y 17 ninguno. No pueden abrir P11. Si el paquete está instalado, se avisa con ESP-06 y ESP-01 queda sin comprobar | Certificados de la fuente u otra fuente aprobada |
| **Falsos positivos de ESP-01 con apps de doble uso** | Las familias dudosas siguen como espionaje | Resolver las dudas de la [revisión](reclasificacion-doble-uso.md) |
| **Asistencia remota desde Google Play** | Es la vía habitual de esa estafa, y ninguna regla la señala para no acusar a apps legítimas | Lista aprobada de apps de asistencia, para preguntar |
| **Evasiones conocidas de cada regla** | Cada una tiene al menos una que la burla del todo | Están en el [catálogo](catalogo-de-reglas.md) |
| **Suplantación** | Está construida y apagada. Hay 25 [candidatas](propuesta-apps-protegidas.md), sin certificados oficiales | Obtener cada certificado de dos fuentes, medir con sus iconos y leerlos en un proceso aparte |
| **Accesibilidad sola, de fuera de Play** | Varias [familias](familias.md) empiezan así. Avisar de toda app con accesibilidad señalaría a lectores de pantalla y gestores de claves | Medir en teléfonos reales qué más las separa |
| Supervisión conocida solo por el paquete | 14 de 27 familias no publican certificado. Se avisa con ESP-07, sin confirmarla | Certificados de una fuente aprobada |
| **ESP-08 no se publica todavía.** Mientras tanto, ESP-06 pregunta si se reconoce la app, con gravedad informativa | Contrastado con Exodus Privacy el 2026-12-26: de los paquetes de supervisión con certificado, coinciden 13, difiere `com.wisemo.wsmguest.v18` y no hay dato de `com.life360.android.safetymapd`, `org.findmykids.app` ni otros tres | Leer las firmas vigentes en un teléfono |
| Teléfono con root oculto | Android no permite descartarlo | Sin solución desde una app |
| Cambios tras una actualización | La línea base los anota, ninguna regla los usa | Aprobar reglas |
| Apps instaladas por ADB en Android 11 a 13 | El sistema no guarda el iniciador. ESP-02, TRO-01 y TRO-02 quedan pendientes; ACC-02 avisa «por revisar» | Medir ACC-02 para publicarla |
| Teléfonos administrados por la empresa | No se puede probar qué apps instaló la administración, así que las reglas de comportamiento pueden avisar de apps legítimas de la empresa | Aprobar y programar la [lista de la organización](decisiones/0008-apps-de-la-empresa.md) |
| Origen en Android 10 o anterior | No existe el iniciador, así que Play nunca se confirma y las reglas que dependen de él quedan sin comprobar | Sin solución conocida desde una app |
| Troyano que no declara la superposición | TRO-02 lo cubre fuera de Play. ACC-01 sigue sin ver una app de Play así | Medir TRO-02 |

Las pruebas de cada capacidad, requisito a requisito, están en [trazabilidad](trazabilidad.md), y lo que encontraron dos revisores, en las revisiones de la [entrega 2](revision-entrega-2.md) la [entrega 3](revision-entrega-3.md), la [entrega 4](revision-entrega-4.md) la [entrega 5](revision-entrega-5.md) y la [entrega 6](revision-entrega-6.md).

## Garantías del motor

| Garantía | Prueba |
| --- | --- |
| El orden de reglas, señales y archivos no cambia el resultado | `el_orden_no_influye`, `compilar_es_reproducible`, `el_informe_coincide_con_el_ejemplo_del_contrato` |
| Lo no comprobable no reduce la gravedad ni parece limpio | `lo_no_comprobable_nunca_tranquiliza`, `sin_datos_el_resultado_es_incompleto_y_conserva_la_gravedad` |
| Una exclusión sin comprobar no descarta, y solo oculta otra «por revisar» | `una_exclusion_sin_comprobar_impide_ocultar_otra_regla` |
| Un dato que falta no lleva a una guía menos prudente | `un_espionaje_sin_comprobar_no_deja_una_guia_menos_prudente`, `una_tienda_dudosa_equivale_a_ninguna`, `lo_no_comprobable_nunca_tranquiliza` |
| Ninguna regla oculta otra más grave, más prudente o de espionaje | `una_regla_no_oculta_otra_mas_grave_mas_prudente_o_de_espionaje`, `la_sustitucion_nunca_deja_el_resultado_vacio` |
| Sin reglas o con exclusiones no se dice «sin coincidencias» | `sin_reglas_o_con_exclusiones_no_dice_sin_coincidencias` |
| Cada resultado se explica con señales reales | `cada_resultado_se_explica` |
| Se rechazan versiones desconocidas y datos fuera de límite | `rechaza_los_ejemplos_invalidos`, `el_error_de_version_es_explicito`, `limita_el_tamano_antes_de_analizar` |
| Código y esquemas coinciden | `el_esquema_cubre_todo_el_catalogo` |
| Los errores no divulgan contenido | `los_errores_no_repiten_contenido_privado` |
| El paquete se valida aunque venga compilado | `el_paquete_se_valida_aunque_se_haya_compilado` |
| Cada regla tiene caso que detecta, legítimo e incompleto | El compilador rechaza la regla si falta alguno |
| Aceptar no oculta lo que la persona no vio | `aceptar_no_oculta_un_cambio_posterior_al_informe` |
| Una línea base dañada no se da por buena en la revisión siguiente | `tras_una_linea_base_danada_la_duda_no_caduca`, `el_informe_escribe_los_cambios_en_duda` |
| No se acepta un informe que no pudo comparar | `no_se_acepta_un_informe_que_no_pudo_comparar` |
| Línea base: primera revisión, daño, aceptación y borrado | `crates/aplicacion/tests/casos.rs` |
| Solo ESP-01 usa la identidad confirmada y nadie la oculta | `la_identidad_confirmada_es_exclusiva_de_esp_01`, `nadie_oculta_una_identidad_confirmada`, `el_telefono_repite_las_exclusiones` |
| Publicación no contiene reglas experimentales, y dice cuáles faltan | `en_publicacion_no_hay_reglas_experimentales`, `publicacion_declara_las_detecciones_que_no_aplica`, `lo_que_no_se_activa_viaja_en_el_paquete_y_se_valida` |
| «Doble uso» exige una decisión documentada y no oculta nada más grave | `una_reclasificacion_incompleta_se_rechaza`, `el_doble_uso_exige_su_propia_evidencia` |
| Toda ayuda se pide a Seguridad desde otro teléfono | `toda_ayuda_se_pide_desde_otro_telefono`, `las_reglas_piden_la_ayuda_desde_otro_telefono` |
| El nombre de Google Play no basta | `google_play_se_confirma_con_el_sistema`, `un_play_sin_confirmar_deja_pendientes_las_reglas` |
| Una supervisión sin certificado publicado no se calla, y solo cuenta si está instalada | `una_supervision_sin_certificado_publicado_se_muestra_por_revisar` |
| En Android 10 o anterior ninguna tienda rebaja un aviso | `en_android_10_o_anterior_una_tienda_no_rebaja_nada` |
| El nombre de una tienda no basta para rebajar un aviso | `una_tienda_verificada_rebaja_y_una_sin_verificar_no` |
| El sistema y el MDM se excluyen solo si se comprueba | `sistema_y_mdm_se_excluyen_solo_si_se_comprueba` |
| Una señal que falta deja la regla pendiente y dice cuál es | `una_senal_que_falta_deja_la_regla_pendiente` |
| Los indicadores son los del commit fijado | `los_totales_del_commit_fijado_no_cambian` y `SHA256SUMS` en el CI |
| La importación es estricta | `rechaza_claves_desconocidas_duplicados_y_formatos_invalidos`, `una_rareza_nueva_o_que_ya_no_existe_detiene_la_importacion` |
| Solo se acepta el paquete incluido o uno firmado por una clave conocida | `la_app_solo_acepta_el_paquete_incluido`, `solo_se_abre_el_incluido`, `sin_claves_de_produccion_no_se_acepta_ninguno_de_fuera`, `cualquier_byte_cambiado_invalida_el_paquete` |
| No se vuelve a una versión anterior | `la_version_solo_crece`, `cambiar_el_archivo_por_uno_anterior_no_sirve` |
| Si un paquete falla, sigue el último válido; si vence, se avisa y se sigue | `si_falla_sigue_el_ultimo_valido`, `al_vencer_se_avisa_y_se_sigue` |
| Cambiar de clave, y que una robada no bloquee las actualizaciones | `rotacion_y_clave_filtrada`, `probar-firma.sh` |
| Quitar el instalador no reduce el riesgo | `quitar_el_instalador_no_reduce_el_riesgo_si_se_habia_visto`, `actualizar_desde_otra_tienda_cambia_lo_recordado`, `un_origen_favorable_no_se_recuerda` |
| Quien sustituye a otra regla conserva sus evidencias y la protección de las cuentas | `esp_02_conserva_las_evidencias_y_la_proteccion_de_las_cuentas` |
| No se firma por error una versión que bloquee las siguientes, y se puede salir de ella | `quien_firma_no_puede_saltarse_versiones`, `un_salto_exige_dos_personas_y_vale_solo_para_ese_paquete`, `se_sale_de_una_version_demasiado_alta` |
| Lo nuevo no cambia ninguna regla: ni el perfil, ni el análisis, ni el grafo | `s02_r13_no_toca_las_reglas`, `s01_r23_parcial_no_baja_nada`, `s03_r20_no_toca_gravedad_ni_guia` |
| Borrar el instalador no lo borra de la explicación, si se había visto | `s03_r06_instalador_retirado`, `s03_r26_actualizacion_no_borra_al_primero` |
| Cambiar de clave no borra a quien la instaló | `s03_r09_rotar_la_clave_no_borra_al_instalador` |
| Compartir firma o instalador no acusa a nadie | `s03_r12_certificado_no_culpa`, `legitimos_parecidos_sin_propuestas` |
| Una cadena no crea hallazgos ni cambia su gravedad | `s04_r11_sin_regla_no_hay_cadena`, `s04_r20_gravedad_no_supera` |
| Agrupar no quita pasos de protección | `s04_r21_agrupar_no_quita_pasos` |
| Un análisis antiguo no se da por actual | `cli/tests/revision.rs`, S09-R06 a R08 |
| Una revisión a medias no reemplaza a la última completa | `cli/tests/revision.rs`, S09-R15 |
| La respuesta nunca empieza por desinstalar | Ver [respuesta](respuesta-a-incidentes.md) |

## Fuzzing

El corto, de 60 segundos por objetivo en cada push, es solo una comprobación básica. El largo se pide a mano: 30 minutos por objetivo.

[Ejecución 52018434816](https://github.com/CyberStill-GmbH/qapaq-qhawak/actions/runs/52018434816), 2026-12-26, sobre el cierre de la fase C. **Ningún fallo.**

| Objetivo | Ejecuciones |
| --- | --- |
| `observaciones` | 32,5 millones |
| `linea_base` | 43,1 millones |
| `paquete_reglas` | 40,8 millones |
| `reglas_yaml` | 7,5 millones |
| `indicadores` | 22,8 millones |
| `indicadores_yaml` | 7,3 millones |
