# S03 · Tareas

**En breve.** Hechas, salvo la prueba del instalador en emulador.

| Paso | Qué | Requisitos | Estado |
| --- | --- | --- | --- |
| 1 | `Indicio`, raíces, fuerzas y tabla de combinaciones en `dominio` | R14 a R21 | Hecha |
| 2 | `IniciadorVisto` en la línea base, con lectura de las anteriores | R05, R09, R10, R26 a R28 | Hecha |
| 3 | Crate `correlacion` y puerto `Correlador` | R01 a R04, R23, R24 | Hecha |
| 4 | Instalador presente, retirado y sin confirmar | R06 a R08, R11 | Hecha |
| 5 | Certificados compartidos | R12, R13 | Hecha |
| 6 | Topes y recorte por prioridad | R22 | Hecha |
| 7 | Salida mínima en el informe y contrato | R25 | Hecha |
| 8 | Fuzzing de la línea base ampliada | R05 | Hecha |
| 9 | Emulador: una app sintética que instala otra y se desinstala | — | Pendiente. Con `adb`, Android nunca nombra a otra app como iniciadora: hace falta una app que instale de verdad, con la confirmación en pantalla. Mientras tanto se prueba en Rust |
| 10 | Medir con 2000 apps sintéticas | R22 | Hecha. Solo en PC. Ver [rendimiento](../../docs/rendimiento.md) |
