# Desviaciones

Diferencias entre el código y `docs/diseno/PROMPT_MAESTRO.md`. Este archivo registra lo que el código hace. No propone el arreglo.

Prioridad del prompt cuando algo no coincide: correcciones de la sección 2, luego la ficha, luego la imagen.

P01, P02, P03 y P05 a P11 tienen pantalla propia. P04, P12 y P13 siguen ausentes.

## Alcance

| Ficha o regla | Código |
| --- | --- |
| Recorrido principal: P05, P06, P09, P10 | P05 en `InicioPantalla`. P06 en `ListaHallazgosPantalla`. P09 en `DetalleHallazgoPantalla`. P10 en `GuiaHallazgoPantalla`. |
| Destinos sin diseño: ruta, título y botón atrás | `MainActivity` registra `Rutas.PROVISIONAL`. La campana abre Avisos. Por revisar y Reconocidos abren P06 con el filtro correspondiente. |
| Documentar cada pantalla aprobada | Fichas en `docs/diseno/pantallas/` para P01, P02, P03, P05, P06, P09, P10 y P11. |

## Arranque y variantes

| Ficha o regla | Código |
| --- | --- |
| P01 Splash con API SplashScreen y destino según primera vez | `MainActivity` instala SplashScreen, lee `bienvenidaVista` y abre bienvenida o Inicio. `SplashPantalla` cubre esa primera pantalla y se retira cuando el destino ya está compuesto. El escudo se dibuja en `Canvas`. El logo del pie es el PNG existente de Financiera Qapaq, no el logotipo con nombre de la imagen. Las ilustraciones de P02 y P03 son variantes de los iconos de línea, no las ilustraciones de la referencia. |
| Medición de Baseline Profile y Macrobenchmark | Esta máquina no tiene emulador. No hay cifras de arranque ni de cuadros lentos. |
| P02 no reaparece una vez completada | `marcarBienvenidaVista` se guarda al continuar. El arranque lee `bienvenidaVista` antes de abrir el grafo. |
| P02 textos de personal y gestionada | `personal` dice que la información se queda en el teléfono. `gestionada` dice que el envío ocurrirá cuando exista la vinculación y que esta versión todavía no envía nada. |
| P03 lista igual a lo que envía el adaptador | No hay adaptador de envío. La lista es el contrato `CamposEnvioOrganizacion` y la pantalla dice que todavía no se envía nada. |
| P03 Continuar abre inicio de sesión | P04 no existe. Tras guardar la versión y la fecha del aviso, se abre Inicio. |
| `personal` y `gestionada` cambian textos y rutas «solo gestionada» | P03 solo está en el grafo de `gestionada`. `gestionada` declara `INTERNET` sin usarlo. |
| Tras bienvenida o sesión no se vuelve a ellas | Al terminar la bienvenida, la ruta se saca de la pila. P04 no existe. |

## Navegación

| Ficha o regla | Código |
| --- | --- |
| Cuatro pestañas con icono y etiqueta | `BarraNavegacion` muestra icono y etiqueta en las cuatro pestañas. La activa usa color `primario`, negrita, subrayado y la lectura «Seleccionada». |
| Las pestañas conservan estado y desplazamiento | La navegación usa `saveState` y `restoreState`. Inicio usa `rememberScrollState`. No hay medición de ese comportamiento en este documento. |
| Tocar la pestaña activa vuelve a su raíz | Cada pestaña es una sola ruta. `launchSingleTop = true`. No hay pila interna que vaciar. |
| Atrás desde otra pestaña lleva a Inicio; desde Inicio, sale | El `NavHost` arranca en Inicio. Un atrás desde otra pestaña depende de la pila que deja `navigate` + `popUpTo(Inicio)`. No hay `BackHandler` propio. Desde un destino provisional, atrás hace `popBackStack`. |
| Barra inferior solo en el uso diario | El `Scaffold` muestra la barra en las cuatro pestañas. En `provisional/{titulo}` la oculta (`enPestana`). |
| Campana en las pestañas | Solo Inicio dibuja campana. Hallazgos, Apps y accesos y Ajustes siguen sin ella. |
| Tocar un aviso del sistema abre el hallazgo | No hay notificaciones. |

