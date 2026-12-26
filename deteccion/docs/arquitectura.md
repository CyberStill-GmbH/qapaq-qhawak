# Arquitectura del motor de detección

Estado: fase A. Existe el núcleo en Rust, sin conexión con la app. Lo planeado se indica como tal.

## C4 · Contenedores

```mermaid
flowchart LR
    persona["Persona"]
    subgraph app["Qapaq Qhawak"]
        ui["Interfaz · otra rama"]
        rec["Recolector Kotlin<br/>PLANEADO · fase C"]
        motor["Núcleo Rust<br/>EXISTE · sin enlazar"]
        almacen[("Línea base privada<br/>PLANEADO · fase C")]
    end
    subgraph compilacion["Equipo de compilación"]
        yaml["Reglas YAML"]
        lab["qhawak-lab<br/>EXISTE"]
    end
    android["Servicios de Android"]
    persona --> ui
    ui --> rec
    rec -->|"consulta"| android
    rec -->|"observaciones JSON v1"| motor
    motor -->|"informe JSON v1"| ui
    motor <-->|"puerto AlmacenLineaBase"| almacen
    yaml --> lab
    lab -->|"paquete compilado"| motor
```

## C4 · Componentes

```mermaid
flowchart TB
    cli["cli<br/>qhawak-lab, almacén en archivo"]
    reglas["reglas<br/>validación, evaluación, paquete<br/>compilador YAML opcional"]
    aplicacion["aplicacion<br/>casos de uso, puertos, contrato JSON"]
    dominio["dominio<br/>señales, hallazgos, línea base"]
    cli --> reglas
    cli --> aplicacion
    reglas --> aplicacion
    aplicacion --> dominio
    reglas --> dominio
    cli --> dominio
```

| Crate | Responsabilidad | Dependencias externas |
| --- | --- | --- |
| `dominio` | Señales de tres estados, hallazgos, veredicto, comparación con la línea base | Ninguna |
| `aplicacion` | `revisar`, `aceptar_cambios`, `borrar_datos`; puertos `EvaluadorReglas` y `AlmacenLineaBase`; contrato | `serde`, `serde_json` |
| `reglas` | Implementa `EvaluadorReglas`; lee y escribe el paquete compilado | Las anteriores. `serde-saphyr` solo con la función `compilador` |
| `cli` | Laboratorio: compilar, verificar, evaluar y generar el catálogo | Ninguna más |

`firmas` (fases B y E) y `analisis-apk` (fase D) están planeados y no se han creado, para no dejar crates vacíos.

## Flujo de una revisión

```mermaid
sequenceDiagram
    participant R as Recolector (planeado)
    participant C as contrato
    participant V as revisar
    participant A as AlmacenLineaBase
    participant E as EvaluadorReglas
    R->>C: observaciones JSON
    C->>C: tamaño, versión, esquema estricto
    C->>V: observaciones válidas y fecha
    V->>A: leer
    A-->>V: disponible, no creada, dañada o error
    loop cada app, en orden de paquete
        V->>V: comparar con su registro y anotar cambios
        V->>E: señales
        E-->>V: hallazgos, sin comprobar y excluidas
    end
    V->>A: guardar, salvo si la lectura falló
    V-->>R: informe
```

La fecha es un dato de entrada: el núcleo no consulta el reloj, la red ni el sistema de archivos. Las mismas entradas, en cualquier orden, producen los mismos bytes.

## Decisiones

- [0001 · Línea base persistente](decisiones/0001-linea-base-persistente.md)
- [0002 · Evaluación de tres valores](decisiones/0002-evaluacion-de-tres-valores.md)
- [0003 · Reglas YAML y paquete compilado](decisiones/0003-reglas-compiladas.md)
