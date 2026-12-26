# Sistema de diseño

Estado del módulo `android/core/diseno`. P05 Inicio reutiliza tarjetas, botón principal, logo, iconos de línea y la barra. Hallazgos, Apps y accesos y Ajustes siguen provisionales. Los destinos sin diseño usan `PantallaProvisional`.

Archivos:

- `android/core/diseno/src/main/java/pe/qapaq/qhawak/core/diseno/Tokens.kt`
- `android/core/diseno/src/main/java/pe/qapaq/qhawak/core/diseno/TemaQhawak.kt`
- `android/core/diseno/src/main/java/pe/qapaq/qhawak/core/diseno/Botones.kt`
- `android/core/diseno/src/main/java/pe/qapaq/qhawak/core/diseno/Tarjetas.kt`
- `android/core/diseno/src/main/java/pe/qapaq/qhawak/core/diseno/ComponentesRestantes.kt`
- `android/core/diseno/src/main/java/pe/qapaq/qhawak/core/diseno/IconosQhawak.kt`
- `android/core/diseno/src/main/java/pe/qapaq/qhawak/core/diseno/PreviasDiseno.kt`
- `android/core/diseno/src/main/res/values/strings.xml`
- Fuentes Outfit en `android/core/diseno/src/main/res/font/`
- Licencia OFL en `android/core/diseno/OFL-Outfit.txt`
- Logo en `android/core/diseno/src/main/res/drawable-nodpi/logo_financiera_qapaq.png`

## Tema

`TemaQhawak` aplica un `darkColorScheme` único y una `Typography` propia. `MainActivity` envuelve todo el `Scaffold` con ese tema. El manifiesto de la actividad usa `Theme.Material.NoActionBar`.

El esquema Material asigna `primary`, `onPrimary`, `background`, `onBackground`, `surface`, `onSurface`, `error` y `outline` a tokens Qhawak. El resto de roles Material quedan en los valores por defecto del esquema oscuro.

## Color

| Token en código | Valor | Dónde se usa hoy |
| --- | --- | --- |
| `fondo` | `#00101B` | Fondo del `Scaffold`, Inicio, provisionales, `PantallaProvisional`, texto sobre `BotonClaro`. |
| `barraNavegacion` | `#01121D` | Fondo de `BarraNavegacion`. |
| `superficie` | `#0C222F` | Tarjetas, grupo de filas, aviso. |
| `superficieCampo` | `#11242F` | Declarado. `CampoTexto` usa el campo Material por defecto. |
| `borde` | `#1E3542` | Contorno de tarjetas neutras y métricas; puntos inactivos del indicador. |
| `primario` | `#00E8B1` | Botón principal, contorno, pestaña activa, métricas de apps y reconocidos, escudo de Inicio, tarjeta correcta. |
| `sobrePrimario` | `#00101B` | Texto del botón principal. |
| `textoPrincipal` | `#FFFFFF` | Títulos y valores. |
| `textoSecundario` | `#A9B8C3` | Descripciones, pestañas inactivas, reloj de última revisión. |
| `peligro` | `#FF5A55` | Borde e icono de tarjeta urgente, texto de error, botón de peligro. |
| `superficiePeligro` | `#381A21` | Fondo de `TarjetaEstado` urgente. |
| `fondoAlerta` | `#160F15` | Declarado. Ninguna pantalla lo usa. |
| `advertencia` | `#FFC83D` | Texto «Desarrollo» en Inicio gestionada debug. Valor e icono de la métrica «Hallazgos por revisar». |
| `informacion` | `#6CB5DE` | Borde de `AvisoInformativo`. |

`BotonClaro` usa `Color.White` de Compose, no un token de `ColorQhawak`.

## Tipografía

Outfit se registra en pesos normal, medio y seminegrita. El tema asigna:

| Estilo Material | Familia | Tamaño | Token |
| --- | --- | --- | --- |
| `displaySmall` | Outfit seminegrita | 28 sp | `TipoQhawak.portada` |
| `headlineSmall` | Outfit seminegrita | 22 sp | `TipoQhawak.pantalla` |
| `titleMedium` | Outfit seminegrita | 18 sp | `TipoQhawak.seccion` |
| `titleSmall` | Sans del sistema, media | 16 sp | `TipoQhawak.fila` |
| `bodyMedium` | Sans del sistema | 14 sp | `TipoQhawak.cuerpo` |
| `labelSmall` | Sans del sistema | 12 sp | `TipoQhawak.etiqueta` |

