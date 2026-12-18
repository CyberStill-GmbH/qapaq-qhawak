# Contribuir a Qapaq Qhawak

Para cambiar una comprobación, localiza primero el requisito FN o NFN y su criterio de aceptación. En la descripción del cambio indica qué observará la persona que usa la aplicación, qué versiones de Android lo permiten y cómo reproducir el resultado. [Requisitos y aceptación](docs/requisitos.md)

## Cambios en el catálogo

El catálogo se declara una sola vez en la macro `catalogo!` de [catalogo.rs](native/src/catalogo.rs). Cada entrada lleva el identificador, la marca, el nombre del producto y una fuente pública `https://` del identificador concreto, por ejemplo la ficha de Google Play o el `applicationId` del repositorio del editor. Para Google Play la URL termina en `?id=` seguido del paquete.

Coloca la entrada en su posición por orden de bytes. Añade el paquete a la prueba de su marca en [lib.rs](native/src/lib.rs) y, si aporta un caso nuevo, un identificador parecido a la prueba de coincidencia completa. `cargo test` comprueba orden, unicidad, gramática, fuente y que la búsqueda coincide con la tabla. Añade también la fila a la tabla del catálogo y explica en el cambio por qué el paquete cumple el criterio de inclusión: debe permitir controlar o asistir este teléfono. [Catálogo](docs/motor.md#catálogo) · [ADR 0007](docs/adr/0007-endurecimiento-del-motor.md)

Si el cambio incorpora una marca nueva, declárala con el mismo nombre y valor en `lib.rs` y en `object Marca` de `Reglas.kt`, y añádela a `Marca.CONOCIDAS`. Usa la siguiente potencia de dos libre, amplía la prueba de bits disjuntos y la prueba instrumentada del lote, y escribe la regla con su prueba JVM. [Contrato de marcas](docs/adr/0005-contrato-de-marcas.md) · [Reglas](app/src/main/java/pe/qapaq/qhawak/Reglas.kt)

## Cambios en una regla

La decisión sobre qué estado, texto y destino corresponde a una lectura va en `Reglas.kt`, como función sin llamadas a Android en tiempo de ejecución. La lectura va en el inspector. Añade una prueba JVM cuyo nombre empiece por el requisito, por ejemplo `fn06_`. [Separación de reglas y lecturas](docs/adr/0003-reglas-en-la-jvm.md) · [Inspector](app/src/main/java/pe/qapaq/qhawak/Inspector.kt)

## Verificar un cambio

| Ámbito | Evidencia que conviene adjuntar |
| --- | --- |
| Clasificación Rust | Resultado de `cargo fmt --check`, `cargo clippy` en el anfitrión y para `aarch64-linux-android`, y `cargo test --locked --manifest-path native/Cargo.toml`, con la cadena de `rust-toolchain.toml`. Un cambio en la frontera JNI conserva `proteger` y `panic = "unwind"`. Si el cambio afecta al coste de clasificación, incluye el equipo, compilador y tiempos del benchmark. [Guía del motor](docs/motor.md) |
| Reglas y formato del lote | Resultado de `:app:testDebugUnitTest` y nombre de las pruebas JVM añadidas o cambiadas, con su requisito. [Plan de pruebas](docs/pruebas.md) |
| Manifiesto, recursos o uso del SDK | Resultado de `:app:lintDebug`. Una supresión nueva va en `app/lint.xml` con un comentario que cite el requisito o ADR que la justifica. [Verificación por capas](docs/adr/0004-verificacion-por-capas.md) |
| Consultas Android, interfaz o JNI | Resultado de `:app:connectedDebugAndroidTest`, nivel de API y caso de la matriz manual que corresponde al cambio. Describe cualquier comprobación pendiente. [Plan de pruebas](docs/pruebas.md) |
| Permisos o límites entre componentes | Efecto sobre los datos observados y las rutas de Ajustes. Actualiza la decisión técnica y el diagrama que expliquen ese comportamiento, o escribe un ADR nuevo. [Arquitectura](docs/arquitectura.md) · [Índice de ADR](docs/adr/README.md) |

En capturas e informes de prueba utiliza un perfil de prueba o identificadores ficticios. Al describir un resultado observado en un teléfono, incluye modelo, versión de Android y revisión Git para que otra persona pueda contrastarlo.
