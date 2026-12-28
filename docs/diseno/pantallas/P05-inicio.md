# P05 · Inicio

Ficha del código actual de la pestaña Inicio. Describe lo que la pantalla hace. Las diferencias con `docs/diseno/PROMPT_MAESTRO.md` y con la imagen de referencia están en [desviaciones.md](../desviaciones.md).

## Propósito y tarea del usuario

La persona abre Qapaq Qhawak y llega a Inicio. Ahí ve si ya hubo una revisión en este teléfono, el recuento de hallazgos urgentes, la fecha de la última revisión y tres métricas. Puede pulsar «Revisar ahora» para recolectar el perfil actual, evaluar en el núcleo y guardar el resultado. También puede abrir destinos desde la campana, la tarjeta urgente y las métricas.

Inicio no afirma que el teléfono sea seguro. El texto de «Sin hallazgos urgentes» añade «Según lo que se pudo revisar.» El de revisión incompleta dice que el resultado «no es un cero ni un teléfono seguro.»

## Captura y referencia

| Recurso | Ruta |
| --- | --- |
| Imagen de la ficha | `docs/diseno/referencia/pantallas/05-inicio.png` |
| Tablero | `docs/diseno/referencia/tablero-completo.png` |
| Capturas Paparazzi 360 × 640 | `android/funcionalidades/inicio/src/test/snapshots/images/pe.qapaq.qhawak.funcionalidades.inicio_InicioCapturaTest_*360_*.png` |
| Capturas 412 × 915 | `…_InicioCapturaTest_*412_*.png` |
| Capturas con fuente 200 % | `…_InicioCapturaTest_*200_*.png` |

La imagen de referencia muestra un encabezado con escudo, campana con punto, tarjeta urgente, última revisión, tres métricas, «Revisar ahora» y barra con iconos. Las capturas Paparazzi muestran el encabezado con un escudo de línea en `primario`, el logo de Financiera Qapaq debajo, campana sin punto, las tarjetas y métricas del estado, el botón sin icono y la barra con icono y etiqueta. Esas capturas no se comparan píxel a píxel con `05-inicio.png`: Paparazzi las contrasta con los PNG guardados en `snapshots/images`.

Estados capturados: nunca revisado, revisando, urgente, sin urgentes, incompleta y error. El estado urgente de las capturas usa 1 urgente, 1 por revisar, 7 apps y 0 reconocidos, escritos en `InicioCapturaTest.kt`. Esos números son datos de prueba, no un recuento del teléfono.

## Anatomía y componentes

Orden vertical en `InicioPantalla` (`android/funcionalidades/inicio/src/main/java/pe/qapaq/qhawak/funcionalidades/inicio/InicioPantalla.kt`):

1. Encabezado: `IconoLinea` con `IconoQhawak.Escudo` en `primario`, «Qapaq Qhawak», «Bank Plus · Financiera Qapaq» y campana. En `gestionada` debug, `AvisoDesarrollo` añade «Desarrollo». El texto vive solo en el source set `debug`.
2. `LogoFinancieraDecorativo` a 26 dp de alto (`MedidaQhawak.logoFinancieraAlto`), `contentDescription = null`.
3. Cuerpo de estado: tarjeta de error, de nunca revisado, de revisión en curso, urgente, incompleta y/o sin urgentes, y la tarjeta «Última revisión» cuando hay resumen.
4. Tres `TarjetaMetrica`.
5. `BotonPrincipal` «Revisar ahora» o «Revisando este teléfono…».

La barra inferior no forma parte de `InicioPantalla`. La pinta `MainActivity` con `BarraNavegacion` mientras la ruta es una de las cuatro pestañas.

