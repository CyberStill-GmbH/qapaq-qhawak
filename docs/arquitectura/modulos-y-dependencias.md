# Módulos y dependencias

Mapa de los módulos que el código declara hoy. La estructura objetivo del prompt maestro incluye más carpetas; las que no tienen contenido no están creadas.

`settings.gradle.kts` incluye estos proyectos Android:

- `:android:app`
- `:android:core:diseno`
- `:android:core:navegacion`
- `:android:core:puente-nucleo`
- `:android:core:pruebas`
- `:android:adaptadores:sistema-android`
- `:android:adaptadores:almacenamiento`
- `:android:funcionalidades:inicio`
- `:android:funcionalidades:hallazgos`
- `:android:funcionalidades:accesos`
- `:android:funcionalidades:ajustes`
- `:android:funcionalidades:avisos`
- `:android:funcionalidades:bienvenida`

El workspace de Cargo (`nucleo/Cargo.toml`) incluye `dominio`, `aplicacion` y `puente-ffi`.

## Grafo Gradle y Cargo

```mermaid
flowchart TB
    app["android/app"]
    diseno["core/diseno"]
    nav["core/navegacion"]
    puente["core/puente-nucleo"]
    pruebas["core/pruebas"]
    sistema["adaptadores/sistema-android"]
    disco["adaptadores/almacenamiento"]
    inicio["funcionalidades/inicio"]
    hallazgos["funcionalidades/hallazgos"]
    accesos["funcionalidades/accesos"]
    ajustes["funcionalidades/ajustes"]
    ffi["nucleo/crates/puente-ffi"]
    aplicacion["nucleo/crates/aplicacion"]
    dominio["nucleo/crates/dominio"]

    app --> diseno
    app --> nav
    app --> puente
    app --> sistema
    app --> disco
    app --> inicio
    app --> hallazgos
    app --> accesos
    app --> ajustes
    app -.->|"solo debug"| pruebas

    inicio --> diseno
    inicio --> nav
    inicio --> puente
    hallazgos --> diseno
    hallazgos --> nav
    accesos --> diseno
    accesos --> nav
    ajustes --> diseno
    ajustes --> nav

    sistema --> puente
    disco --> puente
    pruebas --> puente

    puente --> ffi
    ffi --> aplicacion
    ffi --> dominio
    aplicacion --> dominio
```

Ninguna funcionalidad depende de otra funcionalidad ni de un adaptador. Solo `android/app` conoce adaptadores, funcionalidades y el puente a la vez (`android/app/build.gradle.kts`, `android/app/src/main/java/pe/qapaq/qhawak/MainActivity.kt`, `android/app/src/main/java/pe/qapaq/qhawak/InicioFactory.kt`).

## Responsabilidad de cada módulo

| Módulo | Ruta | Qué contiene |
| --- | --- | --- |
| `app` | `android/app/` | `MainActivity`, `InicioFactory`, manifiestos, variantes, icono `ic_qhawak.xml`, reglas de copia. |
| `core/diseno` | `android/core/diseno/` | Tokens, tema, componentes, `IconoLinea`, `PantallaProvisional`, Outfit, logo de Financiera Qapaq, vistas previas y capturas Paparazzi. |
| `core/navegacion` | `android/core/navegacion/` | Constantes `Rutas` de las cuatro pestañas y `provisional/{titulo}`. `MainActivity` registra esa ruta. |
| `core/puente-nucleo` | `android/core/puente-nucleo/` | `PuenteNucleo`, modelos Kotlin, generación UniFFI y compilación de `libqhawak.so`. |
| `core/pruebas` | `android/core/pruebas/` | `ObservacionFalsa` con una constante de paquete. Entra solo como `debugImplementation` de `app`. |
| `sistema-android` | `android/adaptadores/sistema-android/` | Recolección de la observación y funciones para abrir Ajustes. Las pantallas actuales no llaman a esas funciones de Ajustes. |
| `almacenamiento` | `android/adaptadores/almacenamiento/` | DataStore de revisión y preferencia `bienvenida_vista`. |
| `inicio` | `android/funcionalidades/inicio/` | `InicioPantalla`, `InicioViewModel`, `InicioEstado`, `FechaRevision` y `strings.xml`. Pruebas unitarias, Paparazzi e instrumentada de P05. |
| `hallazgos` | `android/funcionalidades/hallazgos/` | P06, P09 y P10: lista, detalle y guía. |
| `accesos` | `android/funcionalidades/accesos/` | `AccesosProvisionalPantalla`. |
| `ajustes` | `android/funcionalidades/ajustes/` | `AjustesProvisionalPantalla`. |
| `dominio` | `nucleo/crates/dominio/` | Observación, hallazgos, resumen, catálogo, validación y sanitizado. Sin dependencias del proyecto. |
| `aplicacion` | `nucleo/crates/aplicacion/` | Casos de uso y traits `RepositorioHallazgos`, `Reloj` y `MotorDeteccion`. Depende solo de `dominio`. |
| `puente-ffi` | `nucleo/crates/puente-ffi/` | Exportación UniFFI. Guarda la revisión en un `Mutex` de memoria. También exporta `clasificar_paquete`. |

## Módulos del prompt maestro que aún no existen

