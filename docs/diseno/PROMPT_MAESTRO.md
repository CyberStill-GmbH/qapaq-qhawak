# Qapaq Qhawak: prompt maestro para construir la app Android

Eres el agente principal. Vas a construir en Kotlin y Rust las 13 pantallas móviles de Qapaq Qhawak, una app que revisa la seguridad del teléfono (apps, permisos sensibles y configuraciones de riesgo). Un subagente documentará el diseño y la experiencia mientras tú construyes.

**Alcance:** solo la app Android. No construyas ningún portal web, consola ni backend.

## 1. Referencias visuales

- Tablero: `docs/diseno/referencia/tablero-completo.png`
- Una imagen por pantalla: `docs/diseno/referencia/pantallas/NN-nombre.png`

Abre la imagen de cada pantalla antes de escribir su código. Si no puedes ver imágenes, dilo y detente.

Orden de prioridad cuando algo no coincida:
1. Las correcciones de la sección 2.
2. La ficha de la pantalla (sección 8), que manda en textos y comportamiento.
3. La imagen, que manda en composición, jerarquía, color y espaciado.

La imagen fue generada y tiene letras e iconos deformados. No copies sus defectos. Tampoco dibujes la hora, la señal ni la batería: son la barra de estado del sistema.

## 2. Correcciones a la imagen

| En la imagen | Qué hacer |
|---|---|
| Inicio dice 0 reconocidos y Hallazgos dice 3 | Ambos leen el mismo dato del núcleo. Ningún contador va escrito a mano. |
| Bienvenida muestra 3 puntos, pero solo hay 2 páginas diseñadas | Tantos puntos como páginas reales. No inventes una tercera. |
| "Tus datos... no se comparte sin tu acción" contradice el envío a la organización | Ese texto es solo para la versión personal. La gestionada usa el texto alterno de P02. |
| Título "Vincular con mi organización)" | Sin el paréntesis. |
| "Ver más recomendacións", "recomendanos" | "Ver más recomendaciones", "recomendamos". |
| La lámina 13 se llama "Generar código / QR" | La app **no genera** códigos: los ingresa o los escanea. |
| Ajustes no tiene acceso a "Mi organización" | En la versión gestionada, agrega esa fila con el mismo componente. |

**Destinos sin diseño:** centro de avisos (campana), lista de apps por categoría, subpantallas de Ajustes (Avisos, Apps reconocidas, Privacidad, Acerca de), ayuda de inicio de sesión y "Ver más recomendaciones". No los diseñes por tu cuenta. Declara la ruta, muestra una pantalla provisional con título y botón atrás, y anótalos en `docs/diseno/pendientes.md`.

## 3. Reglas de trabajo

1. **Primero mira el repositorio.** Lee `AGENTS.md`, la estructura, Gradle, Cargo y el código existente. Reutiliza lo que ya funciona y respeta nombres y versiones.
2. **Empieza en modo plan.** Presenta el mapa entre lo existente y la estructura de la sección 4, los archivos que crearás o moverás, los riesgos y las decisiones abiertas. **Espera mi aprobación antes de escribir código.**
3. No muevas, renombres ni borres código existente fuera del plan aprobado.
4. Trabaja una pantalla a la vez. No pases a la siguiente sin cumplir la sección 9.
5. No agregues dependencias sin justificar por qué no basta lo que ya hay.
6. No presentes datos simulados como reales. Los datos falsos viven solo en pruebas, vistas previas y variantes de desarrollo.
7. Si no puedes compilar o probar algo, dilo. No afirmes que funciona.
8. Agrega a `AGENTS.md` un resumen corto de las reglas de arquitectura y diseño, sin borrar lo que ya contiene.

## 4. Arquitectura hexagonal modular

El dominio y los casos de uso viven **solo en Rust**. Kotlin aporta la interfaz (adaptador de entrada) y el acceso a Android, red y almacenamiento (adaptadores de salida). La unión se hace con UniFFI, salvo que el repositorio ya use otro mecanismo.