| Pieza | Componente o código | Textos |
| --- | --- | --- |
| Marca | `Text` con `titleMedium` y `bodyMedium` | `marca_qhawak`, `marca_subtitulo` en `android/funcionalidades/inicio/src/main/res/values/strings.xml` |
| Campana | `Box` 48 dp, `IconoQhawak.Campana`, descendientes fusionados | `contentDescription` = «Avisos» |
| Logo de Financiera | PNG `logo_financiera_qapaq.png` | Decorativo |
| Estado | `TarjetaEstado` con tono urgente, neutra o correcta; descendientes fusionados | Lectura: gravedad, título, detalle y, si se puede pulsar, «Abrir» |
| Última revisión | `TarjetaEstado` neutra e `IconoQhawak.Reloj` | `ultima_revision` y `formatearUltimaRevision` |
| Métricas | `TarjetaMetrica` | `apps_accesos`, `por_revisar`, `reconocidos`; valor o `no_comprobable`; apps añade `conteo_parcial` |
| Acción | `BotonPrincipal` | `revisar_ahora` / `revisando` |
| Pestañas | `BarraNavegacion` | Icono y etiqueta; la activa va en negrita, con subrayado y «Seleccionada» |

Colores de las métricas en `InicioPantalla`: apps y reconocidos en `primario`; por revisar en `advertencia`. El número usa `headlineSmall` (22 sp) cuando el valor son solo dígitos. «No comprobable» usa `bodyMedium`.

Si `LocalConfiguration.fontScale >= 1.5`, las métricas pasan de `Row` a `Column`. Por debajo de ese umbral van en fila con `weight(1f)`, `IntrinsicSize.Min` y `fillMaxHeight`, así que las tres tarjetas quedan a la misma altura. El texto de la etiqueta envuelve y no se recorta.

La fecha sale de `FechaRevision.kt`: hora `HH:mm`, día `d MMM yyyy`, prefijo «Hoy, » o «Ayer, » según la zona del teléfono. Esos prefijos salen de `fecha_hoy` y `fecha_ayer` en `strings.xml`.

## Diagrama de estados

`InicioEstado.presentacion()` en `InicioEstado.kt` elige una etiqueta. La pantalla puede pintar más de una tarjeta a la vez: el error se muestra encima del último resumen, y una revisión incompleta con urgentes muestra las dos tarjetas.

```mermaid
stateDiagram-v2
    [*] --> NuncaRevisado: sin resumen en DataStore
    NuncaRevisado --> Revisando: Revisar ahora
    Revisando --> Urgente: resumen con urgentes y revisión completa
    Revisando --> SinUrgentes: cero urgentes y revisión completa
    Revisando --> Incompleta: resumen.incompleta
    Revisando --> Error: falla recolección, núcleo o guardado
    Urgente --> Revisando: Revisar ahora
    SinUrgentes --> Revisando: Revisar ahora
    Incompleta --> Revisando: Revisar ahora
    Error --> Revisando: Revisar ahora o pulsar la tarjeta de error
    Urgente --> Error: falla una revisión posterior
    SinUrgentes --> Error: falla una revisión posterior
    Incompleta --> Error: falla una revisión posterior
```

Al abrir Inicio, `InicioViewModel` llama a `restaurar()` y lee DataStore. No lanza una revisión sola. Si hay resumen guardado, `presentacion()` pasa a urgente, sin urgentes o incompleta según ese resumen.

Mientras `cargando` es verdadero y ya hay resumen, el botón dice «Revisando este teléfono…» y queda deshabilitado. El cuerpo sigue mostrando el resumen anterior. `presentacion()` no devuelve `Revisando` en ese caso: `Revisando` solo aplica cuando `cargando && resumen == null`.

## Interacciones

