# S01 · Pruebas

**En breve.** Todos los archivos se construyen dentro de la prueba, byte a byte o con un generador propio. Ninguno contiene malware. *Están en `crates/analisis-apk/tests/analisis.rs` y `dominio/src/analisis.rs`, salvo las marcadas como pendientes.*

| Requisito | Prueba | Entrada | Resultado esperado |
| --- | --- | --- | --- |
| R01 | `s01_r01_no_escribe_en_disco` | Regla de Clippy `disallowed-methods` en el crate: escribir, crear o ejecutar archivos | La lista está puesta y nadie la apaga. El CI falla con una llamada de esas |
| R02 | `s01_r02_lee_todas_las_piezas` | Base y dos divisiones, con `classes.dex` y `classes2.dex` y una referencia distinta en cada uno | Aparecen las cuatro referencias. Ninguna lectura supera `max_bloque` |
| R03 | `s01_r03_pieza_ilegible_deja_parcial` | Una división devuelve error | `parcial`, motivo `ilegible`, esa pieza. Se conserva lo de la base |
| R04 | `s01_r04_limite_agotado_es_parcial` | Un caso por límite, con un byte o una entrada de más | `parcial` con el motivo correspondiente |
| R04 | `s01_r04_bomba_de_descompresion` | Entrada que declara 1 KiB y produce más que el límite | Se detiene en el límite. Memoria acotada |
| R04 | `s01_r04_relleno_hostil_no_multiplica_la_lectura` | Miles de rellenos de 31 bytes | Lee menos de seis veces el archivo |
| R05 | `s01_r05_no_vista_no_es_ausente` | APK completo y sin referencias | Todas `no_vista` |
| R05 | `s01_r05_limite_al_azar_nunca_dice_no_vista` | Propiedad: APK válido con un límite agotado al azar | Si es `parcial`, ninguna es `no_vista` |
| R06 | `s01_r06_actualizada_una_vez_repite` | La identidad cambia tras la primera lectura | Resultado de la segunda lectura, sin nada de la primera |
| R06 | `s01_r06_actualizada_dos_veces_no_comprobable` | La identidad cambia siempre | `no_comprobable`, `cambio_durante_la_lectura`, dos lecturas exactas |
| R07 | `s01_r07_cancelar_detiene` | `Control` cancela en el bloque *n* | No se lee el bloque *n + 1* |
| R08 | `s01_r08_cada_anomalia` | Un APK por fila de la tabla y uno correcto | Solo la anomalía esperada. En el correcto, ninguna |
| R08 | `s01_r08_bytes_al_azar_no_rompen` | Propiedad: APK válido con bytes cambiados | Termina sin pánico |
| R08 | `s01_r08_descriptor_de_datos_es_legitimo` | Tamaño cero en la cabecera local, con el bit 3 activo | Ninguna anomalía |
| R09 | `s01_r09_metodo_falso_se_lee_como_android` | Manifiesto sin comprimir con método 0x1234; y `classes2.dex` igual | Manifiesto leído y `metodo_desconocido`. El DEX, `ilegible` y sin referencias |
| R10 | `s01_r10_muchas_anomalias_cuentan_una` | Ocho anomalías a la vez | Un indicio de raíz `contenido_oculto`, fuerza `apoyo`. Ningún hallazgo |
| R11 | `s01_r11_compara_manifiesto` | Archivo con otra versión y un servicio de accesibilidad que Android no informa | Dos diferencias |
| R12 | `s01_r12_permiso_implicito_es_contexto` | Android informa un permiso que el archivo no pide | Diferencia con fuerza `contexto` |
| R13 | `s01_r13_busca_por_contenido` | APK llamado `assets/foto.png`, DEX en `res/raw/a.txt`, bytes sueltos entre dos entradas | Los dos aparecen y `bytes_sin_dueno` |
| R13 | `s01_r13_relleno_de_herramientas_es_legitimo` | Huecos con ceros y con el relleno de `zipflinger`; el mismo con un byte dentro | Sin anomalía. Con el byte, `bytes_sin_dueno` |
| R13 | `s01_r13_apk_real_firmado` | En el CI: todos los APK de laboratorio, compilados, alineados y firmados con las herramientas de Android | Completos, sin anomalías ni incrustados |
| R13 | `s01_r13_bloque_de_firma_y_comentario` | DEX con identificador desconocido en el bloque de firma; comentario final | Dos contextos |
| R14 | `s01_r14_bibliotecas_normales` | App legítima con `lib/arm64-v8a/x.so` y tres DEX en la raíz | Ningún incrustado |
| R15 | `s01_r15_no_entra_en_el_segundo_nivel` | APK dentro de un APK incrustado | Un solo incrustado, con su SHA-256 y paquete |
| R15 | `s01_r15_incrustado_que_no_cabe` | APK incrustado mayor que `max_incrustado` | SHA-256 correcto, paquete `no_comprobable`, `parcial`. Memoria acotada |
| R16 | `s01_r16_apk_de_reloj_es_solo_apoyo` | Legítimo parecido: app con un APK para reloj en `res/raw` | Indicio `apoyo` |
| R17 | `s01_r17_entropia_ignora_comprimidos` | JPEG, ZIP y datos al azar | Solo los datos al azar, con fuerza `contexto` |
| R18 | `s01_r18_cada_referencia` | Un DEX por referencia y otro con el nombre solo como texto | `Metodo` o `Texto` según el caso |
| R18 | `s01_r18_dex_041` | Contenedor con dos DEX lógicos | Se leen los dos |
| R19 | `s01_r19_textos_no_afirman_uso` | Todas las categorías | El texto empieza por «El código puede» |
| R20 | `s01_r20_codigo_opaco` | Cada cargador, reflexión, DEX incrustado y código nativo, por separado | Las demás referencias, `no_comprobable` con motivo `codigo_opaco` |
| R21 | `s01_r21_orden_indiferente` | Propiedad: las divisiones en cualquier orden | Bytes idénticos |
| R22 | `s01_r22_errores_sin_contenido` | Rutas y paquetes con un texto marcado | El texto marcado no aparece en ningún error |
| R23 | `s01_r23_sin_analisis_nada_baja` | Propiedad: observación con y sin análisis, y con análisis parcial | Gravedad, guía y confianza nunca bajan |
| R24 | `s01_r24_no_dice_limpia` | APK correcto y sin indicios | Lista de lo revisado. Sin «limpia» ni «segura» |

## Además

- **Fuzzing:** `apk`, con el archivo entero, y `apk_dentro`, que mete los bytes en un ZIP correcto para llegar al manifiesto, al código y a lo incrustado. Sin pánicos y sin pasar los límites.
- **Contraste:** en laboratorio, el manifiesto leído se compara con el de `aapt2` para la app sintética.
- **Emulador:** la app sintética, con divisiones, en toda la matriz de API. Comprueba que el archivo de otra app se puede leer.

## Evasiones que se prueban y no se resuelven

| Evasión | Resultado esperado |
| --- | --- |
| Nombre de clase cifrado y llamada por reflexión | Código opaco y las demás `no_comprobable`, nunca `no_vista`. `evasion_reflexion_cifrada` |
| DEX tras un byte de relleno, al final de una imagen o con XOR | No aparece. `evasion_incrustado_disfrazado` documenta el límite |
| Todo el comportamiento en código nativo | Cobertura `CodigoOpaco` |