```text
android/
  app/                         arranque, inyección, grafo de navegación, variantes
  core/
    diseno/                    tokens, tema, componentes, iconos
    navegacion/                contratos de rutas
    puente-nucleo/             único módulo que conoce UniFFI; traduce modelos
    pruebas/                   datos falsos y utilidades de prueba
  funcionalidades/
    bienvenida/                P01-P03
    sesion/                    P04
    inicio/                    P05
    hallazgos/                 P06, P09, P10, P11
    accesos/                   P07
    ajustes/                   P08
    organizacion/              P12, P13
  adaptadores/
    sistema-android/           apps, permisos, origen, accesos a Ajustes
    almacenamiento/            persistencia local
    identidad/                 Entra ID y credenciales corporativas
    organizacion-remota/       vinculación y envío de resultados
    vigilancia/                revisión en segundo plano y notificaciones
nucleo/                        workspace de Cargo
  crates/
    dominio/                   entidades, reglas, gravedad, errores
    aplicacion/                casos de uso y puertos (traits)
    puente-ffi/                exposición UniFFI, sin lógica
docs/
```

Dentro de cada funcionalidad:

```text
hallazgos/
  lista/      ListaHallazgosRuta.kt  ListaHallazgosPantalla.kt
              ListaHallazgosViewModel.kt  ListaHallazgosEstado.kt
  detalle/    ...
  guia/       ...
  alerta/     ...
  componentes/   solo los que usan varias pantallas de este módulo
```

**Dependencias permitidas**
- `dominio` no depende de nada del proyecto. `aplicacion` depende de `dominio`. `puente-ffi` depende de ambos.
- `funcionalidades/*` dependen de `core/*`. Nunca de otra funcionalidad ni de un adaptador.
- `adaptadores/*` implementan los puertos. Nunca dependen de la interfaz.
- Solo `app` conoce todos los módulos y los conecta.

**Puertos de salida mínimos:** `InventarioApps`, `EstadoPermisos`, `RepositorioHallazgos`, `RepositorioPreferencias`, `ProveedorIdentidad`, `CanalOrganizacion`, `Reloj`.

**Casos de uso mínimos:** `EjecutarRevision`, `ObtenerResumen`, `ListarHallazgos`, `ObtenerDetalle`, `ReconocerHallazgo`, `VolverAComprobar`, `ListarAccesosPorCategoria`, `CambiarVigilancia`, `IniciarSesion`, `VincularOrganizacion`, `DesvincularOrganizacion`, `ObtenerEstadoVinculacion`.

**Orden de archivos**
- Un archivo, una responsabilidad. Si pasa de unas 300 líneas, revisa si debe dividirse.
- Prohibidas carpetas `utils`, `helpers`, `misc` o `varios`.
- No crees módulos vacíos: créalos cuando tengan contenido.
- Las pruebas reflejan la ruta de lo que prueban.

**Rust:** sin `unwrap` ni `expect` fuera de pruebas, errores tipados y ningún pánico cruza el puente. Llama al núcleo fuera del hilo principal.

## 5. Interfaz en Kotlin

- Jetpack Compose y Material 3 con tema propio. Flujo unidireccional: el `ViewModel` expone un `StateFlow` de estado inmutable y recibe acciones.
- Separa `Ruta` (conecta ViewModel y navegación) de `Pantalla` (recibe estado y funciones; se puede previsualizar).
- Ninguna regla de negocio en composables ni ViewModels: la gravedad y los conteos llegan del núcleo.
- Todo texto visible en `strings.xml`, con plurales ("1 hallazgo", "2 hallazgos"). Fechas según el idioma del teléfono.
- Variantes de producto `personal` y `gestionada`. Lo marcado "solo gestionada" no se compila ni navega en `personal`.

## 6. Sistema de diseño

Constrúyelo antes que las pantallas, en `core/diseno`. Ninguna pantalla usa colores, tamaños o radios sueltos.

**Carácter:** seguridad sobria y tranquila. Fondo azul casi negro, verde menta solo para la acción principal y lo activo, rojo solo para riesgo real. Tema oscuro único.

