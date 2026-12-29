# Reglas de detección

Una regla por archivo, con el nombre de su identificador: `ESP-01.yaml`. Cada una necesita aprobación. El [catálogo](../docs/catalogo-de-reglas.md) las resume. Las reglas `PRU-*` de `nucleo-rust/crates/reglas/tests/datos` son sintéticas, prueban el motor y no se distribuyen. Sirven también como ejemplo completo del formato.

| Campo | Contenido |
| --- | --- |
| `id`, `version` | Tres mayúsculas, guion y dos o tres dígitos. Versión desde 1. |
| `estado` | `experimental`, `activa` o `inactiva`. Las experimentales no entran en el paquete de publicación. Las inactivas, en ninguno: les falta algo, como una lista aprobada, y constan siempre como sin activar. |
| `titulo`, `explicacion` | Español, sin caracteres invisibles ni de dirección. |
| `clasificacion`, `guia` | Deben ser compatibles: `software_espia` y `app_de_supervision` solo admiten pedir ayuda antes de desinstalar; `troyano_bancario`, cortar la conexión y llamar al banco; `vigilancia_o_control_remoto`, la guía prudente; `doble_uso`, confirmar si la reconoce; `suplantacion`, la prudente. |
| `gravedad`, `confianza` | `informativa` a `critica`; `baja` a `alta`. |
| `tecnicas` | MITRE ATT&CK Mobile. Obligatorio en amenazas. El compilador comprueba el formato, no que la técnica exista. |
| `falsos_positivos` | Al menos uno. |
| `condicion` | Una sola clave: `senal`, `todas`, `alguna` o `al_menos` (`cantidad` y `de`). No hay negación. |
| `salvo` | Señales que descartan la regla si están comprobadas como presentes. |
| `tienda_verificada` | Título, gravedad y explicación del hallazgo si la app viene de una tienda de fabricante verificada. Solo para reglas de vigilancia o de troyano que usan `app.instalador_fuera_de_play`. |
| `variante` | Título, gravedad, guía y explicación cuando lo único que se cumple es la señal indicada. Solo en reglas `revisar` cuya condición es una `alguna`, y nunca más grave que la regla. |
| `sustituye` | Reglas más generales que dejan de mostrarse. Sus señales pasan a la que las sustituye. Sin ciclos. No puede ocultar una regla más grave ni con una guía más prudente. A `software_espia`, `app_de_supervision` y `doble_uso` solo las sustituye otra `app_de_supervision` con la misma gravedad o mayor y al menos dos accesos distintos. Una regla rebajada, o con una exclusión sin comprobar, solo sustituye a las `revisar`. |
| `pruebas` | Al menos un caso `detecta`, uno `legitimo` y uno `incompleto`. Las señales de la regla que una prueba no menciona cuentan como ausentes. |
| `escenarios` | Resultado esperado con tres apps de referencia: `espia_y_troyano`, `tienda_fabricante` y `supervision_con_accesos`. Valores: `detecta`, `rebajada` o `no_aplica`. Obligatorio en reglas de apps. |
| `evasiones` | Al menos dos maneras de burlarla, y al menos una que lo consiga. Cada una lleva `nombre`, `senales`, `resultado` (`detecta`, `incompleto` o `no_detecta`), `la_ve` con otras reglas que sí se cumplen, `comprobada` (`emulador`, `documentacion` o `razonada`) y `nota`. El compilador las ejecuta. Obligatorio en reglas de apps. |

`software_espia` exige al menos dos accesos sensibles distintos. La única excepción es ESP-01, con `identidad.espionaje_confirmado`: ninguna otra regla puede usar esa señal ni sustituirla. Ver [0004](../docs/decisiones/0004-identidad-confirmada.md). `doble_uso` exige `identidad.doble_uso_confirmado` como única condición. Ver [0007](../docs/decisiones/0007-doble-uso.md).

## Cadenas

`cadenas/CAD-01.yaml` y las demás cuentan como una sola historia varios avisos. **No detectan nada:** cada una exige al menos una regla cumplida y no puede declarar gravedad, clasificación ni guía. Llevan `etapas`, cada una con `exige` (grupos de los que hace falta una pista de cada uno) y `citas` de MITRE ATT&CK, que salen de una tabla cerrada. Ver [cadenas de ataque](../docs/cadenas-de-ataque.md) y [S04](../specs/S04-cadenas-de-ataque/spec.md).

Solo se admiten archivos `.yaml`, la carpeta `cadenas` y este README. Compilar ejecuta las pruebas y se detiene en el primer fallo.
