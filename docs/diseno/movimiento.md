# Movimiento y carga

El movimiento explica qué cambió. No decora ni retrasa. Las duraciones viven en `MovimientoQhawak`: rápido 150 ms, normal 220 ms y amplio 300 ms. Las curvas son las de Material 3, en `CurvaQhawak`.

## Transiciones

- Entre pestañas: fundido de 150 ms. `NavHost` conserva el estado con `saveState` y `restoreState`. El desplazamiento de Inicio usa `rememberScrollState`.
- De lista a detalle y de detalle a guía: desplazamiento horizontal corto con fundido, de 220 ms. Al volver, el desplazamiento es el inverso. El manifiesto activa `enableOnBackInvokedCallback`.
- De tarjeta a detalle: la transición normal. El elemento compartido de Compose sigue experimental en BOM 2024.10.01.
- Filtros y listas: P06 usa `animateItem` para que las filas entren, salgan y se muevan. Los conteos de las pastillas usan `conteoSuave`.
- Conteos: `conteoSuave` anima desde el valor anterior.
- Botones: la escala baja un poco al pulsar, en 150 ms. La vibración ligera ocurre solo al terminar una revisión correcta.

Si `ANIMATOR_DURATION_SCALE` es 0, las transiciones y los conteos cambian al instante.

P11 y las recomendaciones de emergencia no llevan animación, vibración ni sonido. La ruta de alerta entra y sale sin transición. `SinMovimiento` deja quietos también los botones.

## Carga

La actividad usa la API SplashScreen con fondo `#00101B`. Después muestra P01 con el escudo y una animación única de la lupa, de como máximo 900 ms. Si el destino está listo antes, no se espera. El splash se retira con un fundido breve hacia la bienvenida o hacia Inicio. No hay espera artificial ni destello blanco: el fondo de la ventana es el mismo `fondo`.

La primera revisión, sin resultado guardado, abre `PrimeraRevisionPantalla`. Muestra la etapa real: leer las apps, evaluar en el núcleo o guardar. El núcleo no entrega total ni avance, así que no hay porcentaje. Cancelar detiene la revisión y deja usar la app.

Las revisiones siguientes muestran la etapa dentro de Inicio y no bloquean el resultado anterior.

El esqueleto aparece solo si la espera supera 300 ms. Carga, vacío, incompleto y error siguen siendo estados distintos.