## P05 Inicio frente a la ficha y la imagen

Archivos: `InicioPantalla.kt`, `InicioViewModel.kt`, `InicioEstado.kt`, `FechaRevision.kt`, `strings.xml` de inicio, `MainActivity.kt`. Capturas: `android/funcionalidades/inicio/src/test/snapshots/images/`.

| Ficha o imagen P05 | Código |
| --- | --- |
| Encabezado con logo de la app, nombre, subtítulo y campana con punto verde si hay avisos sin leer | Hay escudo de línea en `primario` (`IconoQhawak.Escudo`), nombre, subtítulo y campana. No hay punto de no leídos ni lectura de avisos. El escudo no es el de la imagen (lupa y ojo). |
| La ficha no pide el logo de Financiera en P05; P01 lo pide al pie | Inicio muestra `LogoFinancieraDecorativo` bajo el encabezado, 26 dp, decorativo. |
| Tarjeta urgente con triángulo rojo, «1 hallazgo urgente» y «Requiere tu atención» | `TarjetaEstado` urgente con `IconoQhawak.Triangulo`, plural `urgentes` y `urgente_detalle`. |
| Reloj, «Última revisión» y «Hoy, 16 dic 2026 · 09:41» | Hay tarjeta con reloj. El texto usa «Hoy,» / «Ayer,» y el locale del teléfono. En las capturas `es-PE` aparece «Hoy, 16 dic. 2026 · 09:41». |
| Tres métricas de igual ancho y alto; número 22 sp; etiqueta debajo | Van en fila con el mismo peso y la misma altura (`IntrinsicSize.Min` y `fillMaxHeight`). La etiqueta larga envuelve y no se recorta. El número usa `headlineSmall` (22 sp) si el valor son dígitos. |
| «Apps con accesos sensibles» cuenta apps únicas, no la suma de P07 | El núcleo cuenta paquetes únicos con hallazgo `acceso` que no está `correcto` e informa `categorias_accesos_comprobadas`: hoy `accesibilidad` y `administracion`. Inicio muestra «Conteo parcial», también en TalkBack. FN-11 y las demás categorías de P07 no entran. |
| «Revisar ahora» a ancho completo | `BotonPrincipal` sin el icono de actualizar de la imagen. |
| Barra con icono y etiqueta | Icono y etiqueta. Fondo `barraNavegacion`. La barra se desplaza en horizontal si no caben las cuatro pestañas. |
| Campana, métricas y tarjeta urgente abren los destinos de la ficha | La campana abre el centro de avisos, vacío porque el núcleo no entrega avisos. Apps abre P07. Por revisar y Reconocidos abren P06 con filtro. Un urgente abre P09. |
| «Revisar ahora» muestra el avance en el mismo botón, permite navegar y no inicia dos revisiones | El texto del botón pasa a «Revisando este teléfono…» y el botón se deshabilita. `enCurso` ignora un segundo toque. Las pestañas siguen disponibles. |
| Estados: nunca revisado, revisando, urgentes, sin urgentes, incompleta, error que conserva el último resultado | Los seis existen. En error con resumen previo, la pantalla pinta la tarjeta de error y debajo el último resultado. En incompleta con urgentes pinta las dos tarjetas. |
| Nunca dice «tu teléfono es seguro» | Los textos de inicio no usan esa frase. «Sin hallazgos urgentes» añade «Según lo que se pudo revisar.» |
| Con fuente al 200 % las métricas se apilan | Se apilan cuando `fontScale >= 1.5`. En la captura 360 × 640 al 200 %, «Revisar ahora» queda fuera del recorte; hay que desplazar. La prueba instrumentada desplaza hasta el botón y lo pulsa. La barra inferior se desplaza en horizontal. |
| Números coinciden con P06 y P07 | P06 y P07 no leen el resumen. Inicio sí lee `ResumenPuente`. |
| Plurales y fechas según el idioma | Hay `<plurals name="urgentes">`. Los prefijos «Hoy,» y «Ayer,» salen de `fecha_hoy` y `fecha_ayer` en `strings.xml`. La tarjeta de error muestra `error_revision`. El `ViewModel` guarda `error.message` o el mismo texto de respaldo. |
| Contadores leídos del mismo dato que Hallazgos | Inicio lee el resumen. Hallazgos provisional no muestra conteos. |

