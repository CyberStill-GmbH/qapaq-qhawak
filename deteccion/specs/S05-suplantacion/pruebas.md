# S05 · Pruebas

**En breve.** Todo con nombres e iconos inventados, salvo la medición. Los nombres son los que muestra Google Play en la [propuesta](../../docs/propuesta-apps-protegidas.md): **el que se ve en el teléfono puede ser otro**. Los iconos, los de las apps del emulador.

| Requisito | Prueba | Entrada | Resultado esperado |
| --- | --- | --- | --- |
| R01 | `s05_r01_sin_lista_no_hace_nada` | Lista vacía | Mismas señales que sin la capacidad. SUP-01 consta como sin activar en los dos canales |
| R02 | `s05_r02_protegida_completa` | Sin paquete, sin certificado o sin nombre | Rechazada |
| R03 | `s05_r03_la_original_nunca` | Original; otra app suya, dentro y fuera de la lista; firma ilegible; mismo paquete y otra firma | Nada; nada; sin comprobar; `paquete_de_protegida` |
| R04 | `s05_r04_letras_que_se_confunden` | Cirílico, griego, ancho completo, tildes, invisibles | Igual que el original |
| R05 | `s05_r05_ajuste_por_longitud` | Nombre de tres letras con una distinta; uno largo con una distinta | No; sí |
| R06 | `s05_r06_palabras_comunes` | «Banco móvil» y «Banco Ejemplo» | No |
| R07 | `s05_r07_icono_liso` | Icono de un solo tono | Sin huella |
| R07 | `s05_r07_cambios_pequenos` | Más claro, con menos contraste, con ruido, con sombra | Parecido. Otro dibujo, no |
| R08 | `s05_r08_uno_solo_no_basta` | Cada señal suelta | Sin hallazgo |
| R09 | `s05_r09_umbrales_medidos` | Los nombres de la propuesta | Ninguna pareja de entidades distintas supera el umbral, o consta en la lista de excepciones |
| R08 | `s05_r08_mira_lo_que_ve_la_persona` | Nombre inocente en la app y otro en el lanzador | Se detecta |
| R10 | `s05_r10_ilegible_no_es_ausente` | Sin etiqueta; sin icono | Sin comprobar |
| R11 | `s05_r11_no_afirma_que_es_falsa` | Una imitación completa | Dice a qué se parece y que puede ser legítima. Pide ayuda y banco |
| R12 | `s05_r12_limites` | Lista de más de 100; etiqueta de 200; propiedad: texto al azar | Rechazada; acotado; sin pánico. También `s05_r12_sin_panico` |

## Evasiones

Nombre sin parecido, e icono muy cambiado: no se detectan. Constan en SUP-01.
