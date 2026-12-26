# Decisiones de arquitectura

Los ADR 0003 a 0009 se conservan desde `dotcita/qhawak-backend-ci` (`be2b984`). Solo cambia su estado. Los ADR de UniFFI, persistencia y `MotorDeteccion` son 0010, 0011 y 0012.

| ADR | Decisión | Estado |
| --- | --- | --- |
| [0001](0001-inspeccion-local.md) | Revisión local del perfil de Android | Aceptada. Actualizada en la fase 2. |
| [0002](0002-motor.md) | Clasificación de paquetes en Rust | Superada por el ADR 0010. |
| [0003](0003-reglas-en-la-jvm.md) | Reglas de interpretación separadas de las lecturas | Reemplazado en parte. |
| [0004](0004-verificacion-por-capas.md) | Verificación e integración continua por capas | Reemplazado en parte. |
| [0005](0005-contrato-de-marcas.md) | Contrato de marcas entre Rust y Kotlin | Reemplazado en parte. |
| [0006](0006-interfaz-sin-androidx.md) | Interfaz con vistas del framework, sin AndroidX | Reemplazado en parte. |
| [0007](0007-endurecimiento-del-motor.md) | Endurecimiento del motor nativo | Reemplazado en parte. |
| [0008](0008-nuevas-comprobaciones.md) | Opciones de desarrollador, bloqueo, notificaciones y VPN | Pendiente. |
| [0009](0009-alertas-cobertura-y-reporte.md) | Alertas accionables, cobertura y reporte voluntario | Pendiente. |
| [0010](../arquitectura/decisiones/0010-uniffi.md) | Puente UniFFI | Aceptada para la fase 2. |
| [0011](../arquitectura/decisiones/0011-persistencia-local.md) | Persistencia local y extracción de datos | Aceptada. |
| [0012](../arquitectura/decisiones/0012-puerto-motor-deteccion.md) | Puerto del motor de detección | Aceptada para la fase 2. |