Al abrir Inicio no se lanza una revisión sola. Si DataStore tiene resumen, se muestra. Si no, aparece «Aún no has revisado este teléfono» y las métricas dicen «No comprobable».

Si la revisión está incompleta y una métrica vale 0, esa métrica muestra «No comprobable» en lugar de 0.

## Otras pestañas

| Ficha | Código |
| --- | --- |
| P06 lista, filtros, pull-to-refresh, detalle o P11 | Lista, pastillas y campana. Revisar de nuevo se pide con un toque, no con el gesto de deslizar. Un hallazgo con `abreAlertaEspia` abre P11. Hoy esa marca permanece en falso. |
| P07 categorías y cantidades | Las siete filas existen. Solo accesibilidad y administración tienen cantidad, sacada de los hallazgos guardados. Las otras dicen «Sin comprobar». El filtro por origen no aparece: la revisión guardada no conserva el instalador. |
| P08 vigilancia y filas | Interruptor ligado a WorkManager, con batería no baja. Sin «Mi organización». No hay notificaciones todavía. |
| P09 tres bloques de la imagen | El encargo de acabado pide qué hacer, por qué importa y evidencia técnica al desplegar. Esos textos salen de `dominio::explicar`. |
| P10 pasos de desinstalación de la imagen | La guía prudente abre Ajustes primero y no empieza por desinstalar. Samsung y Xiaomi quedan sin verificar. |

P06 lee la misma revisión guardada que Inicio.

## Sistema de diseño

| Sección 6 | Código |
| --- | --- |
| Ninguna pantalla usa colores, tamaños o radios sueltos | Inicio usa tokens de color, margen y 26 dp del logo. `IconoLinea` fija 24 dp y trazo de 2 dp en `IconosQhawak.kt`. `BotonClaro` usa `Color.White`. Varios componentes Material conservan estilo Material. |
| Outfit para títulos y sistema para el resto, con la escala de sp | Inicio y `TarjetaEstado` / `TarjetaMetrica` / `BarraNavegacion` asignan estilos del tema. `BotonPrincipal` y las pestañas provisionales de Hallazgos, Accesos y Ajustes siguen con `Text` sin `style`. |
| Componentes con icono; gravedad con icono y texto | Inicio pasa iconos a las tarjetas de estado y a las métricas. `FilaNavegable`, `BloqueExplicacion` y otros siguen sin icono. Ver [sistema-de-diseno.md](sistema-de-diseno.md). |
| Iconos de una familia de línea; logo e ilustraciones `VectorDrawable` | Hay `IconoLinea` dibujado en `Canvas`, no un set `VectorDrawable`. El logo de Financiera es PNG. El icono de app sigue siendo `ic_qhawak.xml`. |
| Movimiento 150–300 ms y respeto de quitar animaciones | Constantes declaradas y sin uso. |
| WCAG 2.2 AA, 200 %, TalkBack, 360 y 412 dp | P05 tiene capturas Paparazzi en esos tamaños y pruebas instrumentadas de la tarjeta urgente fusionada, la campana «Avisos», fuente 200 %, rotación y cierre de actividad. No hay revisión TalkBack en dispositivo real en este documento. |
| Tarjetas con borde 1 dp y sin sombra | `TarjetaEstado` y `TarjetaMetrica` cumplen borde. `TarjetaEstado` fija elevación 0. |
| Botones inferiores siempre alcanzables | En Inicio, «Revisar ahora» va dentro del `Column` desplazable, no fijo al pie. |

