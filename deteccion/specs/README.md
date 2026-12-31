# Especificaciones

**En breve.** Cada capacidad nueva se especifica aquí antes de programarla. Un requisito tiene un identificador que no cambia y al menos una prueba que lo cita. Todas las de esta tabla están implementadas. Qué usa ya la app de desarrollo está en [integración](../docs/integracion.md#qué-está-conectado); la publicada sigue con el motor anterior. Lo que falta de cada una está en su `tareas.md`.

| Capacidad | Pregunta que responde | Estado |
| --- | --- | --- |
| [S01 · Análisis del APK](S01-analisis-apk/spec.md) | ¿Qué hay dentro de la app, y esconde algo? | Implementada, sin conectar |
| [S02 · Perfil de capacidades](S02-perfil-de-capacidades/spec.md) | ¿Qué puede hacer la app en este teléfono? | Conectada en desarrollo |
| [S03 · Grafo de evidencias](S03-grafo-de-evidencias/spec.md) | ¿Cómo se relaciona lo encontrado, y cómo se sabe? | Se calcula en desarrollo, sin pantalla |
| [S04 · Cadenas de ataque](S04-cadenas-de-ataque/spec.md) | ¿Qué pasó, contado como una sola historia? | Implementada y experimental, sin pantalla |
| [S05 · Suplantación](S05-suplantacion/spec.md) | ¿Imita a la app de una entidad conocida? | Implementada y **apagada**: falta la lista aprobada |
| [S06 · Familias](S06-familias/spec.md) | ¿Con qué familia conocida es compatible? | Fichas para el equipo. No llegan al teléfono |
| [S07 · Resistencia a la evasión](S07-resistencia-a-la-evasion/spec.md) | ¿Cómo se burla cada regla, y qué puede interferir con Qhawak? | Implementada, sin conectar |
| [S08 · Estado del dispositivo](S08-estado-del-dispositivo/spec.md) | ¿Cómo está el teléfono? | Conectada en desarrollo |
| [S09 · Revisión inteligente](S09-revision-inteligente/spec.md) | ¿Qué se mira primero, y qué no hace falta repetir? | Implementada, sin conectar |
| [S10 · Remediación](S10-remediacion/spec.md) | ¿Qué hace la persona, paso a paso? | Llega hasta Kotlin. Faltan pantallas y textos aprobados |
| [S11 · Comprobación posterior](S11-comprobacion-posterior/spec.md) | ¿Se fue de verdad, y dejó algo? | Llega hasta Kotlin, sin pantalla |
| [S12 · Informe para el SOC](S12-informe-para-el-soc/spec.md) | ¿Qué se comparte con Seguridad? | Implementada, sin conectar. Falta el canal |
| [S13 · Integración](S13-integracion/spec.md) | ¿Cómo llega todo esto a la app? | Conectada en desarrollo. La versión publicada no cambia |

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
- Un requisito que solo puede comprobarse con una pantalla lleva **[app]**. Se prueba en la integración (S13); hasta entonces el control de trazabilidad lo cuenta aparte, como pendiente.

El [ADR 0011](../docs/decisiones/0011-especificaciones-y-trazabilidad.md) explica el control de CI que lo hace cumplir. El resultado está en [trazabilidad](../docs/trazabilidad.md) y los archivos de cada capacidad, en [rutas](rutas.md).
