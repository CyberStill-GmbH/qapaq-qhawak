# Rendimiento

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

**Emulador x86_64 en el CI, no un teléfono.** Ejecución [51993086410](https://github.com/CyberStill-GmbH/qapaq-qhawak/actions/runs/51993086410) del 2026-12-26, segunda medición de cada versión. «Siguientes» es el intervalo de cuatro repeticiones.

| API | Apps | Primera | Siguientes | Mediana por app | Memoria propia, antes y después |
| --- | --- | --- | --- | --- | --- |
| 26 | 99 | 1,0 s | 0,7 s | 6 ms | 5 y 10 MB |
| 28 | 111 | 0,4 s | 0,2 a 0,3 s | 3 ms | 12 y 18 MB |
| 29 | 178 | 11,8 s | 6,4 a 10,6 s | 41 ms | 17 y 20 MB |
| 30 | 202 | 1,0 s | 0,5 a 0,7 s | 4 ms | 14 y 42 MB |
| 33 | 207 | 2,3 s | 1,0 a 1,3 s | 6 ms | 13 y 49 MB |
| 35 | 243 | 2,4 s | 0,8 a 1,6 s | 8 ms | 17 y 48 MB |
| 36 | 250 | 5,0 s | 1,0 a 2,5 s | 11 ms | 18 y 51 MB |

Las máquinas del CI varían mucho y no explican por sí solas la cifra de API 29. El PSS llega a 169 MB en API 35, porque cuenta también los recursos ajenos que se abren para leer las etiquetas.

## Sin medir

Tiempo y memoria del recolector y del núcleo en un teléfono arm64, y tamaño de la biblioteca. Los presupuestos se propondrán con esas cifras.