| Token | Valor | Uso |
|---|---|---|
| `fondo` | `#00101B` | Fondo general |
| `barraNavegacion` | `#01121D` | Barra inferior |
| `superficie` | `#0C222F` | Tarjetas |
| `superficieCampo` | `#11242F` | Campos de texto |
| `borde` | `#1E3542` | Contorno de tarjetas y divisores |
| `primario` | `#00E8B1` | Botón principal, activo, interruptor |
| `sobrePrimario` | `#00101B` | Texto sobre primario |
| `textoPrincipal` | `#FFFFFF` | Títulos y valores |
| `textoSecundario` | `#A9B8C3` | Descripciones |
| `peligro` | `#FF5A55` | Icono, borde y texto de riesgo |
| `superficiePeligro` | `#381A21` | Tarjeta urgente |
| `fondoAlerta` | `#160F15` | Fondo de P11 |
| `advertencia` | `#FFC83D` | Precaución |
| `informacion` | `#6CB5DE` | Informativos |

**Tipografía:** sans geométrica con licencia libre; por defecto Outfit para títulos y la fuente del sistema para el resto. Título de portada 28 sp seminegrita, título de pantalla 22, título de sección 18, título de fila 16 media, cuerpo 14, etiqueta 12. Nada menor a 12 sp.

**Medidas:** base de 4 dp, margen lateral 20, separación entre tarjetas 12 a 16, relleno interno 16. Radios: tarjeta 12, botón 12, pastilla completa. Botón de 56 dp; área táctil mínima de 48 × 48 dp. Tarjetas con borde de 1 dp y sin sombra.

**Componentes:** `BotonPrincipal`, `BotonContorno`, `BotonClaro`, `BotonPeligroContorno`, `TarjetaEstado` (urgente, neutra, correcta), `TarjetaMetrica`, `FilaNavegable`, `GrupoFilas`, `FilaInterruptor`, `SelectorSegmentado`, `PastillasFiltro`, `PestanasSubrayadas`, `CampoTexto`, `ListaPasos`, `BloqueExplicacion`, `BarraSuperior`, `BarraNavegacion`, `IndicadorPaginas`, `AvisoInformativo`, `EstadoVacio`, `EstadoError`, `EstadoCargando`.

**Iconos:** una sola familia de línea, trazo uniforme. Logo e ilustraciones como `VectorDrawable`. Si el repositorio tiene los archivos oficiales de marca, úsalos; si no, deja un recurso provisional y anótalo como pendiente.

**Movimiento:** 150 a 300 ms, para explicar cambios de estado y no para decorar. Respeta la opción del sistema de quitar animaciones. Las alertas no parpadean ni tiemblan.

**Accesibilidad:** WCAG 2.2 AA, fuente al 200 % sin cortes, orden correcto en TalkBack, y la gravedad siempre con icono y texto además del color.

**Adaptación:** contenido desplazable, botones inferiores siempre alcanzables, respeto de áreas del sistema y del teclado. Verifica en 360 × 640 y 412 × 915 dp.

## 7. Flujo de la experiencia

```mermaid
flowchart TD
  S[P01 Splash] --> D{Primera vez}
  D -->|Sí| B[P02 Bienvenida]
  D -->|No, personal| I[P05 Inicio]
  D -->|No, gestionada con sesión| I
  D -->|No, gestionada sin sesión| L[P04 Inicio de sesión]
  B -->|Personal| I
  B -->|Gestionada| G[P03 Versión gestionada]
  G --> L
  L --> I
  I --> H[P06 Hallazgos]
  I --> A[P07 Apps y accesos]
  I --> J[P08 Ajustes]
  H -->|Hallazgo común| T[P09 Detalle]
  H -->|Posible software espía| E[P11 Alerta]
  T --> R[P10 Guía]
  R -->|Volver a comprobar| T
  J -->|Solo gestionada| O[P12 Mi organización]
  O -->|Sin vincular| V[P13 Vincular]
  V --> O
```

- Las cuatro pestañas conservan su estado y su desplazamiento. Tocar la pestaña activa vuelve a su raíz.
- Atrás desde otra pestaña lleva a Inicio; desde Inicio, sale. Tras la bienvenida o el inicio de sesión no se vuelve a ellos.
- Tocar un aviso del sistema abre el hallazgo, con Hallazgos como pantalla anterior.
- Las pantallas con datos contemplan: cargando, contenido, vacío, error y permiso faltante.

