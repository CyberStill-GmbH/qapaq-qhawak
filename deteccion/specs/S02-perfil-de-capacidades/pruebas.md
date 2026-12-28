# S02 · Pruebas

**En breve.** Casos de datos sin Android, más la app sintética en emulador para lo que viene del sistema. *La lista completa, generada, está en [trazabilidad](../../docs/trazabilidad.md).*

| Requisito | Prueba | Entrada | Resultado esperado |
| --- | --- | --- | --- |
| R01 | `s02_r01_siempre_ocho` | Propiedad: observaciones al azar | Ocho capacidades, cada una con evidencias si no es `ausente` |
| R02 | `s02_r02_ilegible_no_es_ausente` | Propiedad: cambiar una señal a `no_comprobable` | Ningún nivel pasa a `ausente` |
| R03 | `s02_r03_tabla_de_fuentes` | Un caso por celda de la tabla | El nivel de esa celda |
| R03 | `s02_r03_pulsar_sin_pedir_gestos` | Servicio solo con `CAN_RETRIEVE_WINDOW_CONTENT` | `tocar_por_la_persona` activa y total |
| R03 | `s02_r03_servicio_sin_capacidades` | Servicio enlazado sin capacidades: con cada tipo de aviso, como teclado y sin ninguno | `interceptar_codigos` y `leer_pantalla` parcial con todos menos el último; `impedir_su_retirada` y `tocar_por_la_persona` parcial siempre |
| R03 | `s02_r03_no_aplica_no_es_no` | `ocultarse` declarada y `usar_nfc` concedida | `no_aplica` |
| R03 | `s02_r03_nfc_que_solo_lee` | Permiso `NFC` sin servicio de emulación | Leer: declarada. Emular: no |
| R04 | `s02_r04_una_raiz_por_acceso` | Solo accesibilidad activa con todas sus capacidades | Todas las que sostiene, con una sola raíz |
| R05 | `s02_r05_codigo_no_crea_capacidad` | Referencia `gestos` sin servicio de accesibilidad | `tocar_por_la_persona` ausente |
| R06 | `s02_r06_detalle_en_emulador` | App sintética con un servicio y dos apps objetivo | Capacidades, eventos y objetivo leídos. Emulador, toda la matriz |
| R07 | `s02_r07 sin lista o con una vacia son todas`, en Kotlin | `packageNames` nulo y vacío | Nulo: «todas las apps». Vacío: se anota lo que Android haga, medido en emulador |
| R08 | `s02_r08_autorizado_sin_enlazar` | Autorizado; manifiesto que lee y toca, con dos apps; enlazada `no_comprobable` | `leer_pantalla` y `tocar_por_la_persona` activas. Alcance `no_comprobable` |
| R08 | `s02_r08 sin tipo: declarada` | App sintética sin tipo de respuesta, API 26 a 33, en emulador | Igual que la anterior |
| R09 | `s02_r09_cambio_en_marcha` | Manifiesto con dos apps, enlazada con todas | Las dos configuraciones e indicio `contexto` |
| R10 | `s02_r10_cuenta_objetivos` | Cinco apps, tres instaladas, con y sin lista de protegidas | «5, 3 instaladas». Las protegidas, solo con lista |
| R11 | `s02_r11_herramienta_no_rebaja` | TRO-01 con y sin `isAccessibilityTool` | Mismo hallazgo, misma gravedad |
| R12 | `s02_r12_control_amplio_con_cualquier_origen` | Accesibilidad y administración activas, con origen Play, fuera de Play y en duda | «Control amplio» en los tres. ACC-03 solo fuera de Play, como hoy |
| R12 | `s02_r12_control_amplio_en_duda` | Accesibilidad activa, administración `no_comprobable` | `no_comprobable` |
| R13 | `s02_r13_no_toca_las_reglas` | Propiedad: evaluar con y sin detalle de accesibilidad | Hallazgos, gravedad y guía idénticos |
| R14 | `s02_r14_instalador_retirado` | Instalador `ausente`, iniciador `no_comprobable`, origen recordado fuera de Play | «Hoy no se sabe. El 2026-12-20 constaba fuera de Google Play» |
| R14 | La misma prueba | Igual, con otro certificado | Sin origen recordado |
| R14 | La misma prueba | Google Play recordado y hoy perdido | No aparece. «No se sabe quién la instaló o actualizó» |
| R15 | `s02_r15_sin_registro_anterior` | Origen perdido y línea base sin registro; o con uno favorable | «No se sabe quién la instaló o actualizó» |
| R16 | `s02_r16_nfc_de_pagos` | Servicio con grupo `payment`, con grupo `other` y con metadatos ilegibles | Pagos, otros y `no_comprobable` |
| R17 | `s02_r17_legitimas_sin_acusar` | Lector de pantalla, gestor de contraseñas, asistencia remota, MDM y bloqueador de llamadas | Sin gravedad. Cada texto coincide con uno fijado en un archivo, que revisa una persona. Empiezan por «puede», y dicen para qué sirve en una app legítima |
| R18 | `s02_r18_orden_indiferente` | Propiedad: servicios y señales en cualquier orden | Bytes idénticos |
| R19 | `s02_r19 los senuelos no esconden el servicio autorizado`, en Kotlin | App que cumple TRO-01, con decenas de servicios señuelo sin autorizar, miles de objetivos y uno autorizado que lee y toca, al final | El servicio autorizado llega entero. `leer_pantalla` y `tocar_por_la_persona`, activas. Objetivos `no_comprobable`. La observación cabe |

## Contrato

Los mismos JSON de ejemplo se leen en Rust y se escriben en Kotlin: servicio completo, sin enlazar y con la lista recortada.

## Evasiones

| Evasión | Resultado esperado |
| --- | --- |
| Ampliar el objetivo y volver a reducirlo entre dos revisiones | No se ve. Límite conocido, sin prueba posible |
| Diez mil apps objetivo | Lista recortada, con su total. `s02_r19 una lista larga dice cuantas son y no cuales` |
