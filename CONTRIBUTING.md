# Contribuir a Qapaq Qhawak

Para cambiar una comprobación, localiza primero el requisito FN o NFN y su criterio de aceptación. En la descripción del cambio indica qué observará la persona que usa la aplicación, qué versiones de Android lo permiten y cómo reproducir el resultado. [Requisitos y aceptación](docs/requisitos.md)

## Cambios en el catálogo

Documenta la fuente del identificador de paquete concreto, por ejemplo la ficha de la tienda o el repositorio del editor. Añade una prueba de coincidencia exacta y otra con un identificador parecido. Si el cambio incorpora una marca nueva, actualiza también su interpretación en el puente y en el inspector. [Clasificador](nucleo/crates/dominio/src/catalogo.rs) · [Puente UniFFI](nucleo/crates/puente-ffi/src/lib.rs) · [Recolector](android/adaptadores/sistema-android/src/main/java/pe/qapaq/qhawak/adaptadores/sistema/RecolectorObservacion.kt)

## Verificar un cambio

| Ámbito | Evidencia que conviene adjuntar |
| --- | --- |
| Clasificación Rust | Resultado de `cargo test --locked --manifest-path nucleo/Cargo.toml`. Si el cambio afecta al coste de clasificación, incluye el equipo, compilador y tiempos del benchmark. [Guía del motor](docs/motor.md) |
| Consultas Android, interfaz o puente UniFFI | Resultado de `:android:app:connectedPersonalDebugAndroidTest`, nivel de API y caso de la matriz manual que corresponde al cambio. Describe cualquier comprobación pendiente. [Plan de pruebas](docs/pruebas.md) |
| Permisos o límites entre componentes | Efecto sobre los datos observados y las rutas de Ajustes. Actualiza la decisión técnica y el diagrama que expliquen ese comportamiento. [Arquitectura](docs/arquitectura/contexto-y-contenedores.md) |

En capturas e informes de prueba utiliza un perfil de prueba o identificadores ficticios. Al describir un resultado observado en un teléfono, incluye modelo, versión de Android y revisión Git para que otra persona pueda contrastarlo.
