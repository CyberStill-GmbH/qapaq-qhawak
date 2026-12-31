# Rendimiento

**En breve.** Revisar 2000 apps tarda décimas de segundo en un equipo de desarrollo, y leerlas de Android, de uno a cinco segundos en emulador. **Nada se ha medido en un teléfono.** Los gráficos salen de [`datos.json`](graficos/datos.json) con [`dibujar.py`](graficos/dibujar.py).

## Motor de reglas

Mediciones del núcleo con `cargo bench -p reglas` el 2026-12-26. Las reglas son sintéticas, de seis señales cada una, y miden el motor, no la detección. Cada cifra es la mediana y el percentil 95 de 200 muestras.

**Equipo:** AMD Ryzen 5 8645HS, 7,3 GB de RAM visibles, Windows 11, Rust 1.100.1. No es un teléfono: un arm64 de gama baja será más lento y no se debe extrapolar.

| Operación | 20 reglas | 100 reglas | 500 reglas |
| --- | --- | --- | --- |
| Tamaño del paquete | 15 609 bytes | 77 893 bytes | 389 317 bytes |
| Leer y validar el paquete | 0,27 ms · 0,41 ms | 1,3 ms · 1,6 ms | 4,5 ms · 6,3 ms |
| Evaluar 1 app | 21 µs · 36 µs | 56 µs · 104 µs | 535 µs · 836 µs |
| Evaluar 500 apps | 8,1 ms · 10,1 ms | 39 ms · 51 ms | 215 ms · 272 ms |

Leer y validar una observación de 2805 bytes: 12 µs, 13 µs.

El equipo tenía otros programas abiertos. Entre dos ejecuciones del mismo día la mediana varió hasta un 40 %.

## Presupuesto propuesto

Para este mismo equipo, con margen de unas tres veces sobre lo medido con 100 reglas: cargar el paquete en 4 ms y evaluar 500 apps en 120 ms. Sirve para detectar regresiones. El CI muestra las cifras, pero no falla por ellas, porque sus máquinas varían.

## Recolector, en emulador

