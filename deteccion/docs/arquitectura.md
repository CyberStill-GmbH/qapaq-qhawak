# Arquitectura del motor de detección

Estado: fase E, con la D aplazada. Existen el núcleo en Rust, los indicadores, doce reglas, el recolector de Android, los paquetes firmados y la respuesta guiada, sin conexión con la app. Lo planeado se indica como tal.

## C4 · Contenedores

```mermaid
flowchart LR
    persona["Persona"]
    subgraph app["Qapaq Qhawak"]
        ui["Interfaz · otra rama"]
        rec["Recolector Kotlin<br/>EXISTE · sin enlazar"]
        motor["Núcleo Rust<br/>EXISTE · sin enlazar"]
        almacen[("Línea base, casos y paquete<br/>EXISTE · sin enlazar")]
    end
    subgraph compilacion["Equipo de compilación"]
        yaml["Reglas e indicadores YAML"]
        lab["qhawak-lab<br/>EXISTE"]
    end
    android["Servicios de Android"]
    persona --> ui
    ui --> rec
    rec -->|"consulta"| android
    rec -->|"observaciones JSON v1"| motor
    motor -->|"informe JSON v1"| ui
    motor <-->|"puertos de almacén"| almacen
    yaml --> lab
    lab -->|"paquete incluido o firmado"| motor
```

## C4 · Componentes

```mermaid
flowchart TB
    cli["cli<br/>qhawak-lab, almacén en archivo"]
    reglas["reglas<br/>validación, evaluación, paquete<br/>compilador YAML opcional"]
    firmas["firmas<br/>indicadores y tiendas<br/>importador YAML opcional"]
    aplicacion["aplicacion<br/>casos de uso, puertos, contrato JSON"]
    dominio["dominio<br/>señales, hallazgos, línea base"]
    motor["motor<br/>entrada única de la app"]
    cli --> motor
    motor --> reglas
    motor --> firmas
    motor --> aplicacion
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
| `aplicacion` | `revisar`, `aceptar_cambios`, `borrar_datos`, `abrir_paquete`, `instalar_paquete` y los casos de respuesta, con `actualizar_casos`; puertos `EvaluadorReglas`, `CatalogoIndicadores`, `VerificadorPaquetes`, `LectorContenido`, `AlmacenLineaBase`, `AlmacenPaquetes` y `AlmacenCasos`; contrato | `serde`, `serde_json` |
| `reglas` | Implementa `EvaluadorReglas`; lee y escribe el paquete compilado | Las anteriores. `serde-saphyr` solo con la función `compilador` |
| `firmas` | Implementa `CatalogoIndicadores`: compara cada app con los indicadores y las tiendas. Implementa `VerificadorPaquetes`: comprueba la huella o la firma | Las mismas que `reglas`, más `sha2` y `ed25519-dalek` |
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

`analisis-apk` (fase D) está aplazado hasta medir en un arm64 real y no se ha creado, para no dejar un crate vacío. En Android, los almacenes del paquete y de los casos **no existen todavía**: hoy solo hay el de la línea base.

## Flujo de una revisión

```mermaid
sequenceDiagram
    participant R as Recolector
    participant C as contrato
    participant V as revisar
    participant A as AlmacenLineaBase
    participant I as CatalogoIndicadores
    participant E as EvaluadorReglas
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
    end
    V->>A: guardar, salvo si la lectura falló
    V-->>R: informe
```

La fecha es un dato de entrada: el núcleo no consulta el reloj, la red ni el sistema de archivos. Las mismas entradas, en cualquier orden, producen los mismos bytes.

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
