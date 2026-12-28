# Mapa de navegación

Arquitectura de información que el código ofrece hoy. El flujo de P01–P13 del prompt maestro es el destino de fases posteriores; no está en el `NavHost`.

Fuentes: `android/app/src/main/java/pe/qapaq/qhawak/MainActivity.kt`, `android/core/navegacion/src/main/java/pe/qapaq/qhawak/core/navegacion/Rutas.kt`, pantallas provisionales de `android/funcionalidades/`.

## Grafo actual

El lanzador es `MainActivity`. El destino inicial es `inicio`. La barra inferior permanece visible en las cuatro rutas.

```mermaid
flowchart TD
    arranque["Arranque de la APK"] --> inicio["inicio<br/>Inicio provisional"]
    inicio --- hallazgos["hallazgos<br/>Hallazgos provisional"]
    inicio --- accesos["accesos<br/>Apps y accesos provisional"]
    inicio --- ajustes["ajustes<br/>Ajustes provisional"]
    hallazgos --- accesos
    hallazgos --- ajustes
    accesos --- ajustes
```

| Ruta | Constante | Pantalla | Qué puede hacer la persona |
| --- | --- | --- | --- |
| `inicio` | `Rutas.INICIO` | `InicioProvisionalPantalla` | Ver marca, estado de la última revisión guardada, error o carga, y pulsar «Revisar ahora» o «Reintentar». |
| `hallazgos` | `Rutas.HALLAZGOS` | `HallazgosProvisionalPantalla` | Leer el título y el aviso de pantalla provisional. |
| `accesos` | `Rutas.ACCESOS` | `AccesosProvisionalPantalla` | Leer el título y el aviso de pantalla provisional. |
| `ajustes` | `Rutas.AJUSTES` | `AjustesProvisionalPantalla` | Leer el título y el aviso de pantalla provisional. |
| `provisional/{titulo}` | `Rutas.PROVISIONAL` | Ninguna | La constante existe. El `NavHost` no tiene `composable` para ella. |

Las etiquetas de la barra son literales en `MainActivity`: Inicio, Hallazgos, Apps y accesos, Ajustes. El índice activo sale de `Rutas.pestanas.indexOf(ruta)`. Si la ruta no está en esa lista, el índice queda en 0.

Al elegir una pestaña, `navigate` hace `popUpTo(inicio)` con `saveState`, `launchSingleTop` y `restoreState`.

## Recorrido de la persona en esta fase

```mermaid
flowchart TD
    abrir["Abre Qapaq Qhawak"] --> inicio["Pestaña Inicio"]
    inicio --> nunca{"¿Hay resumen en DataStore?"}
    nunca -->|No| vacio["Aún no has revisado este teléfono"]
    nunca -->|Sí| resumen["Tarjeta de urgentes o sin urgentes y conteos"]
    vacio --> revisar["Pulsa Revisar ahora"]
    resumen --> revisar
    revisar --> carga["Revisando este teléfono"]
    carga --> ok{"¿La revisión termina bien?"}
    ok -->|Sí| resumen
    ok -->|No| error["Mensaje de error y Reintentar"]
    error --> revisar
    inicio --> otras["Cambia a Hallazgos, Apps y accesos o Ajustes"]
    otras --> texto["Lee el aviso provisional"]
    texto --> inicio
```

No hay splash, bienvenida, sesión, detalle, guía, alerta ni organización. `personal` y `gestionada` recorren el mismo grafo. En `gestionada` debug, Inicio muestra además «Desarrollo».

## Relación con el flujo previsto

El prompt describe este flujo. En el código, cada caja de P01–P13 está ausente o sustituida por una pestaña provisional.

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

Hoy el arranque equivale a entrar en la pestaña Inicio, sin P01 ni la decisión de primera vez. P05, P06, P07 y P08 están representadas por las cuatro rutas provisionales. P03, P04, P12 y P13, solo de `gestionada`, no tienen ruta.

## Destinos sin diseño

Siguen sin ruta navegable. El detalle está en [pendientes.md](../diseno/pendientes.md).

| Destino | Debería alcanzarse desde |
| --- | --- |
| Centro de avisos | Campana de las pestañas |
| Lista de apps de una categoría | Filas de Apps y accesos |
| Avisos, Apps reconocidas, Privacidad, Acerca de | Filas de Ajustes |
| Ayuda de inicio de sesión | P04 |
| Ver más recomendaciones | P11 |

## Atrás y salida

No hay `BackHandler` en `MainActivity`. El botón atrás del sistema usa la pila de Navigation Compose.

- En Inicio, si la pila solo tiene `inicio`, atrás cierra la actividad.
- En otra pestaña, la pila depende de cómo se navegó desde Inicio con `popUpTo(inicio)`.
- No hay pantallas hijas a las que volver.

## Estado entre pestañas

Inicio crea su `ViewModel` dentro del `composable` de la ruta `inicio`. Al salir de Inicio, Navigation puede destruir esa entrada según el `saveState` de la navegación por pestañas. Hallazgos, Apps y accesos y Ajustes no tienen `ViewModel`.

La revisión en curso vive en `InicioViewModel`. Si la persona cambia de pestaña mientras revisa, el código no muestra el avance en las otras pestañas.

## Variantes

| Variante | Grafo | Diferencia visible |
| --- | --- | --- |
| `personalDebug` / `personalRelease` | Cuatro pestañas | Sin texto «Desarrollo». Sin `INTERNET`. |
| `gestionadaDebug` | Cuatro pestañas | Texto «Desarrollo» en Inicio. Manifiesto con `INTERNET`. |
| `gestionadaRelease` | No se ensambla | Variante deshabilitada en `android/app/build.gradle.kts`. |
