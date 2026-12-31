# S01 · Análisis estático del APK

**En breve.** Lee el archivo de una app instalada, sin ejecutarlo ni copiarlo, para saber qué trae dentro y si intenta despistar a quien lo analiza. Responde con evidencias, nunca con un «está limpia». Si no puede leerlo todo, lo dice y explica por qué.

## Problema

Las señales de hoy salen de lo que Android cuenta de cada app. Un programa malicioso puede traer otro APK dentro, cargar código después de instalarse o deformar su archivo para que las herramientas fallen. Nada de eso se ve desde `PackageManager`.

## Alcance

- APK base, divisiones y todos los DEX de una app instalada.
- Estructura del ZIP, manifiesto binario, tablas de nombres de los DEX y contenido incrustado.
- Comparación entre el manifiesto del archivo y lo que informa Android.

## Fuera de alcance

- Ejecutar, desensamblar o seguir el flujo del código.
- Volver a comprobar la firma: la comprobó Android al instalar.
- Archivos que no son de una app instalada, por ejemplo los de Descargas.
- Patrones de YARA-X, que siguen detrás de una `feature`. Ver [reutilización](../../docs/reutilizacion.md).
- Código descargado después de la instalación: una app corriente no puede leer los datos de otra.

## Requisitos

### Lectura

**S01-R01.** El motor DEBE tratar cada APK como hostil: NO DEBE ejecutar, cargar ni extraer a disco nada de su contenido.

**S01-R02.** CUANDO se analice una app, el motor DEBE leer el APK base, todas las divisiones que informe Android y todos los `classes*.dex` de cada uno, en bloques de tamaño limitado.

**S01-R03.** CUANDO falte por leer una pieza, por la razón que sea, el resultado DEBE ser `parcial`, con el motivo y las piezas sin leer. Los hallazgos ya obtenidos se conservan.

**S01-R04.** CUANDO se agote un límite de tiempo, memoria, entradas o tamaño descomprimido, el resultado DEBE ser `parcial`. NO DEBE decir «sin hallazgos».

**S01-R05.** Una referencia que no aparezca DEBE valer `no_vista`, un estado propio que NO DEBE mostrarse ni contarse como `ausente`. CUANDO el resultado sea `parcial` o el código sea opaco, DEBE valer `no_comprobable`.

**S01-R06.** CUANDO la identidad de la app (versión, fecha de actualización, rutas y tamaño de los archivos) sea distinta antes y después de leer, el motor DEBE descartar el resultado completo y repetir una sola vez. Si vuelve a cambiar, el análisis DEBE quedar `no_comprobable` con motivo `cambio_durante_la_lectura`.

**S01-R07.** CUANDO se pida cancelar, el análisis DEBE detenerse antes del siguiente bloque y devolver `parcial` con motivo `cancelado`.

### Estructura

**S01-R08.** El motor DEBE anotar como anomalía de estructura cada uno de estos casos, sin dejar de analizar el resto:

| Anomalía | Condición |
| --- | --- |
| `entrada_duplicada` | Dos entradas con el mismo nombre |
| `cabeceras_distintas` | La cabecera local y el directorio central no coinciden en nombre o método. También en tamaño o CRC, si no se usa descriptor de datos |
| `metodo_desconocido` | El método no es 0 (sin comprimir) ni 8 (deflate) |
| `cifrado_falso` | La entrada se declara cifrada |
| `tamano_falso` | Lo descomprimido no mide lo declarado, o la entrada se sale del archivo |
| `entradas_solapadas` | Dos entradas distintas ocupan los mismos bytes |
| `manifiesto_malformado` | El manifiesto binario tiene bloques con un tamaño imposible, un tipo desconocido donde no cabe o índices fuera de su tabla |
| `bytes_sin_dueno` | Bytes entre entradas o al final que nada explica |
| `dex_malformado` | Una tabla del DEX se sale del archivo o usa índices fuera de rango |

Un DEX anterior al 041 que mide más de lo que declara se anota como `tamano_falso`.

**S01-R09.** El manifiesto y los recursos con un método distinto de 8 DEBEN leerse sin descomprimir, como hace Android, y anotar la anomalía. Un DEX con un método distinto de 0 y de 8 NO DEBE leerse: se anota y la pieza queda `ilegible`.

**S01-R10.** Las anomalías de estructura DEBEN tener fuerza `apoyo` y contar una sola vez por app, sean cuantas sean. NO DEBEN bastar para un hallazgo.

### Manifiesto

**S01-R11.** El motor DEBE comparar el manifiesto del archivo con lo que informa Android en nombre de paquete, versión, permisos pedidos y componentes con permisos `BIND_*` vigilados.

**S01-R12.** CUANDO difieran el nombre de paquete o la versión, la diferencia DEBE tener fuerza `apoyo`. CUANDO difieran los permisos o componentes, DEBE tener fuerza `contexto`, porque Android añade permisos implícitos y descarta otros según la versión.

### Contenido incrustado