| Acción | Respuesta | Destino | Error |
| --- | --- | --- | --- |
| Abrir la app | Restaura el resumen y los hallazgos de DataStore, si existen. | Sigue en `inicio`. | Si no hay archivo útil, queda en nunca revisado. |
| Pulsar «Revisar ahora» | `revisar()` pone `cargando`, recolecta, ejecuta el núcleo, lista hallazgos y guarda. Un segundo toque se ignora (`enCurso`) y el botón está deshabilitado. | Sigue en Inicio. Se puede cambiar de pestaña. | Cualquier `Exception` guarda `error.message` o el literal «No se pudo completar la revisión.» El resumen anterior permanece en el estado y la pantalla lo sigue pintando. |
| Pulsar la tarjeta de error | Vuelve a llamar a `revisar()`. | Sigue en Inicio. | Igual que «Revisar ahora». |
| Pulsar la tarjeta urgente | Si `unSoloUrgente()` es verdadero, navega al provisional de detalle. Si no, abre la pestaña Hallazgos. | `provisional/Detalle del hallazgo` o `hallazgos`. | P09 y P06 no están implementadas: se ve `PantallaProvisional` o `HallazgosProvisionalPantalla`. |
| Pulsar «Apps con accesos sensibles» | Navega a la pestaña Apps y accesos con el mismo `popUpTo` de las pestañas. | `accesos` | P07 no está implementada. |
| Pulsar «Hallazgos por revisar» | Navega a una ruta provisional. | `provisional/Hallazgos por revisar` | No abre P06 ni aplica el filtro «Por revisar». |
| Pulsar «Reconocidos» | Navega a una ruta provisional. | `provisional/Reconocidos` | No abre P06 ni aplica el filtro «Reconocidos». |
| Pulsar la campana | Navega a una ruta provisional. | `provisional/Avisos` | No hay centro de avisos. La campana no muestra punto de no leídos. |
| Pulsar una pestaña | `navigate` con `saveState`, `launchSingleTop` y `restoreState`. | La pestaña elegida. | — |
| Pulsar «Última revisión», la tarjeta de nunca revisado, incompleta o sin urgentes | Nada: esas tarjetas no reciben `alPulsar`. | — | — |
| Atrás en una pantalla provisional | `nav.popBackStack()`. | Vuelve a Inicio. | — |

`unSoloUrgente()` es verdadero cuando `hallazgosUrgentes == 1` y hay como máximo un hallazgo con gravedad `alta` y estado `por_revisar`. Si la lista de hallazgos está vacía y el resumen dice 1 urgente, la cuenta es 0 y la condición se cumple.

La tarjeta urgente solo existe si hay resumen, no hay que interpretar el error como ocultación del resumen, y `hallazgosUrgentes > 0`.

## Datos y casos de uso

```mermaid
flowchart LR
    ui["InicioPantalla"]
    vm["InicioViewModel"]
    rec["RecolectorObservacion"]
    puente["PuenteNucleo"]
    nucleo["ejecutar_revision / listar_hallazgos"]
    ds["RepositorioRevisionLocal"]
    ui --> vm
    vm --> rec
    vm --> puente
    puente --> nucleo
    vm --> ds
    ds --> vm
```

| Dato en pantalla | Origen |
| --- | --- |
| Hallazgos urgentes | `ResumenPuente.hallazgosUrgentes`, calculado en `construir_resumen` (`nucleo/crates/dominio/src/resumen.rs`): hallazgos `por_revisar` con gravedad alta. |
| Hallazgos por revisar | `hallazgosPorRevisar` del mismo resumen. |
| Reconocidos | `reconocidos` del mismo resumen. Hoy el núcleo no expone `ReconocerHallazgo`; el valor llega en 0 salvo que un hallazgo ya venga en ese estado. |
| Apps con accesos sensibles | `appsConAccesosSensibles`. Cuenta paquetes únicos de hallazgos `tipo == acceso` cuyo estado no es `correcto`. `categoriasAccesosComprobadas` dice qué categorías se comprobaron. Hoy son `accesibilidad` y `administracion`, así que la métrica muestra «Conteo parcial». |
| Última revisión | `instanteEpochMs` del resumen. |
| Incompleta | `resumen.incompleta`. `construir_resumen` la marca si el parámetro es verdadero o si hay no comprobables. `ejecutar_revision` llama con `incompleta = false`, así que en la práctica depende de los no comprobables. |
| Lista para `unSoloUrgente` | `InicioEstado.hallazgos`, restaurada o leída tras `listarHallazgos`. |

Casos de uso que Inicio dispara: `EjecutarRevision` y `ListarHallazgos`. `ObtenerResumen` existe en el puente; Inicio no lo llama. Lee DataStore.

Qué entra hoy en «apps con accesos sensibles»: hallazgos de accesibilidad y de administración del dispositivo (`nucleo/crates/dominio/src/lib.rs`). Un servicio de accesibilidad conocido queda `informativo` y sí cuenta. Los hallazgos vacíos `accesibilidad-vacia` y `admin-vacio` están en `correcto` y no cuentan. FN-11 (acceso a notificaciones) y el resto de categorías de P07 no se observan. El núcleo informa esas dos categorías en `categorias_accesos_comprobadas`. Inicio compara esa lista con las siete categorías de P07 y, mientras falte alguna, pinta «Conteo parcial» bajo la métrica y lo incluye en la descripción de TalkBack.

