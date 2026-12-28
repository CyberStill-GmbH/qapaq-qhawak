# Puente Kotlin–Rust

El único módulo Kotlin que importa UniFFI es `android/core/puente-nucleo`. El crate `puente-ffi` expone funciones y traduce modelos; las reglas viven en `dominio` y `aplicacion`. Decisión: [ADR 0010](decisiones/0010-uniffi.md).

## Piezas

| Pieza | Ruta |
| --- | --- |
| API Kotlin | `android/core/puente-nucleo/src/main/java/pe/qapaq/qhawak/core/puente/PuenteNucleo.kt` |
| Modelos Kotlin | `android/core/puente-nucleo/src/main/java/pe/qapaq/qhawak/core/puente/ModelosPuente.kt` |
| Compilación y bindings | `android/core/puente-nucleo/motor.gradle.kts` |
| Exportación Rust | `nucleo/crates/puente-ffi/src/lib.rs` |
| Conversión FFI | `nucleo/crates/puente-ffi/src/conversion.rs` |
| Paquete UniFFI | `nucleo/crates/puente-ffi/uniffi.toml` → `uniffi.qhawak`, `cdylib` `qhawak` |
| Casos de uso | `nucleo/crates/aplicacion/src/lib.rs` |
| Motor de detección | `nucleo/crates/aplicacion/src/motor.rs` |

Gradle ejecuta `cargo ndk` para las cuatro ABI, alinea páginas a 16 KB y genera bindings Kotlin desde la biblioteca anfitrión `target/release/libqhawak.so`. Los fuentes generados van a `android/core/puente-nucleo/build/generated/uniffi` y las `.so` a `generated/rustJni`. R8 conserva `com.sun.jna` y `uniffi.qhawak` (`android/core/puente-nucleo/consumer-rules.pro`, `android/app/proguard-rules.pro`).

## Funciones exportadas

```mermaid
flowchart LR
    subgraph kotlin["Kotlin · PuenteNucleo"]
        er["ejecutarRevision"]
        ors["obtenerResumen"]
        lh["listarHallazgos"]
    end
    subgraph rust["Rust · puente-ffi"]
        erf["ejecutar_revision_ffi"]
        orf["obtener_resumen_ffi"]
        lhf["listar_hallazgos_ffi"]
        cp["clasificar_paquete"]
        repo["RepoMemoria en Mutex"]
    end
    er --> erf --> repo
    ors --> orf --> repo
    lh --> lhf --> repo
```

| Función UniFFI | Entrada | Salida | Quién la usa en la app |
| --- | --- | --- | --- |
| `ejecutar_revision_ffi` | `ObservacionFfi` | `ResumenFfi` o `ErrorPuente` | `InicioViewModel.revisar` |
| `obtener_resumen_ffi` | — | `ResumenFfi` o error `SinRevision` | Prueba instrumentada. Inicio no la llama. |
| `listar_hallazgos_ffi` | — | lista de `HallazgoFfi` o error | `InicioViewModel` para guardar en DataStore |
| `clasificar_paquete` | `String` | `u8` | Nadie en la interfaz. Conserva el clasificador de catálogo. |

`PuenteNucleo` envuelve las tres primeras en `suspend` y `Dispatchers.Default`.

`ejecutar_revision_ffi` llama a `aplicacion::ejecutar_revision`, que usa `MotorDeteccionActual`. Esa implementación delega en `dominio::evaluar`. El puente no elige reglas.

## Modelos que cruzan el puente

**Observación** (`ObservacionPuente` / `ObservacionFfi`): instante, paquete propio, certificado SHA-256 propio, apps, servicios de accesibilidad, administradores, lecturas de depuración USB e inalámbrica, nivel de API.

**App**: paquete, etiqueta, si es de sistema, instalador opcional, certificado opcional.

**Lectura**: `ACTIVADA`, `DESACTIVADA`, `NO_COMPROBABLE`, `NO_APLICA`.

**Resumen** (`ResumenRevision` / `ResumenFfi` / `ResumenPuente`): instante, por revisar, urgentes, reconocidos, informativos, no comprobables, `incompleta`, `apps_con_accesos_sensibles`, `categorias_accesos_comprobadas`.

`construir_resumen` (`nucleo/crates/dominio/src/resumen.rs`) cuenta `apps_con_accesos_sensibles` como paquetes únicos de hallazgos `TipoHallazgo::Acceso` cuyo estado no es `Correcto`. Un mismo paquete con accesibilidad y administración suma 1. Un hallazgo `Correcto` o sin paquete no suma. El comentario del campo dice que no es la suma de categorías.

Hoy el dominio solo emite hallazgos `acceso` para servicios de accesibilidad y administradores del dispositivo (`nucleo/crates/dominio/src/lib.rs`). FN-11 (notificaciones) y las demás categorías de P07 no forman parte de esa cuenta. `categorias_accesos_comprobadas` vale `["accesibilidad", "administracion"]`.

`PuenteNucleo` copia esos campos a `ResumenPuente`. Inicio muestra el número en «Apps con accesos sensibles» y, mientras las categorías no cubran P07, «Conteo parcial».

**Hallazgo**: id, tipo, estado, gravedad, título, detalle, paquete, nombre de app, `abreAlertaEspia`. Tipo, estado y gravedad viajan como texto (`app` / `configuracion` / `acceso`, `por_revisar` / `informativo` / `reconocido` / `correcto` / `no_comprobable`, `alta` / `media` / `informativa`).