**S01-R13.** El motor DEBE buscar APK, DEX y ELF al comienzo de cada entrada, por su contenido y no por su nombre ni extensión. Los bytes que no expliquen las partes del archivo de la [lista cerrada](diseno.md#bytes-explicados) DEBEN anotarse como anomalía `bytes_sin_dueno`.

**S01-R14.** Un ELF en `lib/` y un `classes*.dex` en la raíz NO DEBEN contarse como incrustados.

**S01-R15.** CUANDO haya un APK incrustado, el motor DEBE anotar su ruta, tamaño y SHA-256. CUANDO quepa en el límite de memoria, DEBE leer también su nombre de paquete; si no, este DEBE valer `no_comprobable` y el resultado ser `parcial`. NO DEBE analizar un APK dentro de otro incrustado.

**S01-R16.** Un APK, DEX o ELF incrustado DEBE tener fuerza `apoyo`.

**S01-R17.** La entropía alta DEBE tener fuerza `contexto`, y NO DEBE calcularse en entradas cuyo contenido se reconozca como un formato ya comprimido. El encargo la admite como apoyo: aquí pesa menos, porque un recurso cifrado es corriente en apps legítimas.

### Código

**S01-R18.** El motor DEBE buscar en las tablas de tipos y métodos de cada DEX las referencias de la [lista cerrada](diseno.md#referencias-vigiladas) y anotar la categoría, el archivo y si apareció como método o solo como texto.

**S01-R19.** Una referencia DEBE describirse como «el código puede», nunca como «la app hace». Su fuerza la decide solo la [tabla de S03](../S03-grafo-de-evidencias/diseno.md#fuerza-de-cada-evidencia).

**S01-R20.** CUANDO haya carga dinámica, reflexión, un DEX incrustado o código nativo, el motor DEBE marcar el código como opaco y decir por qué.

### Resultado

**S01-R21.** Las mismas piezas y los mismos límites DEBEN producir los mismos bytes, en cualquier orden de las divisiones. El tiempo agotado es la única excepción, y se declara en el motivo.

**S01-R22.** Ningún error, registro o motivo DEBE incluir nombres de paquete, rutas ni contenido del APK. Las rutas internas solo aparecen en la evidencia.

**S01-R23.** Un análisis ausente, parcial o fallido NO DEBE rebajar la gravedad, la guía ni la confianza de ninguna regla.

**S01-R24.** CUANDO el análisis no aporte ningún indicio, el resultado DEBE decir qué se revisó y qué no, y NO DEBE usar las palabras «limpia» ni «segura».

## Abusos posibles

| Abuso | Respuesta |
| --- | --- |
| Bomba de descompresión | Se cuenta lo descomprimido, no lo declarado. R04 |
| Miles de entradas o divisiones para agotar el tiempo | `parcial` con motivo. La app pasa a `no_comprobable` en lo que falte. R03, R05 |
| Deformar el ZIP para que el analizador falle | Se lee como Android y la deformación queda anotada. R08, R09 |
| Llamar por reflexión para no figurar como método | La reflexión marca el código como opaco. Lo que se llama, si el nombre va cifrado, **no se ve**: límite conocido. R05, R20 |
| Esconder un DEX tras un byte de relleno, al final de una imagen o cifrado | Los bytes sueltos se anotan, y lo desconocido del bloque de firma y del comentario se muestra como contexto. Dentro de una entrada **no se ve**: límite conocido. R13 |
| Poner un DEX señuelo que Android no puede abrir | No se lee. R09 |
| Cifrar el DEX real y cargarlo al arrancar | Se ve la carga dinámica o el código nativo, no lo que se carga. R20 |
| Actualizar la app durante la lectura | Se descarta y se repite una vez. R06 |
| Provocar `parcial` a propósito | No tranquiliza ni acusa: reduce la cobertura. R23 |
| Hacer pasar por sospechosa a una app legítima | Las apps protegidas y las que cargan módulos muestran lo mismo. Por eso nada de S01 pasa de `apoyo` |

## Límites de Android

| Límite | Fuente | Comprobado |
| --- | --- | --- |
| Las rutas de una app son `sourceDir` y, desde API 21, `splitSourceDirs`, que puede ser `null` | [`ApplicationInfo`](https://developer.android.com/reference/android/content/pm/ApplicationInfo) | Documentación |
| La política de SELinux de Android 16 permite a toda app abrir y leer `apk_data_file` | [`app.te`](https://android.googlesource.com/platform/system/sepolicy/+/refs/heads/android16-release/private/app.te) | AOSP. **Falta en teléfono y en las demás versiones** |
| Una app oculta por la visibilidad de paquetes no entrega su ruta | [Visibilidad de paquetes](https://developer.android.com/training/package-visibility) | Documentación |
| El lector de ZIP de Android 16 rechaza un archivo con nombres repetidos. En una app instalada, una entrada duplicada es por tanto muy rara | [`zip_cd_entry_map.cc`](https://android.googlesource.com/platform/system/libziparchive/+/refs/heads/android16-release/zip_cd_entry_map.cc) | AOSP. Otras versiones, sin comprobar |
| Al extraer un archivo, el lector de ZIP solo admite los métodos 0 y 8. La comprobación del CRC viene desactivada (`kCrcChecksEnabled`), así que un CRC falso no impide la lectura y aquí no se anota. Qué camino usa ART para un DEX en cada versión no se ha comprobado | [`zip_archive.cc`](https://android.googlesource.com/platform/system/libziparchive/+/refs/heads/android16-release/zip_archive.cc) | AOSP |
| Los recursos y el manifiesto con un método distinto de 8 se leen como si no estuvieran comprimidos | [`AssetsProvider.cpp`](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/android16-release/libs/androidfw/AssetsProvider.cpp) | AOSP |
| DEX 041 permite varios DEX lógicos en un archivo, y desde Android 16 es experimental | [Formato DEX](https://source.android.com/docs/core/runtime/dex-format) | Documentación |
| La lista de métodos del DEX incluye todos los que el archivo menciona, los defina o no. No dice si se ejecutan | [Formato DEX](https://source.android.com/docs/core/runtime/dex-format) | Documentación |