**Emulador x86_64 en el CI, no un teléfono.** Ejecución [52011721349](https://github.com/CyberStill-GmbH/qapaq-qhawak/actions/runs/52011721349) del 2026-12-26, segunda medición de cada versión. «Siguientes» es el intervalo de cuatro repeticiones.

![Rango del tiempo de lectura en nueve versiones de Android](graficos/recolector.svg)

*Qué mirar: varía más entre repeticiones que entre versiones, porque las máquinas del CI son compartidas.*

| API | Apps | Primera | Siguientes | Mediana por app | Memoria propia, antes y después |
| --- | --- | --- | --- | --- | --- |
| 26 | 99 | 1,6 s | 1,7 a 1,9 s | 6 ms | 5 y 11 MB |
| 28 | 111 | 1,1 s | 0,9 s | 3 ms | 12 y 16 MB |
| 29 | 178 | 0,8 s | 0,9 a 1,1 s | 2 ms | 17 y 26 MB |
| 30 | 202 | 0,8 s | 0,6 a 0,8 s | 1 ms | 14 y 45 MB |
| 33 | 207 | 1,6 s | 1,4 a 2,6 s | 4 ms | 13 y 51 MB |
| 34 | 225 | 3,3 s | 1,7 a 4,6 s | 8 ms | 12 y 46 MB |
| 35 | 243 | 2,6 s | 1,8 a 3,8 s | 5 ms | 15 y 50 MB |
| 36 | 250 | 3,1 s | 1,1 a 4,8 s | 6 ms | 16 y 53 MB |
| 37 | 265 | 1,9 s | 1,2 a 2,4 s | 3 ms | 15 y 56 MB |

Las máquinas del CI varían mucho: en otra ejecución, API 29 tardó hasta 12,7 s. En API 37 la interfaz del sistema está apagada. El PSS llega a 202 MB en API 37, porque cuenta también los recursos ajenos que se abren para leer las etiquetas.

## Análisis de APK y grafo

En el mismo equipo, el 2026-12-28, en versión optimizada. **No es un teléfono.**

| Operación | Cifra |
| --- | --- |
| Analizar un APK, seis de laboratorio, hasta 1,75 MB | Mediana 11 ms, máximo 31 ms |
| Revisar 2000 apps en el peor caso, con todas señaladas y todos los accesos | 0,12 s con 10 000 nodos; 0,20 s con 20 000 |
| Informe de ese caso | 15,2 MB y 17,7 MB |

En los [12 emuladores del CI](https://github.com/CyberStill-GmbH/qapaq-qhawak/actions/runs/52398385561), del 2026-12-28, con entre 15 y 30 APK ya instalados en cada uno. **Son x86_64, no teléfonos.**

| Medida | Entre las 12 versiones |
| --- | --- |
| Analizar un APK, mediana | 0 a 1 ms |
| Analizar un APK, percentil 95 | 33 a 282 ms |
| Analizar un APK, máximo | 41 a 1126 ms. El peor, de 170 MB, en Android 13 |

El peor caso agota los dos topes y el informe lo dice. **Límites propuestos: 10 000 nodos y 20 000 relaciones.** La línea base pasa de 8 a 16 MiB como máximo, porque recuerda dos instaladores por app con hasta 16 certificados cada uno.

## Cadenas y revisión en dos fases

Repetido el 2026-12-28 después de corregir lo que hallaron los revisores: 2000 apps, 0,14 s la rápida y 0,31 a 0,43 s las dos fases; el grafo, 0,10 y 0,17 s. Sin cambios apreciables.

En el mismo equipo, el 2026-12-28, en versión optimizada: `cargo test --release -p cli --test revision -- --ignored --nocapture`. Un cuarto de las apps cumple TRO-01, otro cuarto ACC-03, y todas las señaladas forman cadena. Una sola ejecución. **No es un teléfono, y no incluye leer Android ni abrir ningún APK.**

| Apps | Rápida, con cadenas | Las dos fases, sin nada guardado | Las dos, con todo guardado | Análisis guardados |
| --- | --- | --- | --- | --- |
| 300 | 0,03 s | 0,04 a 0,07 s | 0,07 a 0,08 s | 0,2 a 0,4 MB |
| 2000 | 0,14 a 0,21 s | 0,36 a 0,43 s | 0,34 a 0,40 s | 1,3 a 2,6 MB |

El rango va de apps sin nada dentro a apps con tres archivos incrustados. **Lo que se ahorra es abrir los archivos**, no el tiempo de esta tabla: con todo guardado se abrieron cero de 2000.

**Límite propuesto: 8 MiB**, el triple de lo medido con 2000 apps. Con 2000 apps y 32 archivos dentro de cada una se supera: no se guarda nada y la siguiente revisión las abre todas otra vez.

## Comprobación posterior

El 2026-12-29, en el mismo equipo y versión optimizada, sin contar la revisión que la precede: 0,6 ms con 300 apps y 3,2 ms con 2000, todas instaladas por la que se quitó. Una sola ejecución: `cargo test --release -p cli --test comprobacion -- --ignored --nocapture`.

## Entrega 5, antes y después

El 2026-12-29, en el mismo equipo y versión optimizada, alternando tres ejecuciones de cada versión. Con 2000 apps, la revisión rápida tardó 0,13 a 0,15 s antes y 0,13 a 0,14 s después; las dos fases, 0,33 a 0,54 s y 0,31 a 0,53 s. **Sin diferencia apreciable.**

![Tiempo de revisar 2000 apps antes y después de la entrega 5](graficos/entrega-5.svg)

*Qué mirar: los rangos se solapan.* No incluye la comparación de nombres e iconos, que está apagada.

## Parecidos de S05

**Iconos.** En los [12 emuladores del CI](https://github.com/CyberStill-GmbH/qapaq-qhawak/actions/runs/52605529708), del 2026-12-29, con 16 a 23 apps con icono en cada uno: 1890 parejas en total, muchas repetidas de una versión a otra. Es la diferencia de 0 a 100 entre apps distintas.

| Diferencia | Parejas |
| --- | --- |
| 0 | 2. Son dos herramientas de Google que usan el mismo icono |
| 1 a 25 | 0 |
| 26 a 29 | 1 |
| 30 a 49 | 51 |
| 50 a 100 | 1836 |

El umbral es 25. **El margen es estrecho:** la pareja distinta más cercana quedó entre 26 y 29. Leer y reducir los iconos de una revisión añade tiempo: la revisión entera con iconos tardó 0,6 a 3,8 s.

**Nombres.** Entre los nombres de la [propuesta](propuesta-apps-protegidas.md), como aparecen en Google Play, y 26 apps corrientes, las dos de entidades distintas que más se parecen son «BBVA Empresas» y «BanBif Empresas», con 72 de 100. El umbral es 80, y ninguna pareja se confunde. Lo repite `s05_r09_umbrales_medidos`.

**Límites.** Son iconos de apps de emulador, no de bancos, que comparten colores y formas. El nombre que se ve en el teléfono puede no ser el de Google Play. **Antes de activar S05 hay que repetir las dos medidas con las apps de la lista aprobada.**

## La app, antes y después

El 2026-12-31, en el mismo equipo y versión optimizada, con las funciones que llama la app: `cargo test --release --locked -p puente-ffi mide -- --ignored --nocapture`, en `nucleo/`. Mediana y rango de nueve repeticiones, con apps sin nada que avisar. **No es un teléfono** y no incluye leer Android.

![Tiempo de revisar con el motor anterior y con el nuevo](graficos/app.svg)

| Medida | Motor anterior | Motor nuevo |
| --- | --- | --- |
| Revisar 300 apps | 1,0 ms (0,6 a 1,2) | 34 ms (26 a 40) |
| Revisar 2000 apps | 18 ms (5 a 25) | 234 ms (172 a 295) |
| Biblioteca, compilada para Windows | 0,3 MB | 3,1 MB |

*Qué mirar: el nuevo cuesta más porque valida cada observación, guarda la línea base y mira cientos de indicadores. Lo que espera la persona es sobre todo leer Android, que tarda segundos.* La biblioteca nueva va también en la app publicada, aunque no la use todavía.

Tamaño para Android, según el CI del 2026-12-31: 2,5 MB en arm64 y 1,7 MB en ARM de 32 bits. El APK personal sin firmar, con cuatro arquitecturas, ocupa 13,6 MB. No hay medida anterior del APK con la que comparar.

## Sin medir

Tiempo y memoria del recolector y del núcleo en un teléfono arm64. Los presupuestos se propondrán con esas cifras.
