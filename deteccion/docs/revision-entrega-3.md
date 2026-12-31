# Revisión independiente de la entrega 3

**En breve.** El 2026-12-28, dos revisores que no escribieron el código buscaron evasiones y falsos positivos en S04, S07 y S09. **Ningún ataque hizo desaparecer un hallazgo ni bajó su gravedad o su guía.** Los fallos estaban en qué se daba por completo y en cómo se contaba la historia. Los altos y medios están corregidos, cada uno con su prueba donde se puede probar. Probaron con datos sintéticos, no con un teléfono.

## Evasión

| Gravedad | Hallazgo | Qué se hizo |
| --- | --- | --- |
| Alta | Una revisión con la lista de apps cortada contaba como completa y reemplazaba al último resultado, que sí tenía el troyano | Termina como `ListaIncompleta` o `FaltanSenales` y no reemplaza nada. `s09_r15_lista_cortada_no_reemplaza` |
| Media | Con un cambio de certificado sin aceptar, se olvidaba todo en cada revisión: ni icono retirado ni CAD-05, y un aviso de reloj falso | Se recuerdan los certificados vistos la última vez. `s07_r07_icono_tras_cambiar_el_certificado`, `s04_r09_cambio_de_certificado_sin_aceptar` |
| Media | Reinstalar el troyano borraba CAD-01 | Los accesos de una instalación anterior no cuentan para la nueva. `s04_r07_reinstalar_empieza_de_nuevo` |
| Media | Unas apps que siempre agotan su tiempo dejaban sin turno a otra para siempre | A igual riesgo, van detrás. `s09_r14_unas_lentas_no_dejan_a_otra_sin_turno` |
| Media | Una app con la versión ilegible nunca se abría | Basta la fecha para saber que es la misma. Se analiza y no se guarda. `s09_r02_version_ilegible_se_abre_sin_guardar` |
| Baja | CAD-05 se negaba sin decir que la revisión anterior tuvo dudas | Lo dice. `s04_r12_revision_anterior_con_dudas` |
| Baja | Una app que desaparece un instante al actualizarse contaba como desinstalada | Si ya se leyó una vez, se conserva en duda. **Sin prueba: no se sabe si Android llega a hacerlo** |
| Baja | Lo que quede sin comprobar de quien instaló no añade pasos al grupo | **No se cambia.** Consta en su propia ficha, y sumarlo alarmaría a quien tiene una tienda a medio leer. Aclarado en S04-R21 |

## Falsos positivos

| Gravedad | Hallazgo | Qué se hizo |
| --- | --- | --- |
| Alta | «No llegó desde Google Play» de un navegador que sí vino de Play, si ese día no se leyó | Queda sin comprobar. `s04_r29_no_atribuye_origen_a_quien_vino_de_play` |
| Alta | «La instaló» nombraba a la app de una instalación anterior | Solo se afirma si se vio después de instalarla. `s04_r07_reinstalar_empieza_de_nuevo` |
| Alta | «Archivo analizado» cuando se cortó a mitad | «Archivo analizado solo en parte». `s09_r03_a_medias_no_es_analizado` |
| Alta | Faltaba «si alguien te vigila, podría notarlo» en casos ambiguos | Va siempre que se pide no desinstalar. `s04_r21_no_desinstalar_lleva_el_aviso` |
| Media | Aviso de reloj con el reloj bien, tras una revisión cortada | Se compara con la última lectura de esa app. `s04_r09_una_revision_cortada_no_es_un_reloj_movido` |
| Media | Una app desactivada contaba como oculta | Ya no. `s04_r05_desactivada_no_se_oculta` |
| Media | «No llegó desde Google Play» de una app que otra tienda solo actualizó | «No consta que venga de Google Play» |
| Media | Una actualización vieja y un permiso reciente parecían causa y efecto | Se dice que hubo una revisión sin avisos entre medias. `s04_r05_actualizacion_vieja_y_acceso_reciente` |
| Media | Al plegar hallazgos se escondían apps enteras, también quien instaló a las demás | Esa se ve siempre, y el informe cuenta las `apps_ocultas`. `s04_r24_quien_instalo_a_las_demas_se_ve` |
| Media | La guía de integración permitía rechazar toques en «Pedir ayuda» | Copia S07-R15: solo tres acciones sensibles |
| Media | «Se instaló, actualizó o quitó alguna app» cuando solo faltaba un dato | El texto lo admite |
| Baja | Títulos y frases que sonaban a sospecha o sin sentido, y diagramas que parecían un orden en el tiempo | Corregidos |

## Lo que queda

- **Una app que siempre agota su tiempo** puede impedir que la profunda termine si el tiempo total es corto. Los hallazgos salen igual y se dice qué archivo falta. Los dos límites se fijan con medidas en un teléfono.
- **Dos versiones del mismo hecho.** Quien reinstala su app en cada revisión hace menos preciso el orden, no lo borra.
- **Un depurador nativo** puede no verse: Android solo informa del de Java.
- **Un reloj anterior al año 2000** no permite formar la solicitud. La app debe decirlo y no mostrar una revisión.
- **Un lector de pantalla de fuera de Play que lee avisos** sigue recibiendo «Posible app de vigilancia o control remoto» (TRO-02, experimental). Está declarado como falso positivo de la regla.
- No se sabe qué filtros de luz activan el aviso de ventana tapada en un teléfono real.
- **El commit `8a03c3f` incumplió nuestro propio control:** cambió código de S01 y S03 sin tocar sus especificaciones. No se reescribe, porque exigiría forzar el push. Los cambios están anotados en los dos diseños desde el commit siguiente.
