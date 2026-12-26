# Desviaciones

Diferencias entre el código de la fase 2 y `docs/diseno/PROMPT_MAESTRO.md`. Este archivo registra lo que el código hace. No propone el arreglo.

Prioridad del prompt cuando algo no coincide: correcciones de la sección 2, luego la ficha, luego la imagen.

## Alcance de la fase

| Ficha o regla | Código |
| --- | --- |
| Fase 2: sistema de diseño, navegación y puente; P01–P13 en fases posteriores | Cumple el alcance de pantallas: hay sistema de diseño, cuatro pestañas y puente. Las pantallas visibles son provisionales. |
| Destinos sin diseño: ruta, título y botón atrás | `Rutas.provisional` existe y el `NavHost` no la registra. No hay pantallas provisionales de esos destinos. |
| Documentar cada pantalla aprobada | No hay fichas `pantallas/PNN`. |

## Arranque y variantes

| Ficha o regla | Código |
| --- | --- |
| P01 Splash con API SplashScreen y destino según primera vez | `MainActivity` es el lanzador y entra directo a Inicio (`android/app/src/main/AndroidManifest.xml`, `MainActivity.kt`). |
| P02 no reaparece una vez completada | No hay bienvenida. `MainActivity` instancia `PreferenciasLocales` y no llama a `bienvenidaVista` ni a `marcarBienvenidaVista`. |
| `personal` y `gestionada` cambian textos y rutas «solo gestionada» | Ambas variantes muestran el mismo grafo. `gestionada` debug añade «Desarrollo» en Inicio. `gestionada` declara `INTERNET` sin usarlo. |
| Tras bienvenida o sesión no se vuelve a ellas | No aplica: esas pantallas no existen. |

## Navegación

| Ficha o regla | Código |
| --- | --- |
| Cuatro pestañas con icono y etiqueta | `BarraNavegacion` muestra solo las etiquetas «Inicio», «Hallazgos», «Apps y accesos», «Ajustes», escritas en `MainActivity.kt` y no en `strings.xml`. |
| Las pestañas conservan estado y desplazamiento | La navegación usa `saveState` y `restoreState`. Inicio usa `rememberScrollState`. No hay medición de ese comportamiento en este documento. |
| Tocar la pestaña activa vuelve a su raíz | Cada pestaña es una sola ruta. `launchSingleTop = true`. No hay pila interna que vaciar. |
| Atrás desde otra pestaña lleva a Inicio; desde Inicio, sale | El `NavHost` arranca en Inicio. Un atrás desde otra pestaña depende de la pila que deja `navigate` + `popUpTo(Inicio)`. No hay `BackHandler` propio. |
| Barra inferior solo en el uso diario | El `Scaffold` muestra la barra en las cuatro rutas, incluidas las provisionales. |
| Campana en las pestañas | Ninguna pantalla provisional dibuja campana. |

## Inicio provisional frente a P05

Archivos: `InicioProvisional.kt`, `InicioViewModel.kt`, `strings.xml` de inicio.

| Ficha P05 | Código |
| --- | --- |
| Encabezado con logo, nombre, subtítulo y campana | Muestra «Qapaq Qhawak», «Bank Plus · Financiera Qapaq» y el logo de Financiera. Sin campana. Sin escudo de la app. |
| Tarjeta urgente, última revisión, tres métricas, Revisar ahora | Tras una revisión muestra `TarjetaEstado` y un texto «Por revisar: N · Reconocidos: N». No muestra fecha de última revisión, métrica de apps ni «Reconocidos» como tarjeta. |
| Contadores leídos del mismo dato que Hallazgos | Inicio lee `ResumenPuente` del núcleo o de DataStore. Hallazgos provisional no lee ningún conteo. |
| Nunca dice que el teléfono es seguro | El texto de alcance dice que no afirma que el teléfono sea seguro. |
| Estados: nunca revisado, revisando, urgentes, sin urgentes, incompleta, error que conserva el último resultado | Hay nunca revisado, revisando, urgentes, sin urgentes y error. El campo `incompleta` del resumen no se muestra. Si hay error, la pantalla muestra solo el error; el resumen previo sigue en el estado y no se pinta. |
| Plural «1 hallazgo urgente» | El recurso es `"%1$d hallazgos urgentes"`, sin `<plurals>`. |
| «Revisar ahora» muestra avance en el botón y no inicia dos revisiones | El avance es `EstadoCargando` encima del botón. `enCurso` evita una segunda revisión. El botón sigue habilitado. |
| Métricas abren Apps y accesos o Hallazgos filtrado | Las métricas no existen; nada en Inicio navega a otra pestaña. |
| Tarjeta urgente abre el hallazgo o Hallazgos | La tarjeta no es pulsable. |
| Textos en `strings.xml` | Casi todos. El respaldo de error del `ViewModel` es un literal. Las etiquetas de la barra también. |

Al abrir Inicio no se lanza una revisión sola. Si DataStore tiene resumen, se muestra. Si no, aparece «Aún no has revisado este teléfono».

