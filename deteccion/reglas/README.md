# Reglas de detección

Una regla por archivo, con el nombre de su identificador: `ESP-01.yaml`. **Todavía no hay ninguna:** se aprueban en la fase B. Las reglas `PRU-*` de `nucleo-rust/crates/reglas/tests/datos` son sintéticas, prueban el motor y no se distribuyen. Sirven también como ejemplo completo del formato.

| Campo | Contenido |
| --- | --- |
| `id`, `version` | Tres mayúsculas, guion y dos o tres dígitos. Versión desde 1. |
| `titulo`, `explicacion` | Español, sin caracteres invisibles ni de dirección. |
| `clasificacion`, `guia` | Deben ser compatibles: `software_espia` y `app_de_supervision` solo admiten pedir ayuda antes de desinstalar; `troyano_bancario`, cortar la conexión y llamar al banco; `vigilancia_o_control_remoto`, la guía prudente. |
| `gravedad`, `confianza` | `informativa` a `critica`; `baja` a `alta`. |
| `tecnicas` | MITRE ATT&CK Mobile. Obligatorio en amenazas. El compilador comprueba el formato, no que la técnica exista. |
| `falsos_positivos` | Al menos uno. |
| `condicion` | Una sola clave: `senal`, `todas`, `alguna` o `al_menos` (`cantidad` y `de`). No hay negación. |
| `salvo` | Señales que descartan la regla si están comprobadas como presentes. |
| `sustituye` | Reglas más generales que dejan de mostrarse. Sin ciclos. No puede ocultar una regla más grave ni con una guía más prudente. A `software_espia` solo la sustituye `app_de_supervision`. |
| `pruebas` | Al menos un caso `detecta`, uno `legitimo` y uno `incompleto`. Las señales de la regla que una prueba no menciona cuentan como ausentes. |

`software_espia` exige al menos dos accesos sensibles distintos. ESP-01, que se basa en un indicador conocido, necesitará en la fase B una excepción explícita para esa señal.

Solo se admiten archivos `.yaml` y este README. Compilar ejecuta las pruebas y se detiene en el primer fallo.
