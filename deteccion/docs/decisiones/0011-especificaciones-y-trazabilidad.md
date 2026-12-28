# 0011 · Especificaciones y trazabilidad

**Estado** Propuesta en la entrega 1.

## Contexto

Las reglas y las pruebas han crecido juntas, pero nada impide cambiar un comportamiento sin decir por qué. Las capacidades nuevas leen formatos hostiles y guían a personas en peligro: conviene acordar qué deben hacer antes de escribirlas.

## Opciones

1. Documentar después, como hasta ahora.
2. Una herramienta externa de gestión de requisitos.
3. Especificaciones en Markdown junto al código y un control propio en el CI.

## Decisión

La 3. Cada capacidad vive en [`specs/`](../../specs/README.md) con cuatro archivos. El control, **planeado para la entrega 2**, será una orden de `qhawak-lab` que:

- Lee los requisitos de `spec.md` por su identificador, `**S04-R03.**`.
- Lee las pruebas de Rust y Kotlin cuyo nombre empieza por `s04_r03_`.
- Falla si un requisito de una capacidad **hecha** no tiene prueba, si una prueba cita uno inexistente o retirado, o si hay identificadores repetidos.
- Falla si un commit cambia el código de una capacidad y no su carpeta de `specs/`. Se puede eximir con una línea `Sin cambio de comportamiento: motivo` en el mensaje, que queda a la vista.
- Genera `docs/trazabilidad.md`. No se escribe a mano.

Los requisitos **[app]** y los de capacidades sin empezar se listan como pendientes y no hacen fallar el CI.

**Se aparta del encargo**, que pide fallar siempre que falte una prueba: hoy fallaría con todo lo que aún no se ha escrito. Para que nadie lo evite dejando algo «en curso», el estado se decide por requisito y por tarea: si la tarea que lo contiene figura como hecha, su prueba es obligatoria. Una capacidad no se enciende en ningún canal con un requisito sin prueba.

## Consecuencias

- Cada archivo de código pertenece a una capacidad: habrá una tabla de rutas que mantener.
- Que exista una prueba con ese nombre no demuestra que pruebe lo correcto. Lo revisa un subagente, y más adelante las pruebas de mutación.
- Lo hecho en las fases A a E no se reescribe como requisitos. Se hará al tocarlo.