## 8. Prompts por pantalla

Cada ficha se usa junto con las secciones 1 a 7.

### P01. Splash
**Referencia:** `01-splash.png` · **Módulo:** `bienvenida/splash`

**Diseño:** fondo `fondo`. En el centro, algo por encima de la mitad, el escudo blanco con lupa y ojo, y su esquina superior derecha en `primario`. Debajo, "Qapaq Qhawak" en título de portada y "Seguridad del dispositivo para el equipo de Bank Plus" en secundario, a dos líneas. En el tercio inferior, una onda fina verde que se desvanece hacia los lados. Al pie, el logo de Financiera Qapaq.

**Interacción:** usa la API SplashScreen de Android y continúa con esta composición sin salto visible. Dura lo que tarde en cargar el estado inicial, sin espera artificial. Decide el destino según la sección 7.

**Estados:** cargando; error de arranque con mensaje y "Reintentar".

**Aceptación:** sin destello blanco; una sola pantalla de marca visible para el usuario.

### P02. Bienvenida
**Referencia:** `02-bienvenida-1.png` · **Módulo:** `bienvenida/presentacion`

**Diseño:** ilustración de un teléfono oscuro con escudo verde en la parte superior. Título centrado "Bienvenido a Qapaq Qhawak". Tres filas con icono verde en círculo oscuro, título y descripción:
- **Qué revisa:** "Apps, permisos sensibles y configuraciones de riesgo."
- **Qué no puede ver:** "Tus fotos, mensajes, archivos o contenido personal."
- **Tus datos (personal):** "La información se queda en este teléfono y no se comparte sin tu acción."
- **Tus datos (gestionada):** "Algunos resultados se envían a tu organización. En la siguiente pantalla verás cuáles."

Indicador de páginas y "Continuar" fijos abajo.

**Interacción:** "Continuar" o deslizar avanza. En `personal` hay una sola página: oculta el indicador y ve a Inicio. No pidas permisos aquí.

**Estados:** solo contenido.

**Aceptación:** lo que promete el texto coincide con lo que hace esa variante; no reaparece una vez completada.

### P03. Versión gestionada (solo gestionada)
**Referencia:** `03-bienvenida-gestionada.png` · **Módulo:** `bienvenida/gestionada`

**Diseño:** ilustración de un edificio con escudo verde. Título "Versión gestionada por tu organización". Texto: "En esta versión, algunos resultados se envían a la consola de seguridad de Financiera Qapaq para la gestión de riesgos." Tarjeta con icono de información, "Qué se envía" y tres viñetas:
- Resultados de análisis (hallazgos)
- Estado de riesgos y configuración
- Información básica del dispositivo (modelo, versión de Android, ID)

Indicador en la última página y "Continuar".

**Interacción:** "Continuar" guarda la versión del aviso mostrado y la fecha, y abre Inicio de sesión. Deslizar o atrás regresa a P02.

**Estados:** contenido; error al guardar, sin avanzar.

**Aceptación:** la lista sale de la misma fuente que P12 y coincide con los campos que el adaptador envía de verdad. No se envía nada antes de esta pantalla.

### P04. Inicio de sesión (solo gestionada)
**Referencia:** `04-inicio-sesion.png` · **Módulo:** `sesion`

**Diseño:** logo, "Qapaq Qhawak" y "Bank Plus · Financiera Qapaq" centrados. Texto "Inicia sesión con tu cuenta corporativa". Botón blanco "Continuar con Entra ID" con el logo de Microsoft según sus pautas de marca. Separador "o". Botón de contorno "Usar credenciales corporativas". Campos "Usuario corporativo" (icono de persona) y "Contraseña" (candado y ojo). Botón verde "Ingresar". Enlace "¿Necesitas ayuda?".

**Interacción:** Entra ID es el camino principal, con MSAL o navegador del sistema; nunca un WebView propio. "Usar credenciales corporativas" despliega los dos campos e "Ingresar"; la imagen muestra ese estado abierto. El ojo alterna la visibilidad. "Siguiente" pasa a contraseña y "Listo" envía. "Ingresar" se activa con ambos campos llenos.

