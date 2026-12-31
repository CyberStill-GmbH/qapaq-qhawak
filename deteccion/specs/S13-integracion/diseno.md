# S13 · Diseño

**En breve.** El puerto de la app admite que cada motor declare qué observa. El nuevo entrega los mismos hallazgos de siempre, con su propio consejo dentro, y así ninguna pantalla cambia.

```mermaid
sequenceDiagram
    accTitle: Una revisión en la app
    accDescr: Kotlin recolecta y entrega documentos JSON a Rust. El motor revisa, se traduce a los hallazgos de la app y se guardan en el teléfono.
    participant P as Pantalla
    participant K as RecolectorDeteccion
    participant F as puente-ffi
    participant M as motor
    P->>K: revisar
    K->>F: observaciones y almacenes
    F->>M: revisar_senales
    M-->>F: informe
    F->>F: traducir y conservar lo no comprobado
    F-->>P: resumen y hallazgos
```

*Qué mirar: las pantallas solo reciben hallazgos. No saben qué motor los produjo.*

## Piezas

| Pieza | Dónde |
| --- | --- |
| `MotorDeteccion`, con `type Observacion` | `nucleo/crates/aplicacion` |
| `Consejo`: por qué importa, pasos y si admite reconocerse | `nucleo/crates/dominio` |
| `deteccion_ffi`, `traduccion`, `respuesta_ffi` y `almacenes` | `nucleo/crates/puente-ffi` |
| `ObservacionPuente`, con `ObservacionActual` y `ObservacionDeteccion` | `core/puente-nucleo` |
| `RecolectorDeteccion` y `AlmacenesDeteccion` | `adaptadores/sistema-android` |
| `MotorDeEstaCompilacion`, con el interruptor y `SecuenciaRevision` | `android/app` |

## Traducción

| Del motor | En la app |
| --- | --- |
| Hallazgo | `REGLA:paquete`, por revisar. Informativa si la regla lo es |
| Crítica y alta | Alta. La diferencia se pierde: ver la [decisión](../../docs/integracion.md) |
| Guía de la app | `Consejo`, el mismo en todos sus hallazgos y accesos |
| Reglas sin comprobar, apps sin leer y lista parcial | Un solo aviso, `sin-comprobar` |
| Accesibilidad y administradores activos | `accesibilidad:paquete` y `admin:paquete`, informativos |
| Datos del teléfono | `telefono:dato`, informativos, con `AVISO_AL_CAMBIAR` antes. El identificador cambia cuando el dato está bien, para que la guía sepa si se corrigió |
| Detecciones sin activar, vigencia y atribución | `reglas`, informativo |

El resumen se deriva siempre de la lista: así, tras reabrir la app dice lo mismo. La última línea del detalle nombra la app, porque es la que enseña la lista.

El nombre de la app va entre comillas, porque lo elige ella.

El consejo viaja con el hallazgo hasta el archivo guardado. Las pantallas restauran del disco antes de cada detalle: sin él, una app espía recibiría el texto genérico, que lleva a desinstalar.

## Una a la vez

| Nivel | Qué hace |
| --- | --- |
| Rust | Un cerrojo cubre la revisión entera, con los almacenes. Un pánico no lo inutiliza |
| Kotlin | `SecuenciaRevision` une ejecutar, leer y guardar, también al reconocer |
| Recolector | Uno a la vez en el proceso. Cada recolección lleva su orden de inicio, y Rust ignora la más vieja |

El interruptor cubre los cuatro sitios que revisan: Inicio, Hallazgos, la guía y la revisión periódica.

## Errores

| Fallo | Resultado |
| --- | --- |
| Observación ilegible | Cuenta en `sin-comprobar` |
| Pánico | `catch_unwind`: la revisión falla y la app sigue |
| Almacén | El motor ya lo trata: revisa igual y no reemplaza lo que no pudo leer |
| No se puede guardar la revisión | Se enseña la que tiene el núcleo en memoria |
| Paquete incluido alterado | La revisión falla. Nunca se revisa sin reglas |

## Límites de recursos

2000 apps y 64 KiB por observación, los del motor. La recolección se corta a los 45 segundos y lo pendiente va primero en la siguiente.

## Alternativas descartadas

| Alternativa | Motivo |
| --- | --- |
| Pasar el informe JSON a Kotlin y traducir allí | Las decisiones van en Rust |
| Dos bibliotecas, una con reglas experimentales para desarrollo | Se probaría algo distinto de lo que se publica |
| Un aviso por cada regla sin comprobar | Cientos de filas |
| Cambiar ya la versión publicada | Dejaría de avisar de la depuración y de los accesos sueltos. Es una decisión pendiente |
