# Mapa de navegación

Arquitectura de información que el código ofrece hoy. El flujo completo de P01–P13 del prompt maestro no está en el `NavHost`. P01 se muestra al arrancar, fuera del grafo. P02, P03 y P05 a P11 ya son pantallas de diseño. P04, P12 y P13 siguen ausentes.

Fuentes: `android/app/src/main/java/pe/qapaq/qhawak/MainActivity.kt`, `android/core/navegacion/src/main/java/pe/qapaq/qhawak/core/navegacion/Rutas.kt`, `android/funcionalidades/inicio/`, pantallas provisionales de hallazgos, accesos y ajustes.

## Grafo actual

El lanzador es `MainActivity`. P01 se muestra encima mientras se conoce el destino. Si la bienvenida no se ha visto, el grafo empieza en `bienvenida` y, en `gestionada`, sigue `bienvenida-gestionada`. Si ya se vio, empieza en `inicio`. La barra inferior permanece visible en las cuatro pestañas y se oculta en splash, bienvenida y los destinos que no son pestaña.

```mermaid
flowchart TD
    arranque["Arranque de la APK"] --> inicio["inicio<br/>P05 Inicio"]
    inicio --- hallazgos["hallazgos<br/>Hallazgos provisional"]
    inicio --- accesos["accesos<br/>Apps y accesos provisional"]
    inicio --- ajustes["ajustes<br/>Ajustes provisional"]
    hallazgos --- accesos
    hallazgos --- ajustes
    accesos --- ajustes
    inicio -->|"campana"| avisos["provisional/Avisos"]
    inicio -->|"un urgente"| detalle["provisional/Detalle del hallazgo"]
    inicio -->|"varios urgentes"| hallazgos
    inicio -->|"métrica apps"| accesos
    inicio -->|"métrica por revisar"| porRevisar["provisional/Hallazgos por revisar"]
    inicio -->|"métrica reconocidos"| reconocidos["provisional/Reconocidos"]
    avisos -->|"atrás"| inicio
    detalle -->|"atrás"| inicio
    porRevisar -->|"atrás"| inicio
    reconocidos -->|"atrás"| inicio
```

| Ruta | Constante | Pantalla | Qué puede hacer la persona |
| --- | --- | --- | --- |
| `inicio` | `Rutas.INICIO` | `InicioPantalla` | Ver marca, estado, métricas, revisar, abrir campana, tarjeta urgente y métricas. |
| `hallazgos` | `Rutas.HALLAZGOS` | `ListaHallazgosPantalla` | Filtrar, abrir un hallazgo y revisar de nuevo. |
| `detalle/{id}` | `Rutas.DETALLE` | `DetalleHallazgoPantalla` | Leer qué hacer, por qué importa y la evidencia; resolver o reconocer. |
| `guia/{id}` | `Rutas.GUIA` | `GuiaHallazgoPantalla` | Seguir los pasos, abrir Ajustes y volver a comprobar. |
| `accesos` | `Rutas.ACCESOS` | `AccesosProvisionalPantalla` | Leer el título y el aviso de pantalla provisional. |
| `ajustes` | `Rutas.AJUSTES` | `AjustesProvisionalPantalla` | Leer el título y el aviso de pantalla provisional. |
| `provisional/{titulo}` | `Rutas.PROVISIONAL` | `PantallaProvisional` | Leer el título del destino y volver atrás. |

Las etiquetas de la barra salen de `android/app/src/main/res/values/strings.xml`: Inicio, Hallazgos, Apps y accesos, Ajustes. Cada pestaña muestra icono y etiqueta. El índice activo sale de `Rutas.pestanas.indexOf(ruta)`. Si la ruta no está en esa lista, el índice queda en 0; en un provisional la barra no se muestra.

Al elegir una pestaña, `navigate` hace `popUpTo(inicio)` con `saveState`, `launchSingleTop` y `restoreState`. La métrica de apps usa la misma navegación de pestaña. Por revisar, reconocidos, avisos y el detalle de un urgente usan `nav.navigate` sin ese `popUpTo`.

## Recorrido de la persona en Inicio

