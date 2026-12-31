# Arquitectura del motor de detección

**En breve.** Un recolector en Kotlin lee Android y un núcleo en Rust decide. La app de **desarrollo** ya los usa; la publicada, todavía el motor anterior. La primera parte describe cómo está hecho y «[Cómo se combinan las piezas](#cómo-se-combinan-las-piezas)», por qué. Qué está conectado, en [integración](integracion.md#qué-está-conectado).

## C4 · Contexto

```mermaid
flowchart LR
    accTitle: Qhawak y su entorno
    accDescr: La persona usa Qhawak en su teléfono y llama a Seguridad desde otro. El equipo publica reglas dentro de la app. Qhawak no envía nada fuera.
    P["Persona"] --> Q["Qapaq Qhawak"]
    Q -->|"lee"| A["Android y las<br/>apps instaladas"]
    E["Equipo de Qapaq"] -->|"reglas, dentro<br/>de cada versión"| Q
    F["Fuentes públicas"] -->|"revisadas"| E
    P -->|"llama desde<br/>otro teléfono"| S["Seguridad y banco"]
```

*Qué mirar: ninguna flecha sale de Qhawak hacia Seguridad ni hacia Internet.*

## C4 · Contenedores

```mermaid
flowchart LR
    accTitle: Contenedores del motor
    accDescr: La interfaz pide una revisión al recolector, que consulta Android y entrega observaciones al núcleo. Las reglas llegan en un paquete del equipo de compilación.
    persona["Persona"]
    subgraph app["Qapaq Qhawak"]
        ui["Pantallas"]
        puente["puente-ffi<br/>UniFFI"]
        rec["Recolector Kotlin"]
        motor["Núcleo Rust"]
        almacen[("Línea base<br/>y casos")]
    end
    subgraph compilacion["Equipo de compilación"]
        yaml["Reglas e indicadores YAML"]
        lab["qhawak-lab"]
    end
    android["Servicios de Android"]
    persona --> ui
    ui --> rec
    rec -->|"consulta"| android
    rec -->|"observaciones JSON v1"| puente
    puente <--> motor
    puente -->|"hallazgos"| ui
    motor <-->|"puertos de almacén"| almacen
    yaml --> lab
    lab -->|"paquete incluido"| puente
```

## C4 · Componentes

```mermaid
flowchart TB
    accTitle: Crates que existen y sus dependencias
    accDescr: Todos dependen de dominio, directa o indirectamente. dominio no depende de ninguno.
    cli["cli<br/>qhawak-lab, almacén en archivo"]
    reglas["reglas<br/>validación, evaluación, paquete<br/>compilador YAML opcional"]
    firmas["firmas<br/>indicadores y tiendas<br/>importador YAML opcional"]
    aplicacion["aplicacion<br/>casos de uso, puertos, contrato JSON"]
    dominio["dominio<br/>señales, hallazgos, línea base<br/>perfil, indicios y grafo"]
    apk["analisis-apk<br/>lector de APK hostiles"]
    correlacion["correlacion<br/>grafo de una revisión"]
    motor["motor<br/>entrada única de la app"]
    cli --> motor
    motor --> reglas
    motor --> firmas
    motor --> aplicacion
    motor --> correlacion
    correlacion --> aplicacion
    correlacion --> dominio
    cli --> apk
    apk --> aplicacion
    apk --> dominio
    cli --> reglas
    cli --> firmas
    cli --> aplicacion
    reglas --> aplicacion
    firmas --> aplicacion
    firmas --> dominio
    aplicacion --> dominio
    reglas --> dominio
    cli --> dominio
```

Los paquetes de Cargo de los dos primeros se llaman `deteccion-dominio` y `deteccion-aplicacion`, porque `nucleo/` ya tiene dos con el nombre corto y Cargo no admite repetidos. En el código se usan igual.

| Crate | Responsabilidad | Dependencias externas |
| --- | --- | --- |
| `dominio` | Señales de tres estados, origen, hallazgos, veredicto, comparación con la línea base, máquina de respuesta | Ninguna |
| `aplicacion` | `revisar`, `revisar_senales`, `profundizar`, `aceptar_cambios`, `borrar_datos`, `abrir_paquete`, `instalar_paquete` y los casos de respuesta, con `actualizar_casos`; puertos `EvaluadorReglas`, `CatalogoIndicadores`, `Correlador`, `AnalizadorApk`, `VerificadorPaquetes`, `LectorContenido`, `AlmacenLineaBase`, `AlmacenPaquetes`, `AlmacenCasos`, `AlmacenCache` y `AppsInstaladas`; contrato | `serde`, `serde_json`, `sha2` |
| `reglas` | Implementa `EvaluadorReglas`; lee y escribe el paquete compilado | Las anteriores. `serde-saphyr` solo con la función `compilador` |
| `firmas` | Implementa `CatalogoIndicadores`: compara cada app con los indicadores y las tiendas. Implementa `VerificadorPaquetes`: comprueba la huella o la firma | Las mismas que `reglas`, más `sha2` y `ed25519-dalek` |
| `correlacion` | Implementa `Correlador`: relaciona apps, instaladores, certificados, accesos y cambios, y reconoce las cadenas | Ninguna |
| `analisis-apk` | Implementa `AnalizadorApk`: lee ZIP, manifiesto y DEX sin ejecutarlos. Solo lo usa el laboratorio | `miniz_oxide`, `sha2` |
| `motor` | Entrada de la app: abre e instala paquetes solo del canal publicado y de origen comprobado | Ninguna más |
| `cli` | Laboratorio: compilar, importar, verificar, empaquetar, sellar, evaluar y generar el catálogo | Ninguna más |

### Recolector de Android

| Módulo | Responsabilidad | Llega al teléfono |
| --- | --- | --- |
| `nucleo` | Modelo de tres estados, puertos, caso de uso `Recolector`, escritura del contrato y almacén en archivo. Kotlin puro | Sí |
| `android` | Implementa los puertos con las API de Android. No declara permisos | Sí |
| `laboratorio` | App aparte que exporta mediciones por ADB. `testOnly`, sin variante de publicación | No |
| `app-sintetica` | Declara accesos y no hace nada. Para las pruebas en emulador | No |

`Recolector.recolectar` entrega cada app en cuanto la lee. Entre una app y la siguiente comprueba la cancelación y el límite de tiempo. Lo que falta queda en `pendientes` y se puede pedir en otra llamada. Una llamada a Android que ya empezó no se puede interrumpir. No depende de corrutinas: la app lo envuelve como prefiera.

En Android existen los almacenes de la línea base y de los casos. **No existen todavía** los del paquete y de los análisis, ni la implementación de `AppsInstaladas`.

## Flujo de una revisión

Este es el detalle de la fase rápida. Las dos fases, la cancelación y el último resultado válido están en [flujo de revisión](flujo-de-revision.md).

```mermaid
sequenceDiagram
    accTitle: Una revisión, paso a paso
    accDescr: El contrato valida, revisar compara cada app con la línea base, pide coincidencias y evalúa reglas. Con los resultados cerrados, relaciona lo encontrado, guarda y entrega el informe.
    participant R as Recolector
    participant C as contrato
    participant V as revisar
    participant A as AlmacenLineaBase
    participant I as CatalogoIndicadores
    participant E as EvaluadorReglas
    participant G as Correlador
    R->>C: observaciones JSON
    C->>C: tamaño, versión, esquema estricto
    C->>V: observaciones válidas y fecha
    V->>A: leer
    A-->>V: disponible, no creada, dañada o error
    loop cada app, en orden de paquete
        V->>V: comparar con su registro y anotar cambios
        V->>I: paquete, certificados e iniciador
        I-->>V: coincidencias y tienda verificada
        V->>E: señales
        E-->>V: hallazgos, sin comprobar y excluidas
        V->>V: perfil y respaldo de cada hallazgo
    end
    V->>G: apps con sus resultados ya cerrados
    G-->>V: lo relacionado con algún hallazgo
    V->>A: guardar, salvo si la lectura falló
    V-->>R: informe
```

La fecha es un dato de entrada: el núcleo no consulta el reloj, la red ni el sistema de archivos. Las mismas entradas, en cualquier orden, producen los mismos bytes.

## Cómo se combinan las piezas

Todas existen. El detalle está en las [especificaciones](../specs/README.md).

### Del teléfono al hallazgo

```mermaid
flowchart LR
    accTitle: Recorrido de los datos hasta el hallazgo
    accDescr: El recolector entrega señales. Si hace falta se analiza el APK. Con reglas y grafo se correlaciona y sale un hallazgo explicado.
    A["Recolector Kotlin"] --> C["Señales"]
    C --> G["Reglas"]
    C --> D{"¿Análisis profundo?"}
    D -->|"Sí"| E["Análisis del APK<br/>S01"]
    D -->|"No"| F["Grafo de evidencias<br/>S03"]
    E --> F
    C --> P["Perfil<br/>S02"]
    G --> H["Cadenas<br/>S04"]
    F --> H
    P --> F
    H --> I["Hallazgo explicado"]
```

*Qué mirar: las reglas no dependen del grafo. Si la correlación falla o está apagada, los hallazgos salen igual.*

El encargo dibuja las reglas después del grafo. Aquí van en paralelo y se juntan en la correlación, para que lo nuevo no pueda ocultar un aviso que hoy funciona. Una regla que necesite datos de S01 los recibirá como señales.

### Del hallazgo a la comprobación

```mermaid
flowchart LR
    accTitle: Recorrido del hallazgo hasta comprobar
    accDescr: El hallazgo produce un plan, la persona actúa y una revisión nueva lo comprueba.
    I["Hallazgo explicado"] --> J["Plan de respuesta<br/>S10"]
    J --> P["La persona actúa<br/>en Ajustes"]
    P --> K["Comprobación<br/>S11"]
    K -->|"revisión nueva"| A["Recolector"]
```

*Qué mirar: el plan nunca se cierra por lo que hizo Qhawak, sino por lo que se observa después.*

### Crates

```mermaid
flowchart TB
    accTitle: Dependencias entre crates con los nuevos
    accDescr: Los crates nuevos analisis-apk y correlacion dependen de aplicacion y dominio, y motor los une. No dependen entre sí.
    motor --> correlacion["correlacion"]
    motor -.->|"cuando se conecte S01"| apk["analisis-apk"]
    motor --> reglas
    motor --> firmas
    correlacion --> aplicacion
    apk --> aplicacion
    reglas --> aplicacion
    firmas --> aplicacion
    aplicacion --> dominio
```

*Qué mirar: ningún crate nuevo depende de otro nuevo, y `dominio` sigue sin depender de nada.*

`similitud` existe desde S05 y no está enlazado con `motor`: no hay nada que comparar. `respuesta` no se crea: ya vive en `dominio`. Los motivos, en el [ADR 0014](decisiones/0014-crates-nuevos.md).

### Modelo de confianza

Cada evidencia tiene una raíz y una fuerza: determinante, fuerte, apoyo o contexto. Las de la misma raíz cuentan una vez y el contexto no cambia nada. Se combinan con una [tabla corta](../specs/S03-grafo-de-evidencias/diseno.md#tabla-de-combinaciones), sin porcentajes. **La gravedad y la guía siguen saliendo solo de las reglas.**

### Qué no puede empeorar

| Garantía | Requisitos |
| --- | --- |
| Lo nuevo nunca rebaja la gravedad ni la prudencia de lo que hay hoy | S01-R23, S02-R13, S03-R20, S04-R20, S04-R21 |
| Apagado, el informe es idéntico al actual | S04-R26 |
| Ningún límite agotado se lee como «sin hallazgos» | S01-R04, S01-R05, S03-R22 |
| Que desaparezca el instalador no tranquiliza | S02-R14, S03-R06, S04-R15, S04-R16, S10-R21 |

## Decisiones

- [0001 · Línea base persistente](decisiones/0001-linea-base-persistente.md)
- [0002 · Evaluación de tres valores](decisiones/0002-evaluacion-de-tres-valores.md)
- [0003 · Reglas YAML y paquete compilado](decisiones/0003-reglas-compiladas.md)
- [0004 · Identidad confirmada](decisiones/0004-identidad-confirmada.md)
- [0005 · Origen y tiendas](decisiones/0005-origen-y-tiendas.md)
- [0006 · Reglas experimentales](decisiones/0006-reglas-experimentales.md)
- [0007 · Apps de doble uso](decisiones/0007-doble-uso.md)
- [0008 · Apps de la empresa](decisiones/0008-apps-de-la-empresa.md), propuesta
- [0009 · Paquetes firmados](decisiones/0009-paquetes-firmados.md)
- [0010 · Respuesta y desinstalación](decisiones/0010-respuesta-y-desinstalacion.md)
- [0011 · Especificaciones y trazabilidad](decisiones/0011-especificaciones-y-trazabilidad.md)
- [0012 · Fuerza y confianza](decisiones/0012-fuerza-y-confianza.md)
- [0013 · Lector de APK propio](decisiones/0013-lector-de-apk-propio.md)
- [0014 · Crates nuevos](decisiones/0014-crates-nuevos.md)
- [0015 · Plan de remediación](decisiones/0015-plan-de-remediacion.md)
- [0016 · Ajustes al plan de remediación](decisiones/0016-ajustes-al-plan-de-remediacion.md)
- [0017 · Formato del informe para el SOC](decisiones/0017-informe-para-el-soc.md)
- [0018 · La app de quien supervisa](decisiones/0018-app-de-quien-supervisa.md)

Qué se reutiliza de otros proyectos: [reutilización](reutilizacion.md).
