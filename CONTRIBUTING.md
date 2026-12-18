# Contribuir a Qapaq Qhawak

Para cambiar una comprobación, localiza primero el requisito FN o NFN y su criterio de aceptación. En la descripción del cambio indica qué observará la persona que usa la aplicación, qué versiones de Android lo permiten y cómo reproducir el resultado. [Requisitos y aceptación](docs/requisitos.md)

## Cambios en el catálogo

Documenta la fuente del identificador de paquete concreto, por ejemplo la ficha de la tienda o el repositorio del editor. Añade una prueba de coincidencia exacta y otra con un identificador parecido. [Clasificador](native/src/lib.rs)

Si el cambio incorpora una marca nueva, declárala con el mismo nombre y valor en `lib.rs` y en `object Marca` de `Reglas.kt`. Usa la siguiente potencia de dos libre, amplía la prueba de bits disjuntos y la prueba instrumentada del lote, y escribe la regla con su prueba JVM. [Contrato de marcas](docs/adr/0005-contrato-de-marcas.md) · [Reglas](app/src/main/java/pe/qapaq/qhawak/Reglas.kt)

## Cambios en una regla

La decisión sobre qué estado, texto y destino corresponde a una lectura va en `Reglas.kt`, como función sin llamadas a Android en tiempo de ejecución. La lectura va en el inspector. Añade una prueba JVM cuyo nombre empiece por el requisito, por ejemplo `fn06_`. [Separación de reglas y lecturas](docs/adr/0003-reglas-en-la-jvm.md) · [Inspector](app/src/main/java/pe/qapaq/qhawak/Inspector.kt)

## Verificar un cambio

| Ámbito | Evidencia que conviene adjuntar |
| --- | --- |
| Clasificación Rust | Resultado de `cargo fmt --check`, `cargo clippy` y `cargo test --locked --manifest-path native/Cargo.toml`. Si el cambio afecta al coste de clasificación, incluye el equipo, compilador y tiempos del benchmark. [Guía del motor](docs/motor.md) |
| Reglas y formato del lote | Resultado de `:app:testDebugUnitTest` y nombre de las pruebas JVM añadidas o cambiadas, con su requisito. [Plan de pruebas](docs/pruebas.md) |
| Manifiesto, recursos o uso del SDK | Resultado de `:app:lintDebug`. Una supresión nueva va en `app/lint.xml` con un comentario que cite el requisito o ADR que la justifica. [Verificación por capas](docs/adr/0004-verificacion-por-capas.md) |
| Consultas Android, interfaz o JNI | Resultado de `:app:connectedDebugAndroidTest`, nivel de API y caso de la matriz manual que corresponde al cambio. Describe cualquier comprobación pendiente. [Plan de pruebas](docs/pruebas.md) |
| Permisos o límites entre componentes | Efecto sobre los datos observados y las rutas de Ajustes. Actualiza la decisión técnica y el diagrama que expliquen ese comportamiento, o escribe un ADR nuevo. [Arquitectura](docs/arquitectura.md) · [Índice de ADR](docs/adr/README.md) |

En capturas e informes de prueba utiliza un perfil de prueba o identificadores ficticios. Al describir un resultado observado en un teléfono, incluye modelo, versión de Android y revisión Git para que otra persona pueda contrastarlo.