## Otras pestañas provisionales

| Ficha | Código |
| --- | --- |
| P06 lista, filtros, pull-to-refresh, detalle o P11 | Título «Hallazgos» y «Pantalla provisional. El diseño P06 llega en la fase siguiente.» |
| P07 categorías y cantidades | Título «Apps y accesos» y texto provisional. |
| P08 vigilancia y filas | Título «Ajustes» y texto provisional. Sin «Mi organización». |

Los hallazgos sí se calculan y se guardan al revisar desde Inicio. Esas tres pestañas no los leen.

## Sistema de diseño

| Sección 6 | Código |
| --- | --- |
| Ninguna pantalla usa colores, tamaños o radios sueltos | Las provisionales usan tokens de color y margen. `BotonClaro` usa `Color.White`. Varios componentes Material (`FilterChip`, `Switch`, `OutlinedTextField`) conservan estilo Material. |
| Outfit para títulos y sistema para el resto, con la escala de sp | El tema declara la escala. Los `Text` de componentes y pantallas no asignan `style`. |
| Componentes con icono, gravedad con icono y texto | Los componentes omiten iconos. Ver [sistema-de-diseno.md](sistema-de-diseno.md). |
| Iconos de una familia de línea; logo e ilustraciones `VectorDrawable` | No hay familia de iconos. El logo de Financiera es PNG. El icono de app es un vector provisional distinto del escudo de las referencias. |
| Movimiento 150–300 ms y respeto de quitar animaciones | Constantes declaradas y sin uso. |
| WCAG 2.2 AA, 200 %, TalkBack, 360 y 412 dp | No hay revisión ni pruebas de esas condiciones en el código de pantallas. Las previas de diseño usan 360 dp de ancho. |
| Tarjetas con borde 1 dp y sin sombra | `TarjetaEstado`, `TarjetaMetrica`, `GrupoFilas` y `AvisoInformativo` cumplen borde y, en estado, elevación 0. |

## Arquitectura

| Sección 4 | Código |
| --- | --- |
| Dominio y casos de uso solo en Rust | La evaluación y el resumen están en Rust. Kotlin recolecta, persiste en DataStore y presenta. |
| Módulos de bienvenida, sesión, organización, identidad, canal remoto y vigilancia | No creados. |
| Puertos mínimos como traits | Hay `RepositorioHallazgos`, `Reloj` y `MotorDeteccion`. El resto de lecturas y preferencias son clases Kotlin. `MotorDeteccion` no está en la lista mínima del prompt; [ADR 0012](../arquitectura/decisiones/0012-puerto-motor-deteccion.md) lo añade para conectar otro motor más adelante. |
| Doce casos de uso | Tres: ejecutar revisión, obtener resumen, listar hallazgos. |
| Adaptadores implementan puertos y no dependen de la interfaz | Los adaptadores no dependen de Compose. Sí dependen de `core/puente-nucleo` para los modelos. |
| Un archivo, una responsabilidad; ~300 líneas | Los archivos actuales de UI y puente están por debajo de ese tamaño. `dominio/src/lib.rs` concentra `evaluar` y las reglas. |
| Llamar al núcleo fuera del hilo principal | `PuenteNucleo` usa `Dispatchers.Default`. `RecolectorObservacion.recolectar` usa `Dispatchers.IO`. |
| Persistencia de la revisión | DataStore guarda la revisión para la UI. El repositorio Rust es memoria de proceso y no se rellena al arrancar. |
| JNI legado solo hasta cubrir el lote | UniFFI ya expone la revisión. `libqhawak.so` no exporta `Java_pe_qapaq_qhawak_*`. `clasificar_lote` sigue en Rust y no cruza JNI. JNA carga `libjnidispatch.so` por JNI. No hay `Motor.kt`. |

## Puente y datos

| Ficha o regla | Código |
| --- | --- |
| Ningún conteo escrito a mano | Los números de Inicio salen de `ResumenPuente`. Hallazgos no muestra números. |
| Gravedad y conteos llegan del núcleo | Inicio usa `hallazgosUrgentes`, `hallazgosPorRevisar` y `reconocidos` del resumen. |
| Datos falsos solo en pruebas, previas y desarrollo | `ObservacionFalsa` es una constante. Las previas de diseño usan textos de ejemplo. Inicio revisa el perfil real. |
| P11 no se abre hasta la tabla de señales | `abre_alerta_espia` es siempre `false`. |

## Correcciones de la sección 2

Las correcciones de textos de P02, P03, P10, P12 y P13 no se pueden contrastar en pantallas: esas pantallas no existen. El indicador de tres puntos de la imagen de bienvenida tampoco está en código.

## Documentos previos que ya no describen el código

Estos archivos siguen en `docs/` y describen sobre todo la app 0.1.0:

- `docs/arquitectura.md` (C4 de la app 0.1.0)
- `docs/adr/0002-motor.md` (clasificador JNI anterior)

`docs/requisitos.md` conserva FN de la revisión local. Las pantallas P01–P13 aún no existen.