`TarjetaEstado` usa `titleMedium` y `bodyMedium`. `TarjetaMetrica` usa `headlineSmall` si el valor son solo dígitos y `bodyMedium` en caso contrario; la etiqueta usa `labelSmall`. Inicio asigna `titleMedium`, `bodyMedium` y `labelSmall` en el encabezado. `BarraNavegacion` usa `labelSmall`. `BotonPrincipal` llama a `Text(texto)` sin `style`.

No hay tamaño menor a 12 sp en `TipoQhawak`.

## Medidas

| Token | Valor |
| --- | --- |
| `base` | 4 dp |
| `margen` | 20 dp |
| `entreTarjetas` | 12 dp |
| `relleno` | 16 dp |
| `radioTarjeta` | 12 dp |
| `radioBoton` | 12 dp |
| `botonAlto` | 56 dp |
| `tactil` | 48 dp |
| `borde` | 1 dp |
| `logoFinancieraAlto` | 26 dp |

Inicio usa `margen`, `entreTarjetas` y `logoFinancieraAlto`. La campana y el atrás de `PantallaProvisional` miden `tactil`. Las pestañas tienen `heightIn(min = tactil)`. Las tarjetas usan borde de 1 dp. `TarjetaEstado` fija `shadowElevation` en 0. `TarjetaMetrica` rellena con `base * 2` (8 dp), no con `relleno`.

`IconoLinea` dibuja en un `Canvas` de 24 dp con trazo de 2 dp. Esos dos valores están en `IconosQhawak.kt`, no en `MedidaQhawak`.

## Movimiento

`MovimientoQhawak` declara rápido 150 ms, normal 220 ms y amplio 300 ms. `CurvaQhawak` usa las curvas de Material 3. Las transiciones, los botones y los conteos leen esas duraciones. Si la escala de animación del sistema es 0, el cambio es inmediato. El detalle está en [movimiento.md](movimiento.md).

## Componentes

Los 22 nombres del prompt existen como funciones `@Composable`. Además hay `LogoFinancieraDecorativo`, `IconoLinea` y `PantallaProvisional`.

| Componente | Archivo | Qué dibuja y qué hace |
| --- | --- | --- |
| `BotonPrincipal` | `Botones.kt` | Ancho completo, 56 dp, fondo primario, se puede deshabilitar. Inicio lo deshabilita mientras revisa. |
| `BotonContorno` | `Botones.kt` | Contorno primario. Siempre habilitado. |
| `BotonClaro` | `Botones.kt` | Fondo blanco, texto `fondo`. Sin icono. |
| `BotonPeligroContorno` | `Botones.kt` | Contorno y texto `peligro`. Sin icono de papelera. |
| `TarjetaEstado` | `Tarjetas.kt` | Título, detalle, tono urgente / neutra / correcta. Icono opcional. `alPulsar` opcional. `contentDescription` = título y detalle. Inicio la usa para estado, error y última revisión. |
| `TarjetaMetrica` | `Tarjetas.kt` | Valor, etiqueta, color e icono opcionales, `alPulsar` opcional. `contentDescription` = «etiqueta, valor». |
| `FilaNavegable` | `Tarjetas.kt` | Título y detalle opcional. Sin icono, flecha ni `clickable`. |
| `GrupoFilas` | `Tarjetas.kt` | Superficie con borde que envuelve el contenido. |
| `FilaInterruptor` | `ComponentesRestantes.kt` | Título, detalle y `Switch`. Solo el interruptor cambia el valor. |
| `SelectorSegmentado` | `ComponentesRestantes.kt` | Dos `FilterChip`. |
| `PastillasFiltro` | `ComponentesRestantes.kt` | Fila de `FilterChip`. Sin desplazamiento horizontal. |
| `PestanasSubrayadas` | `ComponentesRestantes.kt` | Textos primario o secundario. Sin subrayado y sin `clickable`. El parámetro `alElegir` no se usa. |
| `CampoTexto` | `ComponentesRestantes.kt` | `OutlinedTextField` con etiqueta. Sin iconos ni modo contraseña. |
| `ListaPasos` | `ComponentesRestantes.kt` | Lista numerada en texto. Sin línea vertical. |
| `BloqueExplicacion` | `ComponentesRestantes.kt` | Título y cuerpo. Sin icono ni color de énfasis. |
| `BarraSuperior` | `Tarjetas.kt` | Un `Text` con el título. Sin atrás ni campana. |
| `BarraNavegacion` | `ComponentesRestantes.kt` | Icono y etiqueta en cada pestaña, fondo `barraNavegacion` y desplazamiento horizontal. La activa usa primario, negrita y subrayado. |
| `IndicadorPaginas` | `Tarjetas.kt` | Tantos «●» como `total`. El actual en primario. |
| `AvisoInformativo` | `Tarjetas.kt` | Texto secundario con borde `informacion`. |
| `EstadoVacio` | `Tarjetas.kt` | Texto secundario. |
| `EstadoError` | `Tarjetas.kt` | Texto `peligro` y `BotonPrincipal`. Inicio no lo usa: el error es una `TarjetaEstado` urgente. |
| `EstadoCargando` | `Tarjetas.kt` | Texto secundario. Sin indicador circular. Inicio no lo usa: el avance va en el botón y, si no hay resumen, en una tarjeta neutra. |
| `PantallaProvisional` | `ComponentesRestantes.kt` | Atrás de 48 dp, título y texto `provisional_destino`. |
| `IconoLinea` | `IconosQhawak.kt` | Campana, reloj, triángulo, apps, advertencia, escudo, atrás y ajustes. Triángulo y advertencia comparten el mismo dibujo. |
| `LogoFinancieraDecorativo` | `Tarjetas.kt` | PNG con `contentDescription = null`. |

