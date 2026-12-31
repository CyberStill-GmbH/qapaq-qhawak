# S12 · Pruebas

| Requisito | Prueba | Entrada | Resultado esperado |
| --- | --- | --- | --- |
| R01 | `s12_r01_una_sola_app` | Revisión con diez apps, relaciones y cadenas | Solo el paquete pedido aparece en los bytes |
| R02 | `s12_r02_instalador_si_acepta` | Con y sin la opción | Aparece solo con ella |
| R03 | `s12_r03_sin_identificadores` | Etiqueta con una marca reconocible | No aparece. El esquema no tiene esos campos |
| R04 | `s12_r04_lo_necesario` | TRO-01 en un teléfono con otras apps | Todos los datos, según el esquema |
| R04 | `s12_r04_app_ya_retirada` | Retirada comprobada; retirada según la persona | Lo dice; no lo dice, ni sus accesos |
| R04 | `s12_r04_cambio_de_firma` | Otra app con el mismo identificador | Conserva los avisos de antes y dice que cambió la firma |
| R05 | `s12_r05_cobertura` | Regla sin comprobar, archivo a medias, publicación | Consta todo |
| R06 | `s12_r06_solo_tras_aceptar` | API; sin canal | Solo `aceptar` da bytes y consume la vista. Sin canal no hay vista |
| R07 | `s12_r07_vista_igual_al_archivo` | Propiedad: informes al azar | Cada valor del JSON está en las filas, y al revés |
| R07 | `s12_r07_cada_dato_tiene_nombre` | Un informe con todos los campos | Ninguna fila lleva el nombre interno |
| R08 | `s12_r08_avisa_siempre` | Espionaje, doble uso, por revisar y troyano | Avisa en los cuatro |
| R09 | `s12_r09_sin_respuestas_de_la_persona` | Siete recorridos con respuestas distintas; app ya quitada, con y sin evidencia | Los mismos bytes |
| R10 | `s12_r10_mismos_bytes` | Dos veces; muchos hallazgos | Iguales; acotado |
| R11 | `s12_r11_sin_afirmaciones` | Textos | Ni «malicioso» ni «limpio» como afirmación |
| R12 | `s12_r12_no_guarda_nada` | Almacenes vigilados | Ninguna escritura |
