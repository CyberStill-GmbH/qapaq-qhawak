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

## Sin medir

Tiempo, memoria y tamaño de la biblioteca en Android arm64. Los presupuestos del teléfono se propondrán en la fase C, con el recolector y un dispositivo real.