**Estados:** inicial, desplegado, enviando (sin doble envío), credenciales incorrectas, sin conexión, cancelado por el usuario (sin mensaje de error), cuenta sin acceso.

**Aceptación:** la contraseña no se guarda, no aparece en registros y se borra del estado al terminar. **No envíes estas credenciales a Entra ID mediante ROPC.** Hasta que yo defina qué servicio las valida, el puerto solo tiene un adaptador falso de desarrollo y el botón se oculta en publicación.

### P05. Inicio
**Referencia:** `05-inicio.png` · **Módulo:** `inicio`

**Diseño:** encabezado con logo, nombre, "Bank Plus · Financiera Qapaq" y campana con punto verde si hay avisos sin leer. Luego:
1. `TarjetaEstado` urgente, con triángulo rojo: "1 hallazgo urgente" y "Requiere tu atención".
2. Tarjeta con reloj: "Última revisión" y "Hoy, 16 dic 2026 · 09:41".
3. Tres métricas de igual ancho y alto: "Apps con accesos sensibles" (verde), "Hallazgos por revisar" (ámbar) y "Reconocidos" (escudo). Número en 22 sp, etiqueta debajo.
4. "Revisar ahora", ancho completo.
5. Barra inferior: Inicio, Hallazgos, Apps y accesos, Ajustes.

**Interacción:** la tarjeta urgente abre el hallazgo si es uno, o Hallazgos si son varios. Las métricas abren Apps y accesos, Hallazgos en "Por revisar" y Hallazgos en "Reconocidos". "Revisar ahora" muestra el avance en el mismo botón, permite navegar mientras corre y no inicia dos revisiones.

**Estados:** nunca revisado ("Aún no has revisado este teléfono"), revisando, con urgentes, sin urgentes (tarjeta verde "Sin hallazgos urgentes"), revisión incompleta y error que conserva el último resultado.

**Aceptación:** nunca dice "tu teléfono es seguro", solo lo que se revisó; los números coinciden con P06 y P07; con fuente al 200 % las métricas se apilan.

### P06. Hallazgos
**Referencia:** `06-hallazgos.png` · **Módulo:** `hallazgos/lista`

**Diseño:** título "Hallazgos" y campana. Pastillas "Por revisar (1)", "Informativos (2)" y "Reconocidos (3)", con la activa en verde y desplazamiento horizontal si no caben. Sección "1 hallazgo por revisar" con tarjeta de borde rojo tenue: "App de origen desconocido" / "Podría ser riesgosa." Sección "Informativos (2)" con filas agrupadas e icono azul: "Superposición de pantalla" / "Una app puede mostrarse sobre otras." y "Accesibilidad activa" / "Una app tiene permisos de accesibilidad."

**Interacción:** "Por revisar" muestra también los informativos debajo, como en la imagen; las otras dos filtran solo su grupo. Orden: gravedad y luego fecha. Tocar una fila abre P09, o P11 si es posible software espía. Deslizar hacia abajo revisa de nuevo.

**Estados:** cargando, contenido, vacío por filtro ("No tienes hallazgos por revisar"), nunca revisado, error.

**Aceptación:** toda la fila es tocable; volver del detalle conserva filtro y posición; los contadores cambian al instante cuando algo se reconoce.

### P07. Apps y accesos
**Referencia:** `07-apps-accesos.png` · **Módulo:** `accesos`

**Diseño:** título "Apps y accesos", campana y subtítulo "Apps con permisos sensibles en tu teléfono." Un `GrupoFilas` con icono de línea, nombre, cantidad y flecha: Accesibilidad, Notificaciones, Administración del dispositivo, Superposición de pantalla, Cámara, Micrófono y Ubicación. Los nombres largos pasan a dos líneas; no se comprimen.

**Interacción:** cada fila abre la lista de apps de esa categoría (destino pendiente). La cantidad es de apps distintas con el acceso **concedido**, no solo declarado.

**Estados:** cargando, contenido, categoría en 0 (visible y atenuada), categoría que Android no permite comprobar ("No comprobable" en vez de 0), error.

