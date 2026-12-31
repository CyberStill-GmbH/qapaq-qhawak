# ADR 0012 · Conectar el motor de detección

**Estado** Propuesta con la integración. La versión publicada no cambia hasta que se apruebe.

## Contexto

El motor de `deteccion/` se hizo aparte, con sus reglas, su recolector y su CI. El de `nucleo/crates/dominio` es provisional: avisa de datos sueltos, como la depuración o un servicio de accesibilidad.

## Decisión

- **Un solo motor en cada compilación.** Desarrollo usa el nuevo. Publicación usa el anterior. Lo elige `MotorDeEstaCompilacion.kt`, y sus hallazgos nunca se mezclan.
- **Los crates no se mueven.** Siguen en `deteccion/nucleo-rust` y `puente-ffi` depende de ellos por ruta. El recolector entra en la app como `:deteccion:nucleo` y `:deteccion:android`.
- **Las reglas van dentro de la biblioteca.** El paquete incluido se genera desde `deteccion/`, y el CI comprueba que es idéntico. Sin clave de producción no se aceptan otros.
- **El consejo viaja con el hallazgo.** Lo decide el motor y se guarda con él. Las pantallas no cambian.
- **P11 se abre solo con un hallazgo confirmado `software_espia`.**

## Consecuencias

- El motor guarda en el teléfono una línea base y los casos de respuesta, en `noBackupFilesDir`. Amplía el ADR 0011.
- Compilar exige Rust 1.89 o posterior. Reemplaza en eso al ADR 0007.
- Antes de cambiar la versión publicada hay que decidir la [equivalencia](../../../deteccion/docs/integracion.md#equivalencia): el motor nuevo no avisa de datos sueltos.
- Para volver atrás en desarrollo basta el interruptor.
