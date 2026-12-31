# S13 · Pruebas

**En breve.** La traducción se prueba en Rust, con el paquete real. El recorrido completo, en un emulador con un APK inofensivo.

| Requisito | Prueba | Entrada | Resultado esperado |
| --- | --- | --- | --- |
| R01 | `s13_r01_nada_del_otro_motor` | Revisión guardada del motor anterior | No queda ningún hallazgo suyo |
| R02 | `s13_r02_paquete_incluido` | El archivo y otro alterado | Se abre con las reglas activas; se rechaza |
| R02 | `s13_r02_la_app_de_quien_supervisa_no_da_aviso` | La app de MMGuardian para padres y la del hijo, con su certificado | Solo avisa la del hijo |
| R03 | `s13_r03_solo_software_espia_abre_la_alerta` | Todas las clasificaciones, y una sin comprobar | Solo una |
| R04 | `s13_r04_consejo_del_motor` | App espía con accesibilidad | Los mismos pasos en sus dos filas, sin paquete en la guía, y también tras restaurar |
| R05 | `s13_r05_lo_grave_no_se_reconoce` | Reconocer cada tipo de guía, y una que empeora | Error en las graves y en lo no comprobado. Deja de estar reconocido |
| R06 | `s13_r06_un_solo_aviso` | Muchas reglas sin comprobar | Una fila. Ninguna «correcto» |
| R07 | `s13_r07_lo_que_ya_no_se_comprueba` | Hallazgo previo y app ilegible, sin leer, retirada | Sigue igual de grave; sigue; desaparece |
| R08 | `s13_r08_urgente_e_incompleta` | Urgente y sin comprobar a la vez | Constan los dos |
| R09 | `s13_r09_accesos` | Con accesos; ilegibles | Fila informativa; categoría sin comprobar |
| R10 | `s13_r10_nombres_hostiles` | Barras, saltos y barras invertidas | Vuelve igual |
| R11 | `s13_r11_no_se_cae` | JSON roto, almacén que falla, texto al azar | Revisa las demás; no hay pánico |
| R12 | `s13_r12_sin_lista` | Android no da la lista | Error, y queda lo anterior |
| R13 | `s13_r13_tras_un_cierre` | Marca de una revisión sin terminar | No se leen nombres, y salen los anteriores |
| R14 | `s13_r14_sin_canal_no_hay_plan` | Sin canales; con uno | Error; caso abierto |
| R15 | `s13_r15_abrir_retomar_y_borrar` | Un caso de principio a fin | Se retoma tras reiniciar. Borrar no deja nada |
| R16 | `s13_r16_lo_que_no_se_busca` | Paquete de publicación, y vencido | Consta |
| R17 | `s13_r17_sin_registros` | Fuentes de la frontera y manifiestos | Sin registros ni Internet |
| R18 | `s13_r18_recorrido_completo` | APK sintético en emulador | Todo el recorrido |
| R19 | `s13_r19_no_dice_resuelto` | Fila informativa, regla sustituida por otra, dato ilegible | Sigue presente |
| R20 | `s13_r20_no_se_pisan` | Restaurar algo viejo y ejecutar una recolección anterior | Queda lo más nuevo |
