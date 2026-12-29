# S11 · Pruebas

**En breve.** La decisión se prueba con datos sintéticos. Archivar, desinstalar y los accesos que quedan, en emulador.

| Requisito | Prueba | Entrada | Resultado esperado |
| --- | --- | --- | --- |
| R01 | `s11_r01_cuatro_resultados` | Un caso por resultado | Los cuatro |
| R01 | `s11_r01_resuelto_solo_si_consta_todo` | Propiedad: datos al azar | Nunca `resuelto` si falta algo, hay restos o la app está |
| R02 | `s11_r02_lista_incompleta` | Sin inventario | No se pudo comprobar |
| R02 | `s11_r02_revision_anterior_no_cuenta` | Revisión de antes de cerrar el diálogo, con y sin la app | No se pudo comprobar. No es un intento fallido |
| R03 | `s11_r03_accesos_vivos` | Falta en la lista y sigue con accesibilidad; lectura fallida | No se pudo comprobar, y la máquina no avanza |
| R04 | `s11_r04_con_administracion` | Con dueño, sin él y sin saberlo | Solo sin dueño es `resuelto` |
| R04 | `s11_r04_venia_con_el_telefono` | Una app del sistema que falta en la lista | No se pudo comprobar |
| R03 | `s11_r03 una lista ilegible deja la duda` | Kotlin: listas legibles e ilegibles | Presente si está en alguna; si no, la duda |
| R05 | `s11_r05_archivada` | Archivada; y sin poder saberlo | Resto; y no se pudo comprobar |
| R06 | `s11_r06_apps_que_instalo` | Iniciadora hoy; recordada; instaladora en Android 10 | Resto en las tres |
| R06 | `s11_r06_quien_la_trajo_sigue_ahi` | Quien trajo la retirada sigue instalado; es del sistema; no consta | Resto; nada; se dice |
| R06 | `s11_r06_quien_la_trajo_en_la_segunda_revision` | Dos revisiones con quien la trajo instalado | Nunca `resuelto` |
| R07 | `s11_r07_rota_su_firma` | La retirada cambió de firma antes de irse | La otra app del autor sigue siendo un resto |
| R09 | `s11_r09_se_quita_el_permiso_de_instalar` | Su última versión ya no pide instalar | Falta `quien_instalo` |
| R07 | `s11_r07_misma_firma` | Un certificado común; uno público | Resto; ninguno |
| R08 | `s11_r08_un_resto_no_es_malware` | Resto con aviso, sin aviso y del sistema | Los textos de cada caso. Ninguno dice desinstalar |
| R09 | `s11_r09_lo_que_falta_se_dice` | Una por fila de la tabla, con un resto | No se pudo comprobar, con el motivo y el resto |
| R09 | `s11_r09_sin_permiso_de_instalar` | La retirada no podía instalar; otra app sin origen | `resuelto` |
| R10 | `s11_r10_dos_maneras_de_no_saber` | Sin lista; con lista y sin una firma | Textos distintos |
| R11 | `s11_r11_no_guarda_nada` | Comprobar con almacenes vigilados | Ninguna escritura |
| R12 | `s11_r12_vuelve` | Vuelve igual y sin hallazgos; con otra firma | Sigue presente; no se pudo comprobar, y puede ser la original |
| R13 | `s11_r13_sin_promesas` | Todos los textos | Sin «limpio», «seguro» ni «protegido» |
| R14 | `s11_r14_otro_perfil` | Con otro perfil, sin él y sin saberlo | Lo pide en el primero y el último |
| R15 | `s11_r15_no_cambia_nada_mas` | Restos con y sin aviso | Mismo informe y mismos casos |

## Legítimos

| Caso | Resultado esperado |
| --- | --- |
| Dos apps de la misma empresa, y se quita una | La otra es un resto: se pregunta si la reconoce, sin alarma |
| Una tienda alternativa que instaló diez apps | Diez restos sin aviso. La interfaz hace una sola pregunta. `s11_r08_legitima_una_tienda_retirada` |

## Evasiones

| Evasión | Resultado esperado |
| --- | --- |
| La segunda app tiene otra firma y su instalador ya no consta | No se detecta. Consta `quien_instalo` o `pudo_instalar_otras` |
| La retirada se reinstala con otro nombre y otra firma | **No se detecta** aquí. La miran las reglas, como a cualquier app |

## En emulador

`comprobar-en-emulador.sh`, de Android 8 a 17: qué queda al desinstalar una app con accesibilidad, y que haya quien administre. Desde Android 15 intenta archivar una app; si el emulador no lo permite, lo dice y queda sin comprobar.