**Aceptación:** "7 apps" en Inicio cuenta apps únicas, por lo que no tiene que ser la suma de estas filas. TalkBack lee "Cámara, 5 apps".

### P08. Ajustes
**Referencia:** `08-ajustes.png` · **Módulo:** `ajustes`

**Diseño:** título "Ajustes" y campana. Tarjetas separadas con icono, título y descripción:
- **Vigilancia continua**, con interruptor: "Revisa cambios y nuevas apps en segundo plano."
- **Avisos:** "Cómo y cuándo te notificamos."
- **Apps reconocidas:** "Gestiona las apps que ya validaste."
- **Mi organización** (solo gestionada): "Vinculación y datos que se envían."
- **Privacidad:** "Qué revisa la app y cómo se usan tus datos."
- **Acerca de:** "Versión, licencias y soporte."

**Interacción:** toda la fila de vigilancia cambia el interruptor. Al activarla se explica y se pide el permiso de notificaciones si hace falta; si se rechaza, la vigilancia sigue y se indica que no habrá avisos. "Mi organización" abre P12; las demás, destinos pendientes.

**Estados:** activa, inactiva, limitada por el ahorro de batería, administrada por la organización (bloqueada y explicada, si la política existe).

**Aceptación:** el interruptor refleja el trabajo realmente programado. No prometas detección inmediata: Android decide cuándo corre el trabajo periódico.

### P09. Detalle del hallazgo
**Referencia:** `09-detalle-hallazgo.png` · **Módulo:** `hallazgos/detalle`

**Diseño:** barra con atrás y título centrado "Detalle del hallazgo". Tarjeta roja con triángulo, "App de origen desconocido" y "Gravedad: Alta". Agrega el nombre y el icono de la app afectada, que en la imagen faltan. Tres `BloqueExplicacion` separados por líneas:
- **Qué se vio:** "Se detectó una aplicación instalada fuera de la tienda oficial."
- **Por qué importa** (ámbar): "Podría tener funciones ocultas, acceder a tus datos o controlar el dispositivo."
- **Qué no se pudo comprobar:** "No se puede confirmar su finalidad ni quién la instaló."

Abajo, "Resolver" (verde) y "Reconozco esta app" (contorno).

**Interacción:** "Resolver" abre P10. "Reconozco esta app" pide confirmación ("Dejaremos de marcarla mientras no cambie"), la mueve a Reconocidos, vuelve a la lista y ofrece "Deshacer". Si después cambian su firma o sus permisos, vuelve a "Por revisar".

**Estados:** cargando, abierto, reconocido (con "Volver a marcar para revisar"), resuelto, app ya no instalada, error.

**Aceptación:** la tarjeta usa el color de la gravedad real; las tres explicaciones vienen del núcleo según el tipo de hallazgo.

### P10. Guía para resolver
**Referencia:** `10-guia-resolver.png` · **Módulo:** `hallazgos/guia`

**Diseño:** barra "Guía para resolver". Encabezado con icono verde y "Desinstalar la aplicación". Pestañas subrayadas "Android (general)", "Samsung" y "Xiaomi". `ListaPasos` numerada y unida por una línea:
1. Abre **Ajustes** en tu teléfono.
2. Ve a **Apps** o **Aplicaciones**.
3. Busca la app sospechosa y selecciona **Desinstalar**.
4. Confirma la desinstalación.

"Abrir Ajustes" (verde), aviso "Cuando termines, vuelve a Qhawak y realiza una nueva comprobación." y "Volver a comprobar" (contorno verde).

**Interacción:** preselecciona la pestaña según el fabricante. "Abrir Ajustes" va a la ficha de esa app y, si falla, a los ajustes generales. "Volver a comprobar" revisa solo ese hallazgo: si se resolvió, lo confirma y ofrece volver a Hallazgos; si no, explica qué sigue presente.

**Estados:** contenido, comprobando, resuelto, sigue presente, no se pudo abrir Ajustes.

**Aceptación:** los pasos son datos por tipo de hallazgo y fabricante, no texto fijo en la pantalla. Marca como "sin verificar" los de Samsung y Xiaomi que no se hayan probado en un equipo real.