## Iconos e ilustraciones

`IconoQhawak` enumera ocho glifos. No hay archivos `VectorDrawable` de esa familia. El icono de lanzador sigue siendo `android/app/src/main/res/drawable/ic_qhawak.xml`.

El logo de Financiera Qapaq es un PNG. Inicio lo muestra bajo el encabezado a 26 dp.

## Qué usan las pantallas

| Pantalla | Componentes de diseño |
| --- | --- |
| Inicio | `TarjetaEstado`, `TarjetaMetrica`, `BotonPrincipal`, `LogoFinancieraDecorativo`, `IconoLinea`, tokens de color, margen y tipografía del tema. |
| Hallazgos, Apps y accesos, Ajustes | Fondo, margen y colores de texto. |
| Destino provisional | `PantallaProvisional`. |
| `MainActivity` | `TemaQhawak`, `Scaffold`, `BarraNavegacion`. |

Las vistas previas `PreviaBotones` y `PreviaTarjetas` usan ancho 360 dp. `PreviaTarjetas` llama a `TarjetaEstado` y `TarjetaMetrica` sin icono ni `alPulsar`. `DisenoCapturaTest` toma capturas Paparazzi de esas dos previas en `PIXEL_5`. `InicioCapturaTest` captura P05 en 360 × 640, 412 × 915 y fuente 200 %. Ninguna de esas pruebas compara con `docs/diseno/referencia/`.

## Variantes de producto

El sistema de diseño no cambia entre `personal` y `gestionada`. La única diferencia visible en la interfaz actual es el texto «Desarrollo» en `gestionada` debug (`AvisoDesarrollo.kt` del source set `debug`). `personalRelease` no empaqueta ese texto.

## Accesibilidad en este módulo

No hay revisión WCAG completa en el código. Observaciones que salen de leer los composables:

- `BarraNavegacion` pone `clickable` sobre icono y etiqueta, con `heightIn` mínimo de 48 dp. La pestaña activa se lee «etiqueta, Seleccionada» y marca `selected`.
- `TarjetaEstado` fusiona descendientes y publica gravedad, título, detalle y, si se puede pulsar, «Abrir».
- `PestanasSubrayadas` no recibe toques.
- `FilaNavegable` no es pulsable.
- `TarjetaEstado` urgente puede llevar icono; Inicio pasa el triángulo. El tono correcto de Inicio pasa el escudo.
- El logo de Financiera es decorativo (`contentDescription = null`).
- `PantallaProvisional` nombra el atrás con `R.string.atras`.

P05 añade capturas a 360 / 412 dp y fuente 200 %, y `InicioP05InstrumentadaTest` comprueba algunas `contentDescription`. Eso no sustituye una revisión con TalkBack en un teléfono.
