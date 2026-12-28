# 0014 · Crates nuevos

**Estado** Propuesta en la entrega 1.

## Contexto

El encargo permite añadir `correlacion`, `similitud` y `respuesta`, «si el plan lo confirma».

## Decisión

| Crate | Decisión | Motivo |
| --- | --- | --- |
| `correlacion` | **Sí** | Grafo y cadenas. Lógica nueva, con su puerto `Correlador`, que se puede apagar entera |
| `similitud` | **Más adelante**, en S05 | Hoy estaría vacío: depende de la lista de apps protegidas |
| `respuesta` | **No** | La máquina ya vive en `dominio` y sus casos de uso en `aplicacion`, sin dependencias y con pruebas. Moverla rompería enlaces sin ganar aislamiento |
| `analisis-apk` | **Sí, si se aprueba** el [0013](0013-lector-de-apk-propio.md) | Lectura de formatos hostiles |

Los tipos compartidos (`Perfil`, `Indicio`, `AnalisisApk`, `Intervalo`, `FichaPaso`) van en `dominio`, que sigue sin depender de nada. Ningún crate nuevo depende de otro nuevo: se comunican por `dominio` y los une `motor`.

## Consecuencias

`dominio` crece. Si la respuesta llega a necesitar una dependencia, se separa entonces.
