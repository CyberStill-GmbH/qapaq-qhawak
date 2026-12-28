# S01 · Tareas

**En breve.** Hechas, salvo fijar los límites, que espera un teléfono.

| Paso | Qué | Requisitos | Estado |
| --- | --- | --- | --- |
| 1 | Generador de APK sintéticos para pruebas | — | Hecha |
| 2 | Tipos en `dominio` y puertos en `aplicacion` | R03, R05, R21, R22 | Hecha |
| 3 | Lector de ZIP con anomalías y límites | R01, R02, R04, R07 a R10 | Hecha |
| 4 | Lector del manifiesto y comparación | R11, R12 | Hecha |
| 5 | Lector de tablas DEX y referencias | R18 a R20 | Hecha |
| 6 | Contenido incrustado y entropía | R13 a R17 | Hecha |
| 7 | Identidad antes y después, con reintento | R06 | Hecha |
| 8 | Kotlin: rutas, identidad y prueba en emuladores | R02, R06 | Hecha. Lo que Android informa para comparar el manifiesto se entrega al integrar |
| 9 | Entrada en el motor, detrás de una función apagada | R23, R24 | Hecha. `revisar` acepta el análisis y la app todavía no lo pide |
| 10 | Fuzzing de los tres lectores | R04, R08 | Hecha |
| 11 | Medir memoria, tiempo y tamaño. Proponer límites | R04 | Pendiente. Medido en PC. En teléfono, bloqueada: falta un arm64 real |