Si no hay resumen, las tres métricas muestran «No comprobable». Si hay resumen incompleto y el número de esa métrica es 0, también muestran «No comprobable». Un número distinto de 0 se muestra aunque la revisión esté incompleta.

`MainActivity` construye el `ViewModel` con `InicioFactory`. `AvisoDesarrollo` muestra «Desarrollo» solo cuando el paquete termina en `.gestionada` y la variante es debug. `personalRelease` no incluye ese texto ni el identificador del aviso.

## Accesibilidad

Observado en el código y en las capturas Paparazzi. No hay prueba con personas ni medición de TalkBack en un dispositivo real dentro de este documento.

- La campana tiene área 48 × 48 dp, fusiona descendientes y se lee «Avisos». No muestra punto mientras no haya avisos reales.
- `TarjetaEstado` fusiona descendientes. La tarjeta urgente se lee como una sola unidad: «Urgente», el plural, «Requiere tu atención» y «Abrir».
- `TarjetaMetrica` publica etiqueta, valor y, en apps, «Conteo parcial».
- `InicioP05InstrumentadaTest` desplaza hasta «Revisar ahora», pulsa, espera el resultado y comprueba la campana, la tarjeta urgente y «Conteo parcial».
- La gravedad urgente combina icono de triángulo, borde y fondo `peligro` / `superficiePeligro`, y el texto del plural.
- El logo de Financiera es decorativo.
- La pestaña activa se distingue por color, negrita, subrayado y la lectura «Seleccionada».
- Con fuente al 200 % en 360 × 640, la captura `urgente_200` apila las métricas. «Revisar ahora» queda fuera del recorte visible; el contenido es desplazable. La prueba instrumentada desplaza, comprueba que el botón se muestra y lo pulsa.
- En 360 dp con fuente normal, las tres métricas quedan a la misma altura.
- `BotonPrincipal` sigue sin asignar `style` al `Text` interno.
- No hay revisión TalkBack en un dispositivo real. Las aserciones instrumentadas cubren la descripción fusionada. La guía manual, con la frase exacta, está en [prueba-manual-talkback.md](../../calidad/prueba-manual-talkback.md).

## Criterios de aceptación

Redactados sobre el comportamiento del código, en Dado / Cuando / Entonces.

**Nunca revisado**

- Dado un teléfono sin revisión en DataStore, cuando se abre Inicio, entonces se lee «Aún no has revisado este teléfono» y las tres métricas dicen «No comprobable».

**Revisión**

- Dado Inicio en cualquier estado estable, cuando se pulsa «Revisar ahora», entonces el botón pasa a «Revisando este teléfono…», queda deshabilitado y un segundo toque no inicia otra revisión.
- Dado que la revisión termina bien, cuando el `ViewModel` recibe el resumen, entonces Inicio muestra la tarjeta de estado, «Última revisión» y los números del núcleo, y guarda resumen y hallazgos en DataStore.

**Urgentes**

- Dado un resumen con un urgente y como máximo un hallazgo alto por revisar, cuando se pulsa la tarjeta urgente, entonces se abre la pantalla provisional «Detalle del hallazgo».
- Dado un resumen con más de un urgente, cuando se pulsa la tarjeta urgente, entonces se abre la pestaña Hallazgos provisional.

**Sin urgentes e incompleta**

- Dado un resumen completo con cero urgentes, cuando se muestra Inicio, entonces la tarjeta dice «Sin hallazgos urgentes» y «Según lo que se pudo revisar.»
- Dado un resumen incompleto sin urgentes, cuando se muestra Inicio, entonces la tarjeta dice «Revisión incompleta» y el detalle niega que eso sea un cero o un teléfono seguro.
- Dado un resumen incompleto con urgentes, cuando se muestra Inicio, entonces aparecen la tarjeta urgente y la de revisión incompleta.

**Error**

- Dado un resumen ya visible, cuando una revisión nueva falla, entonces aparece la tarjeta de error con «Reintentar» y debajo sigue el último resultado.

**Métricas y fuente**

