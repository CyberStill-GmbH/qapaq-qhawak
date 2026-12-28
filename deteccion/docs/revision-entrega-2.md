# Revisión independiente de la entrega 2

**En breve.** El 2026-12-28, dos revisores que no escribieron el código buscaron evasiones y falsos positivos en S01, S02 y S03. **Ninguna regla cambiaba de resultado.** Los fallos estaban en los textos, en lo que se propone revisar y en cuánto podía retrasar la revisión una sola app. Los altos y medios están corregidos, cada uno con su prueba donde se puede probar.

## Evasión

| Gravedad | Hallazgo | Qué se hizo |
| --- | --- | --- |
| Alta | Un servicio que solo recibe avisos de ventana o pulsación figuraba como «no lee la pantalla», y esos avisos traen texto. Tampoco se veía el que actúa como teclado | Cuentan como lectura parcial. Se lee el modo teclado. `s02_r03_servicio_sin_capacidades` |
| Alta | Una app podía agotar el tiempo de la revisión: una lista con miles de espacios, miles de servicios o un archivo de NFC enorme | Corte lineal, 32 servicios sin autorizar como máximo y tope de piezas. Los autorizados se leen todos. `s02_r19 una lista de espacios no agota el tiempo` |
| Media | Cambiar la clave de firma borraba el recuerdo de quien instaló la app | Si la clave anterior autorizó el cambio, y Android lo verificó, es la misma app. `s03_r09_rotar_la_clave_no_borra_al_instalador` |
| Media | Un metadato de NFC de adorno tapaba el de pagos | Se leen todos. El texto dice «la app declara», porque nadie lo comprueba |
| Media | El control de trazabilidad daba por hechas tareas «en parte» y contaba pruebas ignoradas o comentadas | Falla si no entiende algo. Encontró tres tareas mal escritas. `lo_que_no_se_entiende_falla` |
| Baja | Atribuía a Android de hoy lo visto antes el mismo día | Corregido. `s03_r03_lo_que_android_ya_no_dice_no_es_de_hoy` |
| Baja | Con más de 32 servicios autorizados, un cambio en marcha salía como «no» | Ahora no se sabe. `s02_r19 unidos ya no se sabe si alguno cambio en marcha` |
| Baja | Una capacidad declarada con un valor que depende del idioma o del modo oscuro podía leerse como «no» | Queda sin comprobar. **Sin probar en emulador** |
| Baja | Una app actualizada por sí misma no decía que falta saber quién la trajo | Lo dice |

## Falsos positivos

| Gravedad | Hallazgo | Qué se hizo |
| --- | --- | --- |
| Alta | El respaldo acusaba como un hecho: «Alguien vigila a la persona con esta app», también a un gestor de contraseñas | Las seis explicaciones son posibilidades. `s02_r17_ninguna_explicacion_acusa_ni_tranquiliza` |
| Alta | Llamaba «legítima» a una app sin confirmar | Ninguna explicación lo dice |
| Alta | «La instaló Google Play» cuando quizá solo la actualizó | «La instaló o actualizó». Android no distingue las dos cosas |
| Media | Proponía revisar el instalador del teléfono si el fabricante le cambió el nombre | Se reconoce por su nombre **y** por venir con el teléfono. `s03_r11_instalador_del_sistema` |
| Media | Proponía Google Play si no se pudo confirmar, y la tienda del teléfono sin explicar qué es | Google Play, nunca. La tienda lleva su texto: «No la quites ni la desactives por esto» |
| Media | El informe incluía todas las apps de la misma tienda | Solo la señalada y la tienda. `s03_r25_la_tienda_del_telefono_no_lleva_las_demas_apps` |
| Media | «Puede tocar la pantalla por ti» en apps que solo pulsan Atrás | La frase depende del alcance. `s02_r17_la_frase_no_afirma_mas_de_lo_que_abarca` |
| Media | «Esconde partes de su contenido» por usar una función corriente | «Tiene partes que no se pudieron revisar o que no son corrientes» |
| Media | La primera revisión inflaba la confianza posible | Ya no cuenta. `s03_r19_la_primera_revision_no_infla_la_confianza` |
| Media | Un aviso informativo proponía todas las apps del fabricante | No propone. `s03_r12_lo_informativo_no_propone` |
| Media | «No se sabe quién la instaló» en apps del teléfono | «Venía con el teléfono» |
| Baja | Frases confusas sobre los avisos que recibe un servicio, y documentos que no coincidían con el código | Corregidos |

## Lo que queda

- **La app de administración de una empresa** puede salir «por revisar» si instaló una app con aviso y no venía con el teléfono. Lo resuelve la [lista de la organización](decisiones/0008-apps-de-la-empresa.md), sin aprobar.
- **La categoría de NFC** la declara la app. Una de relé puede decir que es de transporte.
- **El cambio de clave** está probado en Rust con datos sintéticos, no con un APK rotado en un teléfono.
- El segundo revisor solo leyó por encima `analisis-apk`, que ya tuvo su propia revisión.
- **Accesibilidad ausente tras reinstalar, en Android 16.** Pasó en una ejecución y no en la siguiente. Lo probable es que Android la retirara, pero **no está confirmado**. Desde entonces la prueba compara el recolector con el ajuste.
