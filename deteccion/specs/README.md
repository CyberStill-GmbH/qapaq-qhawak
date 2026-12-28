# Especificaciones

**En breve.** Cada capacidad nueva se especifica aquí antes de programarla. Un requisito tiene un identificador que no cambia y al menos una prueba que lo cita. S01, S02 y S03 están implementadas y sin conectar con la app; S04 y S10, solo diseñadas. Lo que falta de cada una está en su `tareas.md`.

| Capacidad | Pregunta que responde | Estado |
| --- | --- | --- |
| [S01 · Análisis del APK](S01-analisis-apk/spec.md) | ¿Qué hay dentro de la app, y esconde algo? | Implementada, sin conectar |
| [S02 · Perfil de capacidades](S02-perfil-de-capacidades/spec.md) | ¿Qué puede hacer la app en este teléfono? | Implementada, sin conectar |
| [S03 · Grafo de evidencias](S03-grafo-de-evidencias/spec.md) | ¿Cómo se relaciona lo encontrado, y cómo se sabe? | Implementada, sin conectar |
| [S04 · Cadenas de ataque](S04-cadenas-de-ataque/spec.md) | ¿Qué pasó, contado como una sola historia? | Especificada |
| [S10 · Remediación](S10-remediacion/spec.md) | ¿Qué hace la persona, y funcionó? | Especificada |

## Archivos

| Archivo | Contenido |
| --- | --- |
| `spec.md` | Problema, alcance, requisitos, abusos y límites de Android con su fuente |
| `diseno.md` | Tipos, puertos, algoritmo, errores, límites de recursos y alternativas descartadas |
| `pruebas.md` | Casos por requisito: entrada y resultado esperado |
| `tareas.md` | Pasos pequeños y su estado |

## Convenciones

- **Requisito:** `S04-R03`. Un número nunca se reutiliza. Si se retira, queda escrito con la palabra **Retirado** y el motivo.
- **Prueba:** su nombre empieza por el requisito en minúsculas, `s04_r03_orden_posible_no_es_determinante`. En Kotlin, igual.
- **DEBE** y **NO DEBE** obligan. Lo demás es explicación.
- **Estados de una tarea:** pendiente, en curso o hecha.
- En S04 y S10, los tipos y funciones marcados como *nuevos* todavía no existen.
- Un requisito que solo puede comprobarse con una pantalla lleva **[app]**. Se prueba en la integración (S13); hasta entonces el control de trazabilidad lo cuenta aparte, como pendiente.

El [ADR 0011](../docs/decisiones/0011-especificaciones-y-trazabilidad.md) explica el control de CI que lo hace cumplir. El resultado está en [trazabilidad](../docs/trazabilidad.md) y los archivos de cada capacidad, en [rutas](rutas.md).
