# 0012 · Fuerza de las evidencias y confianza

**Estado** Aceptada el 2026-12-28.

## Contexto

Hoy cada regla declara su confianza a mano. Al juntar varias reglas y el análisis del APK hace falta un criterio común, que se pueda explicar y que no cuente dos veces el mismo acceso.

## Opciones

1. Puntos por señal y un umbral.
2. Probabilidades.
3. Cuatro fuerzas, una raíz por hecho y una tabla corta de combinaciones.

## Decisión

La 3. Las tablas están en [S03](../../specs/S03-grafo-de-evidencias/diseno.md#fuerza-de-cada-evidencia). Las opciones 1 y 2 aparentan una precisión que nadie ha medido.

- Una **raíz** es el hecho del que sale la evidencia. Accesibilidad declarada, concedida, activa y usada por el código es una sola.
- El **contexto** nunca cambia el resultado. Venir de fuera de Play o ser reciente solo explica.
- Lo **no comprobable** no suma. La cobertura dice qué falta y a qué confianza llegaría, para que ocultar un dato no parezca una mejora.
- Lo que también hace un **protector comercial** (cargar código, incrustarlo, deformar el archivo) se muestra y no sube la confianza.
- La confianza calculada sale en `respaldo`, una por explicación, y se usará al agrupar. La de cada regla se conserva y la calculada nunca es menor. No cambia la gravedad ni la guía.

## Consecuencias

- ACC-03 sigue siendo media y de confianza baja. En una cadena puede llegar a media si consta que la app lee y toca.
- La tabla es un convenio. Cambiarla exige otro ADR y volver a medir.
- El validador de `software_espia`, que exige dos accesos sensibles, sigue igual y es independiente.