- Dado un resumen con números, cuando la fuente está por debajo de 1,5, entonces las métricas van en una fila y las tres tarjetas tienen la misma altura.
- Dado el mismo resumen, cuando `fontScale >= 1.5`, entonces las métricas se apilan a ancho completo.
- Dado un resumen cuyas categorías comprobadas no cubren P07, cuando se muestra la métrica de apps, entonces se lee «Conteo parcial».
- Dado Inicio, cuando se pulsa cada métrica, entonces apps abre `accesos`, por revisar abre el provisional «Hallazgos por revisar» y reconocidos abre el provisional «Reconocidos».

**Tono**

- Dado cualquier estado de Inicio, cuando se leen los textos de `strings.xml` de inicio, entonces ninguno dice que el teléfono es seguro.

## Archivos involucrados

| Archivo | Papel |
| --- | --- |
| `android/funcionalidades/inicio/src/main/java/pe/qapaq/qhawak/funcionalidades/inicio/InicioPantalla.kt` | Composición, métricas y umbral de fuente. |
| `android/funcionalidades/inicio/src/main/java/pe/qapaq/qhawak/funcionalidades/inicio/InicioViewModel.kt` | Estado, revisión única, restauración y error. |
| `android/funcionalidades/inicio/src/main/java/pe/qapaq/qhawak/funcionalidades/inicio/InicioEstado.kt` | Estado, `presentacion()` y `unSoloUrgente()`. |
| `android/funcionalidades/inicio/src/main/java/pe/qapaq/qhawak/funcionalidades/inicio/FechaRevision.kt` | Formato de la última revisión. |
| `android/funcionalidades/inicio/src/main/res/values/strings.xml` | Textos y plural de urgentes. |
| `android/app/src/main/java/pe/qapaq/qhawak/MainActivity.kt` | Ruta, acciones de navegación y `PantallaProvisional`. |
| `android/app/src/main/java/pe/qapaq/qhawak/InicioFactory.kt` | Recolector, puente y DataStore. |
| `android/app/src/main/res/values/strings.xml` | Pestañas y títulos de destinos provisionales. |
| `android/core/navegacion/src/main/java/pe/qapaq/qhawak/core/navegacion/Rutas.kt` | `inicio` y `provisional/{titulo}`. |
| `android/core/diseno/src/main/java/pe/qapaq/qhawak/core/diseno/Tarjetas.kt` | `TarjetaEstado`, `TarjetaMetrica`, logo. |
| `android/core/diseno/src/main/java/pe/qapaq/qhawak/core/diseno/IconosQhawak.kt` | Iconos de línea dibujados en `Canvas`. |
| `android/core/diseno/src/main/java/pe/qapaq/qhawak/core/diseno/ComponentesRestantes.kt` | `BarraNavegacion` y `PantallaProvisional`. |
| `android/core/puente-nucleo/src/main/java/pe/qapaq/qhawak/core/puente/ModelosPuente.kt` | `ResumenPuente.appsConAccesosSensibles` y `categoriasAccesosComprobadas`. |
| `nucleo/crates/dominio/src/resumen.rs` | Conteos, incompleta, apps únicas y categorías comprobadas. |
| `android/adaptadores/almacenamiento/src/main/java/pe/qapaq/qhawak/adaptadores/almacenamiento/RevisionTipada.kt` | Persistencia del resumen, incluidas las categorías. |
| `android/funcionalidades/inicio/src/test/java/pe/qapaq/qhawak/funcionalidades/inicio/InicioEstadoTest.kt` | Presentación, conteo parcial y un solo urgente. |
| `android/funcionalidades/inicio/src/test/java/pe/qapaq/qhawak/funcionalidades/inicio/InicioViewModelTest.kt` | Restauración, doble toque, error y guardado. |
| `android/funcionalidades/inicio/src/test/java/pe/qapaq/qhawak/funcionalidades/inicio/FechaRevisionTest.kt` | Prefijo «Hoy,», cambio de día, zona horaria y hora. |
| `android/funcionalidades/inicio/src/test/java/pe/qapaq/qhawak/funcionalidades/inicio/InicioCapturaTest.kt` | Paparazzi 360, 412 y fuente 200 %. |
| `android/app/src/androidTest/java/pe/qapaq/qhawak/InicioP05InstrumentadaTest.kt` | TalkBack, fuente 200 %, rotación y cierre de actividad. |
