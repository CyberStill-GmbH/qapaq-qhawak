# S11 · Diseño

**En breve.** Una función pura en `aplicacion` compara el caso con la revisión que se acaba de hacer. Kotlin aporta cuatro datos de la app retirada. No se guarda nada.

## Flujo

```mermaid
flowchart TB
    accTitle: Cómo se decide el resultado
    accDescr: Si la app está, sigue presente. Si no se sabe si está o falta algún dato, no se pudo comprobar. Si se encontró una app relacionada, resuelto con restos. Si no, resuelto.
    A{"¿Está en la lista?"} -->|"Sí"| P["Sigue presente"]
    A -->|"No se sabe"| N["No se pudo comprobar"]
    A -->|"No, y nada lo contradice"| B["Buscar restos"]
    B --> C{"¿Faltó algún dato?"}
    C -->|"Sí"| N
    C -->|"No"| D{"¿Hay restos?"}
    D -->|"Sí"| R["Resuelto con restos"]
    D -->|"No"| E["Resuelto"]
```

*Qué mirar: a «resuelto» solo se llega con todas las respuestas.*

## Tipos

En `dominio/src/comprobacion.rs`:

```rust
pub struct ObservacionRetirada {     // la llena Kotlin
    pub archivada: Valor,            // Ausente antes de Android 15, donde no existe
    pub con_accesos: Valor,
    pub con_dueno: Valor,            // hay dueño del dispositivo o del perfil
    pub otro_perfil: Valor,
    pub dialogo: Option<Instante>,   // cuándo se cerró el diálogo de desinstalar. Lo pone la app
}
pub struct Resto { pub paquete, pub tipos: BTreeSet<TipoResto>, pub con_aviso: bool, pub del_sistema: bool }
pub struct Comprobacion { pub paquete, pub en_la_lista: bool, pub restos, pub faltan: BTreeSet<Falta>, pub avisos }
```

`Comprobacion::resultado()` se calcula y no se puede fijar a mano. `presencia()` es lo que recibe la máquina de S10.

## Algoritmo

`RevisionRapida::comprobar_retirada(caso, observacion, indicadores)`

1. **Presencia.** En la lista: presente. Si falta algo de la primera mitad de la tabla, no comprobable. En otro caso, ausente.
2. **Restos.** Para cada app observada: ¿la retirada consta como iniciadora o instaladora hoy, o entre los iniciadores de la línea base? ¿Trajo ella a la retirada? ¿Comparten un certificado que no sea público? La archivada es su propio resto.
3. **Faltan.** Con alguno, no se pudo comprobar.

| Falta | Cuándo | ¿Impide saber si sigue? |
| --- | --- | --- |
| `revision_anterior` | La revisión es de antes de cerrar el diálogo, o se espera comprobar y no se sabe cuándo se cerró | Sí |
| `lista_incompleta` | No hay inventario | Sí |
| `accesos_vivos` | Un acceso sigue a su nombre, o no se pudo leer | Sí |
| `administracion` | Hay dueño, o no se sabe | Sí |
| `del_sistema` | Falta en la lista, y venía con el teléfono o no se sabe | Sí |
| `otra_firma` | Hay una con el mismo nombre y otra firma | Sí |
| `archivada` | No se pudo saber si está archivada | No |
| `su_firma` | El caso no tiene sus certificados, o todos son públicos | No |
| `firmas_de_otras` | Una app que no venía con el teléfono no deja leer su firma | No |
| `apps_sin_leer` | Una app de la lista no se observó en esta revisión | No |
| `quien_la_trajo` | No consta quién instaló a la retirada | No |
| `quien_instalo` | Alguna versión de la retirada declaraba el permiso de instalar, o no se sabe, y de otra app que no venía con el teléfono no consta nadie | No |

Con los del «no», el plan sigue: la app ya no está.

**Quién trajo a la retirada** solo se sabe en la primera revisión sin ella, que todavía tiene su registro, o si la persona guardó la evidencia. No se guarda en el caso para esto: S10-R23 no lo permite. Por eso, sin evidencia, desde la segunda revisión sale `quien_la_trajo`. **Es preferible a un «resuelto» con el instalador dentro.** La interfaz conserva a la vista el primer resultado.

**`pudo_instalar_otras`** es un aviso y no una falta: si una app sin aviso consta como instalada por Android o por ella misma, la retirada pudo pedirlo. Pasa en teléfonos normales con cualquier app instalada a mano, y tratarlo como falta haría inútil el resultado.

## Cuándo

En el paso `Comprobar` de S10 y en cada revisión mientras exista un caso retirado. Hace falta una revisión de todas las apps, hecha después de cerrar el diálogo.

## Límites de recursos

Un recorrido por las apps de la revisión, 2000 como máximo, y 50 casos. Sin archivos.

## Errores

Ninguno propio. Lo que no se pudo leer es una `Falta`.

## Alternativas descartadas

| Alternativa | Motivo |
| --- | --- |
| Buscar restos en el almacenamiento | Exige un permiso muy amplio y diría poco |
| Guardar las apps instaladas al abrir el caso y comparar después | Guardaría el inventario junto a un caso que puede leer quien vigila |
| Abrir un caso por cada resto | Una firma compartida no es un hallazgo |
| Usar el grafo del informe | Solo une lo cercano a un hallazgo, y la app retirada ya no tiene ninguno |
