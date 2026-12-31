# Flujo de una revisión

**En breve.** Primero se leen las señales de todas las apps y ya hay un resultado. Después se abren los archivos de las que lo merecen, de la más urgente a la menos. Se puede cancelar en cualquier momento sin perder el último resultado completo. *La app de desarrollo hace la rápida. La profunda existe y no está conectada.*

## Revisión rápida

```mermaid
sequenceDiagram
    accTitle: Revisión rápida
    accDescr: El recolector lee todas las apps, primero las pendientes y las que tienen un acceso delicado. El motor evalúa las reglas y entrega un primer informe.
    actor P as Persona
    participant A as App
    participant R as Recolector
    participant M as Motor
    P->>A: Revisar
    A->>R: recolectar, con las pendientes de antes
    loop cada app, primero las pendientes y las delicadas
        R-->>A: señales y avance
    end
    R-->>A: lista completa y lo que faltó
    A->>M: revisar_senales
    M-->>A: primer informe
    A-->>P: lo encontrado, con los archivos sin analizar
```

*Qué mirar: las señales se leen todas, siempre. Ninguna sale de lo guardado.*

## Revisión profunda

```mermaid
sequenceDiagram
    accTitle: Revisión profunda
    accDescr: El motor ordena las apps por riesgo, reutiliza los análisis que siguen vigentes y abre los demás archivos. Al final rehace el grafo y guarda los análisis.
    participant A as App
    participant M as Motor
    participant C as Análisis guardados
    participant F as Archivos de apps
    A->>M: profundizar
    M->>C: leer
    M->>F: versión, fecha, rutas y tamaños
    M->>M: planificar, de más a menos riesgo
    loop cada app sin análisis vigente
        M->>F: abrir y leer por bloques
        F-->>M: contenido
        M->>F: ¿sigue siendo la misma?
        M-->>A: avance
    end
    M->>C: guardar los terminados
    M-->>A: informe y cómo terminó
```

*Qué mirar: la profunda describe más, pero nunca quita ni rebaja un hallazgo de la rápida.*

## Estados

```mermaid
stateDiagram-v2
    accTitle: Estados de una revisión
    accDescr: De la rápida se pasa a la profunda. Solo si termina todo se reemplaza el último resultado válido.
    [*] --> Rapida
    Rapida --> Profunda: primer informe
    Profunda --> Completa: se leyeron todas y se intentó con todos los archivos
    Rapida --> SinTerminar: cancelada o sin tiempo
    Profunda --> SinTerminar: cancelada, sin tiempo, lista incompleta o faltan señales
    Completa --> UltimoValido: lo reemplaza
    SinTerminar --> [*]: se muestra lo hallado, sin reemplazar
    UltimoValido --> [*]
```

*Qué mirar: solo una revisión completa reemplaza a la anterior.*

## Qué se abre y en qué orden

| Orden | Motivo |
| --- | --- |
| 1 | Tiene un hallazgo, primero el más grave |
| 2 | Tiene una regla sin comprobar, de gravedad media o mayor |
| 3 | Nunca se terminó de analizar |
| 4 | Cambió desde su último análisis, o no se sabe |
| 5 | No cambió, pero su análisis se hizo con otras reglas, límites o motor |

A igual riesgo, las que gastaron su tiempo sin terminar la última vez van al final.

Las demás llevan el análisis guardado, con su día. **La primera vez se abren todas**, incluidas las del teléfono, porque ninguna tiene análisis.

## Qué se puede decir de cada resultado

| Situación | Qué dice el informe |
| --- | --- |
| No se abrió su archivo | «Archivo sin analizar» |
| Se reutilizó un análisis | El día en que se hizo |
| Se cortó a mitad | «Archivo analizado solo en parte» |
| Es el último resultado completo | Cuándo se hizo y que los accesos pueden haber cambiado. Si cambió algo más, qué |

## Qué debe hacer la app

- Llamar al motor fuera del hilo principal y pasar un límite de tiempo por app y otro total.
- Mostrar el primer informe en cuanto llega, sin esperar a la profunda.
- Guardar las pendientes en memoria y pasarlas en la siguiente revisión.
- Mostrar `sin_archivo` aunque termine: son los archivos que no se pudieron analizar del todo.
- No decir nunca «protegido», «en tiempo real» ni «actual».

Los tiempos por app y total **no están fijados**: faltan medidas en un teléfono. Los requisitos están en [S09](../specs/S09-revision-inteligente/spec.md).
