# S09 · Pruebas

| Requisito | Prueba | Entrada | Resultado esperado |
| --- | --- | --- | --- |
| R01 | `s09_r01_las_senales_no_salen_de_la_cache` | App en caché que hoy gana accesibilidad | El acceso aparece |
| R02 | `s09_r02_que_apps_se_analizan` | Nueva, modificada, señalada, pendiente media, igual con y sin análisis vigente | Todas menos la igual con análisis vigente |
| R02 | `s09_r02_cancelar_no_la_saca_de_la_lista` | Cancelar y repetir; cambiar las reglas y repetir; caché dañada | Vuelve a estar en el plan |
| R03 | `s09_r03_sin_analizar_no_es_limpia` | App que no pasa a la profunda, con y sin análisis guardado | Guardado con fecha, o «sin analizar» |
| R04 | `s09_r04_primero_lo_urgente` | Propiedad: apps en cualquier orden | El mismo orden, por riesgo |
| R02 | `s09_r02_version_ilegible_se_abre_sin_guardar` | Versión ilegible y fecha legible | Se abre. No se guarda |
| R03 | `s09_r03_a_medias_no_es_analizado` | Cada motivo de análisis parcial | «Analizado solo en parte» |
| R14 | `s09_r14_unas_lentas_no_dejan_a_otra_sin_turno` | Tres apps que agotan su tiempo y tiempo total para tres | La cuarta va primero la vez siguiente |
| R15 | `s09_r15_lista_cortada_no_reemplaza` | Sin inventario; e inventario con una app sin leer | No reemplaza |
| R04 | `s09_r04 primero lo pendiente y lo delicado`, en Kotlin | Apps pendientes y con accesibilidad | Se leen antes |
| R05 | `s09_r05_la_profunda_no_rebaja` | Propiedad: análisis al azar | Mismos hallazgos, gravedad y guía |
| R06 | `s09_r06_cualquier_cambio_invalida` | Cambiar una a una las diez partes de la llave | No se reutiliza nunca |
| R07 | `s09_r07_identidad_incompleta` | Cada parte ilegible | Ni se guarda ni se reutiliza |
| R08 | `s09_r08_que_se_guarda` | Completo, parcial por tamaño, cancelado, sin tiempo, ilegible | Solo los dos primeros |
| R09 | `s09_r09_lleva_su_fecha` | Análisis reutilizado al día siguiente | Fecha del primero |
| R10 | `s09_r10_sin_hallazgos_y_se_borra` | Caché escrita tras un hallazgo, y `borrar_datos` | Ni reglas ni accesos en los bytes. Vacía |
| R11 | `s09_r11_danada_se_descarta` | Propiedad: bytes al azar, truncados y de otro formato | Se descarta y la revisión termina |
| R11 | `s09_r11_ida_y_vuelta` y `s09_r11_la_semilla_es_valida` | Propiedad: análisis al azar | Se lee lo mismo que se escribió |
| R12 | `s09_r12_olvida_las_desinstaladas` | Inventario completo e incompleto | Se borra solo con el completo |
| R13 | `s09_r13_progreso_real` | Propiedad: listas de cualquier tamaño, con cancelación | No retrocede ni llega al total antes de tiempo |
| R14 | `s09_r14_cancelar_dice_lo_que_falta` | Cancelar en cada punto | Para, y lista las que faltan |
| R14 | `s09_r14_una_app_enorme_no_gasta_el_tiempo_de_todas` | Límite corto por app | Las dos se abren. Ninguna se guarda |
| R15 | `s09_r15_sin_terminar_no_reemplaza` | Completa, y después una cancelada | Sigue la primera. Lo hallado en la segunda se ve |
| R16 | `s09_r16_nunca_dice_que_es_actual` | Cambian las reglas, los indicadores, el motor o una app; una app gana accesibilidad sin actualizarse | Dice qué cambió. Siempre advierte de los accesos |
| R17 | `s09_r17_el_informe_lleva_fecha` | Cualquier revisión | Fecha, y ningún texto promete vigilancia |
