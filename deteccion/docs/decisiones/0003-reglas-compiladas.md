# 0003 · Reglas en YAML y paquete compilado en JSON canónico

**Estado** Aceptada para la fase A.

## Decisión

Las reglas se escriben en YAML y se compilan antes de distribuirlas. El teléfono solo lee el paquete compilado.

- **JSON canónico.** Reglas ordenadas por identificador, campos en orden fijo, sin espacios. Cada conjunto tiene una única representación. El lector vuelve a escribir lo leído y rechaza cualquier diferencia, lo que facilitará firmarlo en la fase E.
- **Validación repetida.** El teléfono aplica todas las validaciones y límites otra vez.
- **Versiones separadas.** `formato` describe la estructura, `version` el conjunto y cada regla tiene la suya.
- **Las pruebas no se distribuyen.** Se ejecutan al compilar.
- **Señales desconocidas.** Rechazan el paquete completo: es preferible conservar el anterior que aplicar reglas a medias.

El paquete todavía no está firmado. La firma, el vencimiento y el bloqueo de versiones anteriores son de la fase E.

## Lector de YAML

`serde-saphyr`, en Rust puro, con límites de recursos y rechazo de claves repetidas por defecto. Queda tras la función `compilador` y el CI comprueba que no entra en el árbol de dependencias del teléfono. `serde_yaml_ng` y `serde_norway` no publican versiones desde 2024. Se fija la 3.1.0 porque la 3.2.0 salió un día antes de esta decisión.

## Alternativas descartadas

- **Formato binario.** Menor y más rápido, pero más difícil de revisar. Con 500 reglas, leer y validar el JSON tarda milisegundos en el equipo de medición. [Mediciones](../rendimiento.md)
- **Leer YAML en el teléfono.** Añade un analizador complejo frente a datos descargados.
- **Generar código Rust.** Impediría actualizar reglas sin una versión nueva de la app.