```mermaid
flowchart TD
    abrir["Abre Qapaq Qhawak"] --> inicio["Pestaña Inicio"]
    inicio --> nunca{"¿Hay resumen en DataStore?"}
    nunca -->|No| vacio["Aún no has revisado este teléfono"]
    nunca -->|Sí| resumen["Tarjeta de estado, última revisión y métricas"]
    vacio --> revisar["Pulsa Revisar ahora"]
    resumen --> revisar
    revisar --> carga["Botón: Revisando este teléfono…"]
    carga --> ok{"¿La revisión termina bien?"}
    ok -->|Sí| resumen
    ok -->|No| error["Tarjeta de error; se conserva el último resultado si existía"]
    error --> revisar
    inicio --> campana["Campana → Avisos provisional"]
    inicio --> urgente{"Tarjeta urgente"}
    urgente -->|"un urgente"| det["Detalle provisional"]
    urgente -->|"varios"| hall["Pestaña Hallazgos provisional"]
    inicio --> apps["Métrica apps → pestaña Apps y accesos"]
    inicio --> pr["Métrica por revisar → provisional"]
    inicio --> rec["Métrica reconocidos → provisional"]
    inicio --> otras["Pestañas Hallazgos, Apps y accesos o Ajustes"]
```

El splash cubre el arranque y no forma parte del grafo. No hay sesión, P12 ni P13. `personal` abre Inicio tras la bienvenida. `gestionada` pasa por el aviso de organización. En `gestionada` debug, Inicio muestra además «Desarrollo».

## Relación con el flujo previsto

El prompt describe este flujo. En el código, P01 a P03 y P05 a P11 tienen pantalla propia. P04, P12 y P13 siguen ausentes.

```mermaid
flowchart TD
    S["P01 Splash"] --> D{"Primera vez"}
    D -->|Sí| B["P02 Bienvenida"]
    D -->|No| I["P05 Inicio"]
    B --> I
    I --> H["P06 Hallazgos"]
    I --> A["P07 Apps y accesos"]
    I --> J["P08 Ajustes"]
    H --> T["P09 Detalle"]
    H --> E["P11 Alerta"]
    T --> R["P10 Guía"]
    J --> O["P12 Mi organización"]
    O --> V["P13 Vincular"]
```

Hoy el arranque equivale a entrar en P05, sin P01 ni la decisión de primera vez. P06, P07 y P08 están representadas por pestañas provisionales. Los saltos de Inicio hacia detalle, por revisar, reconocidos y avisos caen en `PantallaProvisional`. P03, P04, P12 y P13, solo de `gestionada`, no tienen ruta.

## Destinos sin diseño

Tienen ruta provisional cuando Inicio los abre. El detalle está en [pendientes.md](../diseno/pendientes.md).

| Destino | Cómo se alcanza hoy |
| --- | --- |
| Centro de avisos | Campana de P05 → `provisional/Avisos` |
| Detalle del hallazgo | Tarjeta urgente con un solo urgente → `provisional/Detalle del hallazgo` |
| Hallazgos por revisar | Métrica de P05 → `provisional/Hallazgos por revisar` |
| Reconocidos | Métrica de P05 → `provisional/Reconocidos` |
| Lista de apps de una categoría | Sin ruta. P07 no existe. |
| Avisos, Apps reconocidas, Privacidad, Acerca de | Sin ruta. P08 no tiene filas. |
| Ayuda de inicio de sesión | Sin ruta. P04 no existe. |
| Ver más recomendaciones | Sin ruta. P11 no existe. |

## Atrás y salida

No hay `BackHandler` en `MainActivity`. El botón atrás del sistema usa la pila de Navigation Compose. `PantallaProvisional` también llama a `popBackStack`.

- En Inicio, si la pila solo tiene `inicio`, atrás cierra la actividad.
- En otra pestaña, la pila depende de cómo se navegó desde Inicio con `popUpTo(inicio)`.
- En un destino provisional, atrás vuelve a la pantalla anterior, normalmente Inicio.

## Estado entre pestañas

Inicio crea su `ViewModel` dentro del `composable` de la ruta `inicio`. Al salir de Inicio, Navigation puede destruir esa entrada según el `saveState` de la navegación por pestañas. Hallazgos, Apps y accesos y Ajustes no tienen `ViewModel`.

La revisión en curso vive en `InicioViewModel`. Si la persona cambia de pestaña mientras revisa, el código no muestra el avance en las otras pestañas. El botón de Inicio permanece deshabilitado al volver si el `ViewModel` sigue vivo y `cargando` es verdadero.

## Variantes

| Variante | Grafo | Diferencia visible |
| --- | --- | --- |
| `personalDebug` / `personalRelease` | Cuatro pestañas y destinos provisionales de Inicio | Sin texto «Desarrollo». Sin `INTERNET`. |
| `gestionadaDebug` | El mismo grafo | Texto «Desarrollo» en Inicio. Manifiesto con `INTERNET`. |
| `gestionadaRelease` | No se ensambla | Variante deshabilitada en `android/app/build.gradle.kts`. |