### P11. Alerta de software espía
**Referencia:** `11-alerta-software-espia.png` · **Módulo:** `hallazgos/alerta`

**Diseño:** la única pantalla con fondo `fondoAlerta`. Botón atrás. Icono rojo de espía (sombrero y lentes) entre cuatro esquinas de enfoque. Título "Posible software espía detectado" y texto "Se identificaron indicadores de software espía en tu dispositivo." Tarjeta roja "Importante":
- "Desinstalarlo podría alertar a quien lo instaló."
- "Te recomendamos pedir ayuda al equipo de Seguridad de la empresa antes de actuar."

Botón blanco "Pedir ayuda ahora" con teléfono y contorno "Ver más recomendaciones". El borde rojo del marco en la imagen es de la lámina: no lo dibujes.

**Interacción:** "Pedir ayuda ahora" muestra el contacto configurado y sugiere usar otro teléfono de confianza, porque este podría estar vigilado; llama solo si la persona lo confirma. No ofrece desinstalar.

**Estados:** contenido; sin contacto configurado (oculta el botón y destaca las recomendaciones). En `personal` el segundo punto dice "Te recomendamos pedir ayuda a alguien de confianza antes de actuar."

**Aceptación:** siempre "posible", nunca una afirmación; sin vibración, sonido ni animación alarmante. La notificación en pantalla bloqueada es neutra ("Tienes un aviso de Qapaq Qhawak"). La pantalla no aparece en capturas ni en apps recientes.

### P12. Mi organización (solo gestionada)
**Referencia:** `12-mi-organizacion.png` · **Módulo:** `organizacion/estado`

**Diseño:** barra "Mi organización". Tarjeta con círculo de verificación verde, "Vinculado" y "Financiera Qapaq". Tarjeta "Qué se envía a la organización" con viñetas verdes: "Resultados de análisis y hallazgos", "Estado de riesgos y configuraciones", "Información del dispositivo (modelo, versión de Android, ID)". Tarjeta "Último envío" con fecha y hora. Botón de contorno rojo con papelera "Desvincular del organización", corregido a "Desvincular de la organización".

**Interacción:** la tarjeta "Vinculado" no tiene destino diseñado: quita la flecha. Desvincular pide confirmación, explica qué deja de enviarse y que lo ya enviado puede permanecer en la organización; luego pasa a "Sin vincular".

**Estados:** cargando, vinculado, sin vincular (acción a P13), nunca enviado, envío pendiente sin conexión, último envío fallido, desvinculando, error al desvincular.

**Aceptación:** "Último envío" cambia solo cuando el servidor confirma; después de desvincular no se envía nada más.

### P13. Vincular con mi organización (solo gestionada)
**Referencia:** `13-vincular-codigo-qr.png` · **Módulo:** `organizacion/vincular`

**Diseño:** barra "Vincular con mi organización". `SelectorSegmentado` "Con código" / "Con QR". Texto "Ingresa el código de vinculación que te proporcionó tu organización." Campo con el código en letra grande y espaciada. Botón "Vincular". Debajo, ilustración tenue de portátil y teléfono, que se oculta si falta espacio o sale el teclado.

**Interacción con código:** formato `QPAQ-XXXX-XXXX`, mayúsculas automáticas, guiones automáticos y pegado aceptado. `QPAQ-7F3K-92MD` es solo un ejemplo: el campo empieza vacío. "Vincular" se activa con el formato completo.

**Interacción con QR:** visor con marco dentro de la misma pantalla. Pide la cámara solo al elegir esta opción y la libera al salir. Antes de vincular, muestra el nombre de la organización y pide confirmar.

**Estados:** vacío, incompleto, enviando, código inválido, vencido, ya usado, sin conexión, permiso de cámara rechazado (ofrece usar el código), QR ajeno, éxito.

**Aceptación:** el contenido del QR se trata como no confiable y nunca se abre como enlace; el formato se valida en Rust; al terminar vuelve a P12 y no deja P13 en el historial.

## 9. Criterios para dar por terminada una pantalla

