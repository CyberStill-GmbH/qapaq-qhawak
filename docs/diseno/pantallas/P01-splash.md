# P01 · Splash

Ficha del código actual. Las diferencias con `docs/diseno/PROMPT_MAESTRO.md` y con la imagen de referencia están en [desviaciones.md](../desviaciones.md).

## Propósito

Al abrir la app, la persona ve la marca sobre el fondo oscuro mientras se lee si la bienvenida ya se completó. No hay espera artificial: en cuanto el destino está listo, el splash se retira.

## Captura y referencia

| Recurso | Ruta |
| --- | --- |
| Imagen de la ficha | `docs/diseno/referencia/pantallas/01-splash.png` |
| Capturas Paparazzi | `android/funcionalidades/bienvenida/src/test/snapshots/images/` |

## Comportamiento

`MainActivity` instala la API SplashScreen con fondo `#00101B` y el icono de la app. Lee `bienvenidaVista` al crear la actividad y abre el `NavHost` en bienvenida o en Inicio. Encima muestra `SplashPantalla`: escudo con lupa y ojo, «Qapaq Qhawak», el subtítulo de Bank Plus, una onda verde y el logo de Financiera Qapaq.

La lupa hace una sola animación de escala, de como máximo 900 ms. Si el destino se conoce antes, no se espera a que termine. El splash se retira en cuanto el destino ya está compuesto. Con animaciones del sistema desactivadas, el cambio es inmediato.

Si no se puede leer la preferencia, aparece «No se pudo abrir la app.» y «Reintentar».

El destino sale de `destinoTrasSplash`: bienvenida si es la primera vez, Inicio si ya se vio. El splash no es una ruta del grafo: no hay que navegar para salir de él.
