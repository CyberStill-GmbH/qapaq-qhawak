# Sistema de diseño

Estado del módulo `android/core/diseno` en la fase 2. Las pantallas P01–P13 no están construidas. Las cuatro pestañas actuales son provisionales y reutilizan solo una parte de estos componentes.

Archivos:

- `android/core/diseno/src/main/java/pe/qapaq/qhawak/core/diseno/Tokens.kt`
- `android/core/diseno/src/main/java/pe/qapaq/qhawak/core/diseno/TemaQhawak.kt`
- `android/core/diseno/src/main/java/pe/qapaq/qhawak/core/diseno/Botones.kt`
- `android/core/diseno/src/main/java/pe/qapaq/qhawak/core/diseno/Tarjetas.kt`
- `android/core/diseno/src/main/java/pe/qapaq/qhawak/core/diseno/ComponentesRestantes.kt`
- `android/core/diseno/src/main/java/pe/qapaq/qhawak/core/diseno/PreviasDiseno.kt`
- Fuentes Outfit en `android/core/diseno/src/main/res/font/`
- Licencia OFL en `android/core/diseno/OFL-Outfit.txt`
- Logo en `android/core/diseno/src/main/res/drawable-nodpi/logo_financiera_qapaq.png`

## Tema

`TemaQhawak` aplica un `darkColorScheme` único y una `Typography` propia. `MainActivity` envuelve todo el `Scaffold` con ese tema. El manifiesto de la actividad usa `Theme.Material.NoActionBar`.

El esquema Material asigna `primary`, `onPrimary`, `background`, `onBackground`, `surface`, `onSurface`, `error` y `outline` a tokens Qhawak. El resto de roles Material quedan en los valores por defecto del esquema oscuro.

## Color

| Token en código | Valor | Dónde se usa hoy |
| --- | --- | --- |
| `fondo` | `#00101B` | Fondo del `Scaffold`, pantallas provisionales, texto sobre `BotonClaro`. |
| `barraNavegacion` | `#01121D` | Declarado. `BarraNavegacion` no pinta ese fondo. |
| `superficie` | `#0C222F` | Tarjetas, grupo de filas, aviso. |
| `superficieCampo` | `#11242F` | Declarado. `CampoTexto` usa el campo Material por defecto. |
| `borde` | `#1E3542` | Contorno de tarjetas neutras y puntos inactivos del indicador. |
| `primario` | `#00E8B1` | Botón principal, contorno, pestaña o filtro activo, punto activo. |
| `sobrePrimario` | `#00101B` | Texto del botón principal. |
| `textoPrincipal` | `#FFFFFF` | Títulos y valores. |
| `textoSecundario` | `#A9B8C3` | Descripciones y pestañas inactivas. |
| `peligro` | `#FF5A55` | Borde de tarjeta urgente, texto de error, botón de peligro. |
| `superficiePeligro` | `#381A21` | Fondo de `TarjetaEstado` urgente. |
| `fondoAlerta` | `#160F15` | Declarado. Ninguna pantalla lo usa. |
| `advertencia` | `#FFC83D` | Texto «Desarrollo» en Inicio gestionada debug. |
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

Los composables de `core/diseno` y las pantallas provisionales llaman a `Text(...)` sin `style`. El tamaño efectivo depende del estilo por defecto de Material 3, no de estos tokens, salvo que un padre aplique la tipografía del tema.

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

Las pantallas provisionales usan `margen` y, en Inicio, `entreTarjetas`. `tactil` está declarado y ningún componente lo aplica de forma explícita. Las tarjetas usan borde de 1 dp. `TarjetaEstado` fija `shadowElevation` en 0.

## Movimiento

`MovimientoQhawak` declara 150 ms, 220 ms y 300 ms. Ningún composable lee esas constantes. No hay código que consulte la opción del sistema de quitar animaciones.

## Componentes

Los 22 nombres del prompt existen como funciones `@Composable`. El comportamiento actual es el siguiente.