- Compila en las variantes que correspondan, sin advertencias nuevas; `cargo clippy`, `cargo test`, lint y pruebas de Android pasan.
- Tiene vistas previas de sus estados principales y pruebas del ViewModel.
- Tiene captura automática comparada con la referencia. Enumera las diferencias; no se exige igualdad de píxeles.
- Todos sus botones hacen lo que dice la ficha.
- Cumple accesibilidad, 360 dp de ancho y fuente al 200 %.
- No rompe las dependencias de la sección 4.
- El subagente documentó la pantalla.

## 10. Subagente de documentación

Lánzalo con este encargo al terminar el sistema de diseño y después de cada pantalla aprobada. Puede trabajar mientras avanzas con la siguiente.

> Eres el documentador de diseño, frontend y experiencia de usuario de Qapaq Qhawak. Lee `docs/diseno/PROMPT_MAESTRO.md`, las imágenes de referencia y el código real de la pantalla indicada. **Escribe solo dentro de `docs/`** y no edites `PROMPT_MAESTRO.md` ni `referencia/`. Documenta lo que el código hace, no lo que debería hacer. Si difiere de la ficha, regístralo en `docs/diseno/desviaciones.md` y avisa al agente principal; no lo corrijas tú. Cita rutas de archivos y no inventes pruebas con usuarios, métricas ni resultados. Escribe en español claro y usa Mermaid para los diagramas.

```text
docs/
  README.md                        índice
  arquitectura/
    contexto-y-contenedores.md     modelo C4, niveles 1 y 2
    modulos-y-dependencias.md      componentes, puertos y adaptadores
    puente-kotlin-rust.md          contratos, hilos y errores
    decisiones/NNNN-titulo.md      registros de decisión (ADR)
  diseno/
    sistema-de-diseno.md           tokens, tipografía, componentes y variantes
    accesibilidad.md               revisión WCAG 2.2 AA
    contenido-y-tono.md            guía de textos y glosario
    pendientes.md
    desviaciones.md
    pantallas/PNN-nombre.md
  experiencia/
    mapa-de-navegacion.md          arquitectura de información
    flujos-de-usuario.md           recorridos con caminos alternos y errores
    interacciones.md               gestos, respuestas, tiempos y movimiento
    revision-heuristica.md         heurísticas de Nielsen, con gravedad
  calidad/
    trazabilidad.md                pantalla > caso de uso > puerto > prueba
```

Cada `pantallas/PNN-nombre.md` contiene: propósito y tarea del usuario; captura y referencia; anatomía y componentes; diagrama de estados; tabla de interacciones (acción, respuesta, destino, error); datos y casos de uso; accesibilidad; criterios de aceptación en formato Dado / Cuando / Entonces; archivos involucrados.

## 11. Límites de Android y seguridad

- Ver todas las apps instaladas puede requerir `QUERY_ALL_PACKAGES`, restringido en Google Play. Propón la opción en el plan y regístrala como ADR.
- Android no permite conocer todos los accesos de otras apps en todas las versiones. Comprueba cada categoría con la documentación oficial. Lo no verificable se muestra como tal, nunca como "sin riesgo".
- Instalar fuera de la tienda no prueba malicia. La gravedad combina señales, y cada regla queda documentada y probada en Rust.
- Pide cada permiso en el momento de usarlo, con explicación previa.
- Secretos cifrados con Android Keystore. Nada sensible en registros, copias de seguridad ni repositorio.

## 12. Orden de ejecución

1. **Plan:** inspección, mapa, riesgos y decisiones. Detente y espera aprobación.
2. **Base:** módulos necesarios, sistema de diseño, navegación y puente con un caso de uso de extremo a extremo. Lanza al documentador.
3. **Recorrido principal:** P05, P06, P09, P10.
4. **Resto del uso diario:** P07, P08, P11.
5. **Entrada:** P01, P02, P03, P04.
6. **Organización:** P12, P13.
7. **Cierre:** recorrido completo en ambas variantes, revisión de dependencias y documentación al día.

Al final de cada fase informa en pocas líneas: qué quedó hecho, qué probaste y con qué resultado, qué difiere de la referencia y qué necesitas que yo decida. Espera mi visto bueno para seguir.
