# Modelo de datos

**En breve.** Android da **señales**. Las reglas las convierten en **hallazgos**, el grafo guarda las **evidencias** que los explican y cada hallazgo lleva a un **plan**. Una señal que no se pudo leer nunca cuenta como ausente. Todo existe en `deteccion-dominio`; la app usa en desarrollo las señales, los hallazgos y su guía.

## De la señal al hallazgo

```mermaid
classDiagram
    accTitle: Señal, regla y hallazgo
    accDescr: Una observación de app contiene lecturas de tres estados. El resultado de las reglas contiene hallazgos, reglas sin comprobar y reglas excluidas.
    class ObservacionApp {
        paquete
        certificados_sha256
        iniciador
        senales
    }
    class Lectura {
        <<tres estados>>
        Presente
        Ausente
        NoComprobable
    }
    class ResultadoReglas {
        version_reglas
        sin_comprobar
        excluidas
    }
    class Hallazgo {
        regla
        clasificacion
        gravedad
        confianza
        guia
        causas
    }
    ObservacionApp "1" *-- "muchas" Lectura
    ObservacionApp ..> ResultadoReglas : se evalúa
    ResultadoReglas "1" *-- "0 o más" Hallazgo
```

*Qué mirar: `sin_comprobar` está al lado de los hallazgos. Una lista de hallazgos vacía no significa que todo esté bien.*

| Dato | Qué guarda | Regla que lo protege |
| --- | --- | --- |
| `Lectura` | El valor, su ausencia comprobada o el motivo por el que no se pudo leer | `NoComprobable` nunca equivale a `Ausente` |
| `Hallazgo` | Qué regla se cumplió, por qué señales y qué hacer primero | Su gravedad y su guía salen solo de la regla |
| `excluidas` | Reglas que se cumplían y se descartaron | Se muestran, para que nadie las confunda con «no había nada» |

## De la evidencia a la explicación

```mermaid
classDiagram
    accTitle: Evidencia, relación y respaldo
    accDescr: El informe de una app contiene su perfil, sus respaldos y su resultado. Cada respaldo reúne indicios con raíz y fuerza. La correlación une apps, y no cambia ningún hallazgo.
    class InformeRevision {
        fecha
        sin_activar
        telefono
    }
    class InformeApp {
        origen
        cambios
        perfil
    }
    class Respaldo
    class Indicio {
        raiz
        fuerza
        fuente
    }
    class Correlacion {
        nodos y relaciones
        propuestas
        huecos
    }
    InformeRevision "1" *-- "muchas" InformeApp
    InformeRevision "1" *-- "1" Correlacion
    InformeApp "1" *-- "0 o más" Respaldo
    Respaldo ..> Indicio : resume
```

*Qué mirar: nada de este diagrama cambia la gravedad de un hallazgo. Solo ayuda a explicarlo.* Dos indicios de la misma raíz cuentan una vez: ver el [ADR 0012](decisiones/0012-fuerza-y-confianza.md).

## Del hallazgo al plan

```mermaid
classDiagram
    accTitle: Caso, plan y comprobación
    accDescr: Un caso guarda lo observado y el progreso, y solo si la persona acepta, la evidencia. Del caso sale el plan. La comprobación usa una revisión nueva.
    class Caso {
        paquete
        abierto
        actualizado
    }
    class Plan {
        paso
        tambien
        avisos
        bloqueo
    }
    class Evidencia {
        <<opcional>>
    }
    class Comprobacion {
        restos
    }
    Caso "1" ..> "1" Plan : plan()
    Caso "1" *-- "0 o 1" Evidencia
    Comprobacion ..> Caso : dice si sigue presente
```

*Qué mirar: el plan no se guarda, se calcula del caso. Si Android cambia, cambia el paso.*

## Qué se guarda en el teléfono

| Archivo | Contenido | Se borra con «Borrar datos» |
| --- | --- | --- |
| Línea base | Lo que se vio de cada app la última vez | Sí |
| Casos | Paso de cada plan, sin decir si la persona teme | Sí |
| Revisión de la app | Los últimos hallazgos, con su consejo | Sí |
| Análisis | Resultado de abrir archivos. **La app no lo usa todavía** | No existe aún |

Todo queda fuera de las copias de seguridad. El formato exacto de cada documento está en los [contratos](../contratos).
