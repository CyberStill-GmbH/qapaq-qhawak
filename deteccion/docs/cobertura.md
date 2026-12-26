# Cobertura

## Detección

**Hoy el motor no detecta ninguna amenaza:** no hay reglas aprobadas. Esta tabla recoge el borrador para la fase B.

| Amenaza | Señales | Regla | Prueba | Límite |
| --- | --- | --- | --- | --- |
| App de espionaje conocida | Paquete y certificado de la misma familia de stalkerware. Excluye certificados públicos o de prueba | ESP-01 · **abre P11** | Fase B | Solo familias publicadas con ambos datos |
| Vigilancia o control remoto | Origen dudoso, accesibilidad activa, sin icono y notificaciones, SMS o administrador. Excluye sistema y MDM | ESP-02 · no abre P11 | Fase B | También encaja con un troyano. Se medirán sus falsos positivos |
| Coincidencia parcial | Solo certificado, o solo paquete | ESP-03 · revisar | Fase B | El certificado pesa más, salvo que lo compartan varias familias |
| App de supervisión visible | Familia de tipo *watchware* | ESP-04 · prioridad sobre ESP-01 | Fase B | No se llama maliciosa. Aconseja pedir ayuda antes de desinstalar |
| Acceso suelto u origen | Un permiso, o instalada fuera de Play | ESP-05 · nunca abre P11 | `software_espia_exige_dos_accesos_distintos`, `un_paquete_manipulado_tampoco_rebaja_el_minimo_de_espionaje` | Lo impone el validador |
| Troyano bancario | Por definir | TRO | Fase B | Guía propia: cortar conexión y llamar al banco desde otro teléfono |
| Suplantación | Nombre parecido y origen | SUP | Fase B | Sin certificado oficial verificado no se afirma que la firma sea falsa |
| Emulación NFC, cambios tras actualizar, dispositivo | Señales ya definidas en el contrato | Por definir | Fase B | |

ESP-01 y ESP-04 no podrán compilarse hasta que existan esas señales. ESP-01 a ESP-04 necesitan señales derivadas de indicadores que aún no existen en el catálogo. Se añadirán con el crate `firmas`.

## Garantías del motor

| Garantía | Prueba |
| --- | --- |
| El orden de reglas, señales y archivos no cambia el resultado | `el_orden_no_influye`, `compilar_es_reproducible`, `el_informe_coincide_con_el_ejemplo_del_contrato` |
| Lo no comprobable no reduce la gravedad ni parece limpio | `lo_no_comprobable_nunca_tranquiliza`, `sin_datos_el_resultado_es_incompleto_y_conserva_la_gravedad` |
| Una exclusión sin comprobar no descarta ni oculta | `una_exclusion_sin_comprobar_impide_ocultar_otra_regla` |
| Un dato que falta no lleva a una guía menos prudente | `un_espionaje_sin_comprobar_no_deja_una_guia_menos_prudente`, `lo_no_comprobable_nunca_tranquiliza` |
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
