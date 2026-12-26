# Documentación de Qapaq Qhawak

Índice de la documentación del repositorio. La fase 2 dejó la base de la app Android: sistema de diseño, navegación provisional de cuatro pestañas, puente UniFFI y variantes `personal` y `gestionada`. Las pantallas P01 a P13 de `docs/diseno/PROMPT_MAESTRO.md` aún no están implementadas.

Esta carpeta describe el código actual. Cuando el código y la ficha de diseño no coinciden, la diferencia queda en [desviaciones](diseno/desviaciones.md).

## Diseño y experiencia

| Documento | Contenido |
| --- | --- |
| [Prompt maestro](diseno/PROMPT_MAESTRO.md) | Fichas P01–P13, tokens, arquitectura objetivo y orden de fases. No se edita desde la documentación de pantallas. |
| [Referencias visuales](diseno/referencia/) | Tablero y una imagen por pantalla. Mandan en composición; las letras deformadas no se copian. |
| [Sistema de diseño](diseno/sistema-de-diseno.md) | Tokens, tipografía, componentes y variantes tal como están en `android/core/diseno`. |
| [Pendientes de diseño](diseno/pendientes.md) | Destinos sin diseño y pantallas P01–P13 aún no construidas. |
| [Desviaciones](diseno/desviaciones.md) | Diferencias entre el código de la fase 2 y el prompt maestro. |
| [Mapa de navegación](experiencia/mapa-de-navegacion.md) | Rutas reales, pestañas y destinos que el grafo todavía no declara. |

Todavía no hay fichas `docs/diseno/pantallas/PNN-nombre.md`, ni `accesibilidad.md`, `contenido-y-tono.md`, `flujos-de-usuario.md`, `interacciones.md` ni `revision-heuristica.md`. Esos documentos corresponden a pantallas aprobadas.

## Arquitectura

| Documento | Contenido |
| --- | --- |
| [Contexto y contenedores](arquitectura/contexto-y-contenedores.md) | C4 niveles 1 y 2 de la app 0.2.0. |
| [Módulos y dependencias](arquitectura/modulos-y-dependencias.md) | Módulos Gradle y crates que existen hoy, puertos y adaptadores. |
| [Puente Kotlin–Rust](arquitectura/puente-kotlin-rust.md) | Contratos UniFFI, hilos, errores y persistencia. |
| [ADR 0003](adr/0003-reglas-en-la-jvm.md) | Reglas en la JVM. Reemplazado en parte. |
| [ADR 0004](adr/0004-verificacion-por-capas.md) | Verificación por capas. Reemplazado en parte. |
| [ADR 0005](adr/0005-contrato-de-marcas.md) | Contrato de marcas. Reemplazado en parte. |
| [ADR 0006](adr/0006-interfaz-sin-androidx.md) | Interfaz sin AndroidX. Reemplazado en parte. |
| [ADR 0007](adr/0007-endurecimiento-del-motor.md) | Endurecimiento del motor. Reemplazado en parte. |
| [ADR 0008](adr/0008-nuevas-comprobaciones.md) | FN-09 a FN-12. Pendiente. |
| [ADR 0009](adr/0009-alertas-cobertura-y-reporte.md) | Alertas, cobertura y reporte. Pendiente. |
| [ADR 0010](arquitectura/decisiones/0010-uniffi.md) | Adopción de UniFFI. |
| [ADR 0011](arquitectura/decisiones/0011-persistencia-local.md) | DataStore y exclusión de copias. |
| [ADR 0012](arquitectura/decisiones/0012-puerto-motor-deteccion.md) | Puerto `MotorDeteccion`; la fase 2 sigue con las comprobaciones actuales. |
| [Conciliación con backend-ci](arquitectura/conciliacion-backend-ci.md) | Qué se conserva de `dotcita/qhawak-backend-ci` sin fusionar esa rama. |
| [Modelo de amenazas](arquitectura/modelo-de-amenazas.md) | STRIDE de la revisión local. |
| [Arquitectura 0.1.0](arquitectura.md) | C4 de la app anterior (Views, JNI y un solo módulo). Describe el estado previo a la fase 2. |

## Requisitos, motor y pruebas

| Documento | Contenido |
| --- | --- |
| [Requisitos y aceptación](requisitos.md) | FN y NFN de la revisión local. Varios criterios siguen redactados para la interfaz 0.1.0. |
| [ADR 0001](adr/0001-inspeccion-local.md) | Inventario local y `QUERY_ALL_PACKAGES`. |
| [ADR 0002](adr/0002-motor.md) | Clasificador JNI anterior; el ADR 0010 lo sustituye en el puente. |
| [Fuentes de Android](fuentes-android.md) | Qué puede observar la app por versión. |
| [Motor](motor.md) | Compilación de `libqhawak.so`. |
| [Pruebas](pruebas.md) | Plan de verificación de la fase 2 y equivalencia con `main`. |

## Qué hay en el código de la fase 2

- Arranque en `android/app/src/main/java/pe/qapaq/qhawak/MainActivity.kt`: tema oscuro y cuatro pestañas.
- Inicio provisional con revisión real: `android/funcionalidades/inicio/`.
- Hallazgos, Apps y accesos y Ajustes provisionales, sin datos de la revisión.
- Núcleo en `nucleo/crates/` con `EjecutarRevision`, `ObtenerResumen` y `ListarHallazgos`.
- Variantes en `android/app/build.gradle.kts`. `personal` no declara `INTERNET`. `gestionadaRelease` está deshabilitada.
