# ADR 0012 · Puerto del motor de detección

**Estado** Aceptada para la fase 2.

## Contexto

Otro trabajo construye el motor de detección en la rama `claude/motor-deteccion`. Esta rama no debe crear `deteccion/` ni escribir reglas nuevas.

## Decisión

Conservar las comprobaciones actuales (depuración, accesibilidad, administración, catálogo de control remoto y origen). Exponer el puerto `MotorDeteccion` en `nucleo/crates/aplicacion`. La implementación vigente, `MotorDeteccionActual`, delega en esas reglas. `EjecutarRevision` usa ese puerto.

## Consecuencias

Cuando el otro motor esté listo, se conecta implementando `MotorDeteccion` sin cambiar las pantallas. Hasta entonces no hay reglas nuevas ni alerta P11.
