# 0013 · Lector de APK propio

**Estado** Propuesta en la entrega 1. **Necesita una decisión:** añade un crate que el encargo no prevé.

## Contexto

S01 necesita leer ZIP, manifiesto binario y DEX hostiles, y ver sus deformaciones. El encargo admite tres crates nuevos: `correlacion`, `similitud` y `respuesta`. Ninguno es sitio para un lector de formatos.

## Opciones

| Opción | A favor | En contra |
| --- | --- | --- |
| `zip` 9.10.1 | Muy usado, MIT | Oculta las inconsistencias que buscamos. 53 paquetes por defecto, uno con una licencia que `deny.toml` no admite. Usa `unsafe` |
| `apk-info` 1.1.1 | ZIP y manifiesto, Apache-2.0 | 49 paquetes. No lee DEX. Habría que confiar en cómo trata lo deformado |
| Propio, con `miniz_oxide` 0.9.1 para descomprimir | Vemos cada anomalía. Dos paquetes, y `miniz_oxide` prohíbe `unsafe` | Más código nuestro que probar |

## Decisión

Lector propio, en un crate `analisis-apk`, el nombre que ya usaba la fase D. Solo lee las tablas que hacen falta. `apk-info` y `aapt2` sirven para contrastar en laboratorio.

Si no se aprueba el crate, la alternativa es un módulo dentro de `firmas`. No se recomienda: mezclaría indicadores aprobados con lectura de datos hostiles y no se podría apagar por separado.

## Consecuencias

- Tres objetivos de fuzzing nuevos.
- El formato que no se entienda deja el análisis parcial. Nunca se adivina.
- El peso real en la app y el coste en un arm64 están *sin medir*.