## Hilos

```mermaid
sequenceDiagram
    participant Main as Hilo principal
    participant VM as InicioViewModel
    participant Rec as RecolectorObservacion
    participant P as PuenteNucleo
    participant Def as Dispatchers.Default
    participant R as libqhawak
    Main->>VM: revisar()
    VM->>Rec: recolectar()
    Note over Rec: corre en el dispatcher de viewModelScope, que es el principal
    Rec-->>VM: ObservacionPuente
    VM->>P: ejecutarRevision / listarHallazgos
    P->>Def: withContext
    Def->>R: llamada UniFFI
    R-->>Def: resumen o hallazgos
    Def-->>VM: modelos Kotlin
    VM->>Main: actualiza StateFlow
```

El núcleo se llama fuera del hilo principal. `RecolectorObservacion.recolectar` es `suspend` y consulta Android en `Dispatchers.IO` (`android/adaptadores/sistema-android/src/main/java/pe/qapaq/qhawak/adaptadores/sistema/RecolectorObservacion.kt`).

Una revisión a la vez: `enCurso` ignora un segundo toque mientras la corrutina sigue viva. El botón «Revisar ahora» cambia el texto a «Revisando este teléfono…» y queda deshabilitado (`InicioPantalla.kt`, `BotonPrincipal`).

## Errores

`ErrorPuente` es un único variante `Fallo { mensaje }` (`nucleo/crates/puente-ffi/src/lib.rs`). Convierte `ErrorAplicacion` y los fallos de validación de la observación.

Mensajes de dominio (`nucleo/crates/dominio/src/error.rs`):

- identificador de aplicación no usable
- componente de sistema no usable
- certificado de firma no usable
- inventario mayor de 4 000 apps
- hora de revisión no válida (`instante_epoch_ms <= 0`)

Mensajes de aplicación: los de dominio, «No se pudo guardar la revisión en este teléfono.» y «Aún no hay una revisión guardada.»

Si el `Mutex` del repositorio está envenenado, el puente devuelve «El núcleo no pudo bloquear el estado de la revisión.»

En Inicio, la tarjeta de error muestra `error_revision` de `strings.xml`. El `ViewModel` guarda `error.message` y, si es nulo, el mismo texto de respaldo.

El perfil release de Cargo usa `panic = "unwind"` (`nucleo/Cargo.toml`). En código de producción del workspace, `unwrap` y `expect` aparecen solo en pruebas, salvo `unwrap_or` en el reloj del puente y en `sanitizar_etiqueta`.

## Estado en memoria y en disco

```mermaid
flowchart TB
    rev["EjecutarRevision"]
    mem["RepoMemoria en el proceso Rust"]
    ds["DataStore revision_qhawak"]
    inicio["Inicio al abrir"]
    prueba["Prueba instrumentada"]
    rev --> mem
    rev --> ds
    inicio -->|"lee resumen"| ds
    prueba -->|"ObtenerResumen"| mem
```

Tras `ejecutar_revision`, Rust guarda instante y hallazgos en `RepoMemoria`. Kotlin guarda además resumen y hallazgos en DataStore (`android/adaptadores/almacenamiento/src/main/java/pe/qapaq/qhawak/adaptadores/almacenamiento/RevisionTipada.kt`).

Al reiniciar el proceso, DataStore puede devolver el resumen anterior e Inicio lo muestra. El repositorio Rust arranca vacío: `obtener_resumen_ffi` y `listar_hallazgos_ffi` fallan con «Aún no hay una revisión guardada.» hasta una revisión nueva. El arranque no rehidrata el núcleo desde DataStore.

El serializador de DataStore es texto por líneas `R|...` y `H|...`. La cabecera `R|` escribe instante, por revisar, urgentes, reconocidos, informativos, no comprobables, incompleta (`1`/`0`) y `appsConAccesosSensibles`. Un archivo antiguo con ocho campos `R|` reconstruye el conteo de apps a partir de los hallazgos guardados (`tipo == "acceso"` y `estado != "correcto"`). Un archivo en blanco, sin cabecera `R|` o con menos de ocho campos se trata como revisión vacía.

## Validación en la frontera

`ObservacionDispositivo::validar` exige paquetes ASCII de hasta 256 caracteres, huellas hex de 64 caracteres, componentes sin controles y como máximo 4 000 apps. Las etiquetas se sanitizan al construir hallazgos: se quitan controles y marcas bidireccionales, se toma la primera línea, se recorta a 100 caracteres y, si queda vacío, se usa el paquete (`nucleo/crates/dominio/src/texto.rs`).

`RecolectorObservacion` copia la etiqueta que devuelve Android sin pasar por ese sanitizado. El sanitizado ocurre cuando el dominio arma el hallazgo.

Si no puede leer la huella propia, el recolector envía `"0"` repetido 64 veces, que es una huella con formato válido.

## Reloj

`InicioFactory` pasa `System.currentTimeMillis()` como instante de la observación. El dominio rechaza un instante `<= 0`. `RelojSistema` en el puente usa la hora Unix o `0` si el reloj falla; `ejecutar_revision` llama al reloj y no usa ese valor para el resumen.