Estas carpetas de la sección 4 no están en `settings.gradle.kts` ni en el árbol:

- `funcionalidades/sesion`, `organizacion`
- `adaptadores/identidad`, `organizacion-remota`, `vigilancia`

## Puertos y casos de uso

El prompt pide siete puertos y doce casos de uso. El código de la fase 2 cubre una parte.

### Puertos en Rust

| Puerto pedido | Estado en el código |
| --- | --- |
| `RepositorioHallazgos` | Trait en `nucleo/crates/aplicacion/src/lib.rs`. Lo implementa `RepoMemoria` dentro de `nucleo/crates/puente-ffi/src/lib.rs`. |
| `Reloj` | Trait en el mismo crate de aplicación. `RelojSistema` vive en `puente-ffi`. `ejecutar_revision` lee el reloj y descarta el valor; usa `observacion.instante_epoch_ms`. |
| `MotorDeteccion` | Trait en `nucleo/crates/aplicacion/src/motor.rs`. `MotorDeteccionActual` delega en `dominio::evaluar`. `ejecutar_revision` usa esa implementación. Ver [ADR 0012](decisiones/0012-puerto-motor-deteccion.md). |
| `InventarioApps` | No hay trait. `RecolectorObservacion` consulta `PackageManager` y entrega `AppPuente`. |
| `EstadoPermisos` | No hay trait. El recolector lee accesibilidad, administradores y depuración. |
| `RepositorioPreferencias` | No hay trait. `PreferenciasLocales` guarda `bienvenida_vista`, la vigilancia y, en gestionada, la versión y la fecha del aviso de P03. |
| `ProveedorIdentidad` | No existe. |
| `CanalOrganizacion` | No existe. |

Los adaptadores Kotlin no implementan traits de Rust. Producen o persisten modelos de `core/puente-nucleo` (`ObservacionPuente`, `ResumenPuente`, `HallazgoPuente`).

### Casos de uso

| Caso de uso | Estado |
| --- | --- |
| `EjecutarRevision` | `aplicacion::ejecutar_revision`, exportado como `ejecutar_revision_ffi`. Lo llama Inicio. |
| `ObtenerResumen` | `aplicacion::obtener_resumen`, exportado como `obtener_resumen_ffi`. Lo llama la prueba instrumentada. Inicio lee DataStore. El resumen incluye `apps_con_accesos_sensibles` y `categorias_accesos_comprobadas`. |
| `ListarHallazgos` | `aplicacion::listar_hallazgos`, exportado como `listar_hallazgos_ffi`. Inicio lo usa para persistir; la pestaña Hallazgos no lo muestra. |
| `ObtenerDetalle`, `ReconocerHallazgo`, `VolverAComprobar`, `ListarAccesosPorCategoria`, `CambiarVigilancia`, `IniciarSesion`, `VincularOrganizacion`, `DesvincularOrganizacion`, `ObtenerEstadoVinculacion` | No están en `aplicacion`. |

## Qué evalúa el dominio en una revisión

`EjecutarRevision` llama a `MotorDeteccionActual`, que delega en `dominio::evaluar` (`nucleo/crates/dominio/src/lib.rs`). Esa función produce hallazgos de:

1. Depuración USB e inalámbrica.
2. Servicios de accesibilidad activos.
3. Administradores del dispositivo.
4. Paquetes del catálogo de control remoto (`nucleo/crates/dominio/src/catalogo.rs`).
5. Origen de apps de usuario. Qhawak no se marca si coinciden paquete y certificado SHA-256.

`Hallazgo::nuevo` deja `abre_alerta_espia` en `false` (`nucleo/crates/dominio/src/hallazgo.rs`). El control remoto queda en `PorRevisar` y no abre P11; hay una prueba de dominio que lo afirma.

`construir_resumen` cuenta por revisar, urgentes (por revisar y gravedad alta), reconocidos, informativos y no comprobables. Marca `incompleta` si hay no comprobables (`nucleo/crates/dominio/src/resumen.rs`). También calcula `apps_con_accesos_sensibles`: paquetes únicos con hallazgo de tipo acceso que no está en estado correcto. Informa `categorias_accesos_comprobadas`: hoy `accesibilidad` y `administracion`. FN-11 y las demás categorías de P07 siguen pendientes.

## Variantes

Definidas en `android/app/build.gradle.kts`:

| Variante | `applicationId` | Manifiesto extra | Interfaz |
| --- | --- | --- | --- |
| `personal` | `pe.qapaq.qhawak.personal` | Sin `INTERNET` | Mismo grafo de cuatro pestañas. |
| `gestionada` | `pe.qapaq.qhawak.gestionada` | `INTERNET` | En debug, Inicio muestra el texto «Desarrollo». |
| `gestionadaRelease` | — | — | `enable = false` hasta tener tenant, vinculación y adaptadores reales. |

Las pantallas «solo gestionada» del prompt (P03, P04, P12, P13) no están en el grafo de ninguna variante.

## Inyección

`MainActivity` construye `RecolectorObservacion` y `RepositorioRevisionLocal` y se los pasa a `InicioFactory`. No hay contenedor de inyección. `InicioViewModel` recibe lambdas y llama a `PuenteNucleo` de forma directa.
