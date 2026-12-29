# S07 · Pruebas

**En breve.** Las evasiones las ejecuta el compilador; estas pruebas comprueban que lo haga y que las maneras generales no funcionen en silencio.

| Requisito | Prueba | Entrada | Resultado esperado |
| --- | --- | --- | --- |
| R01 | `s07_r01_exige_dos_evasiones` | Una; dos que se detectan; dos con una que burla; un resultado falso | Solo se acepta la tercera |
| R01 | `s07_r01_todas_las_reglas_del_repositorio` | Las reglas de `reglas/` | Compilan, con dos o más cada una |
| R02 | `s07_r02_lo_que_no_se_ve_se_explica` | `no_detecta` sin nota ni `la_ve`; sin `comprobada` | Rechazadas. El catálogo muestra cada evasión |
| R03 | `s07_r03_la_otra_regla_debe_cumplirse` | `la_ve` con una regla que no se cumple, y con una que no existe | Rechazadas |
| R04 | `s07_r04_no_poder_leer_no_rebaja` | Propiedad: señales al azar, y las mismas con algunas ilegibles | Gravedad nunca menor y ningún paso de protección perdido |
| R05 | `s07_r05_repartir_no_suma` | Accesibilidad en una app y SMS en otra | Dos resultados, sin TRO-01 |
| R06 | `s07_r06_nombre_del_sistema` | `com.android.settings.x` con los accesos de TRO-01 | TRO-01 |
| R07 | `s07_r07_icono_retirado` | Con icono, sin icono dos veces, aceptado | Se dice dos veces con la primera fecha, y deja de decirse |
| R07 | `s07_r07_icono_que_no_se_sabe` | Ilegible antes o ahora; del sistema; desactivada | No se dice |
| R08 | `s07_r08_datos_enormes` | Cada campo por encima de su límite; 2001 apps | Error que lo dice, sin pánico |
| R09 | `s07_r09_reloj_movido` | La misma app con el reloj adelantado y atrasado | Mismos hallazgos, gravedad y guía |
| R10 | `s07_r10_cambio_durante_la_lectura` | Se actualiza dos veces mientras se analiza; se actualiza entre las señales y el archivo | `cambio_durante_la_lectura` |
| R07 | `s07_r07_icono_tras_cambiar_el_certificado` | Cambio de clave sin aceptar, y después sin icono | Lo dice, con el último día |
| R10 | `s07_r10 de dos momentos solo queda lo que se vio`, en Kotlin | Se actualiza dos veces mientras se leen sus señales | Lo visto sigue; lo ausente y lo que tranquiliza queda en duda |
| R10 | `s07_r10_senales_y_archivo_de_dos_momentos` | Versión de las señales distinta de la del archivo | No se abre |
| R11 | `s07_r11_lo_ilegible_no_es_ausente` | Todas las combinaciones de presente, ausente e ilegible | Presente si alguna; ausente solo si todas |
| R12 | `s07_r12_sin_huella_no_se_sabe` | Sin huella oficial | `no_comprobable` |
| R13 | `s07_r13_lector_de_pantalla` | Un lector de pantalla en marcha | Aviso con su paquete, sin acusar y con la guía |
| R14 | `s07_r14_no_cambia_la_revision` | La misma revisión con y sin avisos | El mismo informe, y lo guardado idéntico byte a byte |
| R15 | `s07_r15 toque tapado`, en Kotlin | Marcas de un toque | Presente si estaba tapada, entera o en parte. Hasta Android 9 no se sabe lo segundo |
| R16 | `s07_r16_no_se_guarda` | Apps con accesibilidad | `Debug` no muestra paquetes. Lo guardado lo mira R14 |
