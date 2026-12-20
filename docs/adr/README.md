# Decisiones de arquitectura

Cada ADR registra una decisión, su contexto, las alternativas descartadas y sus consecuencias. Una decisión aceptada no se edita para cambiar su sentido. Si deja de valer, se escribe un ADR nuevo que la sustituye y se cambia el estado de la anterior a «Sustituida por ADR 000N».

| ADR | Decisión | Estado |
| --- | --- | --- |
| [0001](0001-inspeccion-local.md) | Revisión local del perfil de Android | Aceptada para la versión 0.1.0 |
| [0002](0002-motor.md) | Clasificación de paquetes en Rust | Aceptada |
| [0003](0003-reglas-en-la-jvm.md) | Reglas de interpretación separadas de las lecturas de Android | Aceptada |
| [0004](0004-verificacion-por-capas.md) | Verificación e integración continua por capas | Aceptada |
| [0005](0005-contrato-de-marcas.md) | Contrato de marcas entre Rust y Kotlin | Aceptada |
| [0006](0006-interfaz-sin-androidx.md) | Interfaz con vistas del framework, sin AndroidX en ejecución | Aceptada |
| [0007](0007-endurecimiento-del-motor.md) | Endurecimiento del motor nativo | Aceptada |
| [0008](0008-nuevas-comprobaciones.md) | Opciones de desarrollador, bloqueo de pantalla, acceso a notificaciones y VPN | Aceptada |
| [0009](0009-alertas-cobertura-y-reporte.md) | Alertas accionables, cobertura y reporte voluntario | Aceptada |

Para una decisión nueva, copia la estructura de un ADR existente: título con número, estado, contexto, decisión, opciones consideradas y consecuencias. Si la decisión se apoya en fuentes externas, añade una sección de referencias que diga qué se tomó de cada una. Enlaza el código y los documentos afectados con rutas relativas. [Guía de contribución](../../CONTRIBUTING.md)