## Arquitectura

| Sección 4 | Código |
| --- | --- |
| Dominio y casos de uso solo en Rust | La evaluación, el resumen y el conteo de apps con accesos sensibles están en Rust. Kotlin recolecta, persiste en DataStore y presenta. |
| Módulos de bienvenida, sesión, organización, identidad, canal remoto y vigilancia | Existe `funcionalidades/bienvenida`. Sesión, organización, identidad y canal remoto no están creados. La vigilancia usa WorkManager desde la app. |
| Puertos mínimos como traits | Hay `RepositorioHallazgos`, `Reloj` y `MotorDeteccion`. El resto de lecturas y preferencias son clases Kotlin. `MotorDeteccion` no está en la lista mínima del prompt; [ADR 0012](../arquitectura/decisiones/0012-puerto-motor-deteccion.md) lo añade. |
| Doce casos de uso | Tres: ejecutar revisión, obtener resumen, listar hallazgos. |
| Adaptadores implementan puertos y no dependen de la interfaz | Los adaptadores no dependen de Compose. Sí dependen de `core/puente-nucleo` para los modelos. |
| Un archivo, una responsabilidad; ~300 líneas | Los archivos actuales de UI y puente están por debajo de ese tamaño. `dominio/src/lib.rs` concentra `evaluar` y las reglas. |
| Llamar al núcleo fuera del hilo principal | `PuenteNucleo` usa `Dispatchers.Default`. `RecolectorObservacion.recolectar` usa `Dispatchers.IO`. |
| Persistencia de la revisión | DataStore guarda la revisión para la UI, ahora con `appsConAccesosSensibles`. El repositorio Rust es memoria de proceso y no se rellena al arrancar. |
| JNI legado solo hasta cubrir el lote | UniFFI ya expone la revisión. `libqhawak.so` no exporta `Java_pe_qapaq_qhawak_*`. `clasificar_lote` sigue en Rust y no cruza JNI. JNA carga `libjnidispatch.so` por JNI. No hay `Motor.kt`. |

## Puente y datos

| Ficha o regla | Código |
| --- | --- |
| Ningún conteo escrito a mano | Los números de Inicio salen de `ResumenPuente`. Las capturas Paparazzi sí fijan 1, 7 y 0 como datos de prueba. |
| Gravedad y conteos llegan del núcleo | Inicio usa urgentes, por revisar, reconocidos, incompleta y apps con accesos sensibles del resumen. |
| Datos falsos solo en pruebas, previas y desarrollo | `ObservacionFalsa` es una constante. Las capturas de Inicio construyen `InicioEstado` a mano. Inicio en la app revisa el perfil real. |
| P11 no se abre hasta la tabla de señales | La pantalla existe. `abre_alerta_espia` sigue en `false`, así que ningún hallazgo la abre. Sin contacto configurado, el botón de ayuda permanece oculto. |
| Resumen del puente | `ResumenFfi` / `ResumenPuente` incluyen `apps_con_accesos_sensibles` y `categorias_accesos_comprobadas`. |

## Correcciones de la sección 2

La corrección de contadores (Inicio y Hallazgos leen el mismo dato) sigue abierta: Hallazgos no muestra números. P02 y P03 ya existen; P12 y P13 no. El texto de P02 y P03 no promete un envío que el adaptador todavía no hace.

## Documentos previos que ya no describen el código

Estos archivos siguen en `docs/` y describen sobre todo la app 0.1.0:

- `docs/arquitectura.md` (C4 de la app 0.1.0)
- `docs/adr/0002-motor.md` (clasificador JNI anterior)

`docs/requisitos.md` conserva FN de la revisión local. P06–P13 aún no están implementadas como fichas de diseño.