| Componente | Archivo | Qué dibuja y qué hace |
| --- | --- | --- |
| `BotonPrincipal` | `Botones.kt` | Ancho completo, 56 dp, fondo primario, se puede deshabilitar. |
| `BotonContorno` | `Botones.kt` | Contorno primario. Siempre habilitado. |
| `BotonClaro` | `Botones.kt` | Fondo blanco, texto `fondo`. Sin icono. |
| `BotonPeligroContorno` | `Botones.kt` | Contorno y texto `peligro`. Sin icono de papelera. |
| `TarjetaEstado` | `Tarjetas.kt` | Título y detalle. Tonos urgente, neutra y correcta. Sin icono. No es pulsable. |
| `TarjetaMetrica` | `Tarjetas.kt` | Valor y etiqueta. Sin icono ni color de métrica. |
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
| `BarraNavegacion` | `ComponentesRestantes.kt` | Fila de textos. Activa en primario. Sin iconos ni fondo `barraNavegacion`. |
| `IndicadorPaginas` | `Tarjetas.kt` | Tantos «●» como `total`. El actual en primario. |
| `AvisoInformativo` | `Tarjetas.kt` | Texto secundario con borde `informacion`. |
| `EstadoVacio` | `Tarjetas.kt` | Texto secundario. |
| `EstadoError` | `Tarjetas.kt` | Texto `peligro` y `BotonPrincipal`. |
| `EstadoCargando` | `Tarjetas.kt` | Texto secundario. Sin indicador circular. |

`LogoFinancieraDecorativo` muestra el PNG con `contentDescription = null`. Inicio provisional lo usa a 26 dp de alto.

## Iconos e ilustraciones

No hay familia de iconos de línea en `core/diseno`. El icono de lanzador es `android/app/src/main/res/drawable/ic_qhawak.xml`: un ojo sobre un rombo, con verdes `#124B43` y `#E3F4E9`, distinto del escudo blanco con lupa de las referencias.

El logo de Financiera Qapaq es un PNG. P01 pide el logo al pie; esa pantalla no existe. Inicio provisional sí lo muestra bajo el subtítulo de marca.

## Qué usan las pantallas provisionales

| Pantalla | Componentes de diseño |
| --- | --- |
| Inicio | `TarjetaEstado`, `BotonPrincipal`, `EstadoCargando`, `EstadoError`, `LogoFinancieraDecorativo`, tokens de color y margen. |
| Hallazgos, Apps y accesos, Ajustes | Fondo, margen y colores de texto. |
| `MainActivity` | `TemaQhawak`, `Scaffold`, `BarraNavegacion`. |

Las vistas previas `PreviaBotones` y `PreviaTarjetas` usan ancho 360 dp. `DisenoCapturaTest` toma capturas Paparazzi de esas dos previas en `PIXEL_5`. No hay comparación con las imágenes de `docs/diseno/referencia/`.

## Variantes de producto

El sistema de diseño no cambia entre `personal` y `gestionada`. La única diferencia visible en la interfaz actual es el texto «Desarrollo» cuando `BuildConfig.DEBUG` y el flavor es `gestionada` (`MainActivity.kt`, `InicioProvisional.kt`).

## Accesibilidad en este módulo

No hay revisión WCAG en el código. Observaciones que salen de leer los composables:

- `BarraNavegacion` pone `clickable` sobre el texto, con padding de 4 dp. El alto de la fila es 56 dp.
- `PestanasSubrayadas` no recibe toques.
- `FilaNavegable` no es pulsable.
- `TarjetaEstado` urgente se distingue por color de borde y fondo; no lleva icono ni la palabra de gravedad.
- El logo de Financiera es decorativo (`contentDescription = null`).
- No hay `contentDescription` en la barra de pestañas más allá del propio texto.

La comprobación con fuente al 200 %, TalkBack y anchos 360 / 412 dp no está automatizada en este módulo, salvo el ancho 360 de las previas.
