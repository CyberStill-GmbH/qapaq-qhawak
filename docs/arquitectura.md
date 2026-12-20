# Arquitectura de Qapaq Qhawak

Qapaq Qhawak responde a dos preguntas de la persona que sostiene el teléfono: qué puede observar la aplicación en su perfil de Android y dónde puede revisar cada hallazgo. La unidad de despliegue es una APK. Una revisión se ejecuta bajo demanda y sus resultados viven en memoria durante la sesión.

## C4 · Nivel 1 · Contexto

```mermaid
flowchart LR
    persona["Persona que revisa su teléfono"]
    sistema["Qapaq Qhawak<br/>Revisión local de Android"]
    android["Android del perfil actual<br/>Servicios del sistema y Ajustes"]
    persona -->|"Lee los hallazgos y elige qué revisar"| sistema
    sistema -->|"Consulta indicadores y solicita abrir Ajustes"| android
    android -->|"Devuelve datos visibles para la aplicación"| sistema
    persona -->|"Confirma o cambia opciones en Ajustes"| android
```

## C4 · Nivel 2 · Contenedores

```mermaid
flowchart TB
    persona["Persona usuaria"]
    subgraph q["Qapaq Qhawak"]
        app["Aplicación Android · APK<br/>Proceso de la aplicación<br/>Kotlin en ART y biblioteca nativa Rust"]
    end
    subgraph movil["Plataforma Android"]
        servicios["Servicios y proveedores del sistema<br/>Ajustes globales y seguros, accesibilidad, políticas,<br/>bloqueo, conectividad y paquetes"]
        ajustes["Aplicación Ajustes<br/>Interfaz del sistema o del fabricante"]
    end
    persona -->|"Inicia una revisión"| app
    app -->|"Lee mediante el SDK del sistema"| servicios
    app -->|"Envía un Intent tras una pulsación"| ajustes
    persona -->|"Acciona el interruptor"| ajustes
```

Kotlin y Rust comparten proceso, identidad de aplicación y ciclo de vida. La APK contiene una biblioteca `libqhawak.so` por arquitectura de CPU compatible. Android selecciona la biblioteca al cargarla. El catálogo viaja con esa biblioteca y cambia mediante una actualización de la aplicación. [Compilación del motor](motor.md)

## C4 · Nivel 3 · Componentes

```mermaid
flowchart LR
    subgraph app["Proceso de Qapaq Qhawak"]
        ui["MainActivity · Kotlin<br/>Presentación, ciclo de vida y acciones"]
        inspector["Inspector · Kotlin<br/>Lecturas de Android y construcción de secciones"]
        reglas["Reglas · Kotlin puro<br/>Estado, texto y destino de cada hallazgo"]
        puente["Motor · Kotlin<br/>Codificación del lote y validación del tamaño"]
        rust["libqhawak · Rust<br/>Catálogo con fuentes y clasificación exacta<br/>Pánicos contenidos en la frontera"]
        ui -->|"Ejecuta revisar en un hilo de trabajo"| inspector
        inspector -->|"Entrega paquetes únicos"| puente
        puente -->|"Una llamada JNI por lote no vacío"| rust
        rust -->|"Una marca por identificador, en orden"| puente
        inspector -->|"Valores leídos y marcas"| reglas
        reglas -->|"Hallazgos"| inspector
        inspector -->|"Secciones, hallazgos y destinos"| ui
        ui -->|"Resumen y nombre de cada destino"| reglas
    end
    inspector -->|"Consulta"| sdk["Servicios de Android"]
    ui -->|"Abre"| ajustes["Ajustes"]
```

El clasificador recibe identificadores de paquete. Las etiquetas de las aplicaciones, los nombres de los componentes, el instalador, la representación visual de un hallazgo y las decisiones sobre cada ajuste permanecen en Kotlin. Este reparto mantiene el código que depende del fabricante y del nivel de API junto a las consultas que lo producen. [Decisión sobre el motor nativo](adr/0002-motor.md)

Dentro de Kotlin, el inspector lee Android y las reglas interpretan lo leído. Las reglas son funciones puras: reciben la cadena de un ajuste, el nivel de API, un paquete con su marca o el instalador registrado, y devuelven un hallazgo. No llaman a Android en tiempo de ejecución, de modo que se prueban en la JVM sin dispositivo. La actividad usa también las reglas para el resumen de la cabecera, el destino del pie y el nombre que muestra cada botón. [Separación de reglas y lecturas](adr/0003-reglas-en-la-jvm.md)

Las marcas del clasificador son bits disjuntos declarados con el mismo nombre en Rust y en Kotlin. Una prueba instrumentada compara la respuesta de la biblioteca real con las constantes de Kotlin. [Contrato de marcas](adr/0005-contrato-de-marcas.md)

El catálogo se declara una sola vez en Rust con el producto y la fuente pública de cada identificador. La misma declaración genera la tabla y la búsqueda. [Endurecimiento del motor](adr/0007-endurecimiento-del-motor.md) · [Catálogo](motor.md#catálogo)

La interfaz usa vistas del framework y el tema Material del sistema. La APK no incluye bibliotecas AndroidX. [Interfaz sin AndroidX](adr/0006-interfaz-sin-androidx.md)

## Recorrido de una revisión

1. Al entrar, reanudar la actividad o tocar «Volver a revisar», la actividad inicia una generación de revisión y muestra el progreso. Un ejecutor de un solo hilo realiza las consultas.
2. El inspector obtiene el inventario visible, los servicios de accesibilidad activos y los componentes con acceso a notificaciones. Deduplica sus paquetes para clasificarlos en un solo lote y asocia cada marca a su identificador. Pasa cada lectura a la regla correspondiente.
3. El inspector construye ocho secciones, en este orden:

   | Sección | Contenido | Requisitos |
   | --- | --- | --- |
   | Depuración | Opciones de desarrollador, depuración USB y depuración inalámbrica | FN-09, FN-01, FN-02 |
   | Bloqueo de pantalla | Si el perfil exige PIN, patrón o contraseña | FN-10 |
   | Servicios de accesibilidad | Servicios habilitados y su marca | FN-03 |
   | Acceso a notificaciones | Componentes con acceso y su marca | FN-11 |
   | Administración del dispositivo | Administradores activos | FN-04 |
   | Red privada virtual | VPN en la red activa | FN-12 |
   | Control remoto | Paquetes del catálogo instalados | FN-05 |
   | Origen de las aplicaciones | Instalador registrado de las apps de usuario | FN-06 |

   Una lectura fallida produce un resultado sin verificar en la comprobación afectada. Si el motor nativo falla, las secciones que dependen del catálogo quedan sin verificar y las independientes, como bloqueo, administración, VPN y origen, continúan.
4. La actividad publica el informe en el hilo principal si corresponde a la generación vigente. Al detenerse, invalida la generación y solicita cancelar la tarea. La lista reutiliza las vistas de los elementos visibles.
5. Cada acción usa el destino asociado al hallazgo. Si falta la pantalla específica o Android deniega su apertura, la actividad intenta abrir los ajustes generales y explica el cambio. Al regresar se vuelven a consultar los datos.
6. La cabecera publica la cobertura del inventario por separado del número de señales. Una alerta de app añade su siguiente paso. Si la persona abre su vista previa, se proyecta solo un paquete, un motivo permitido y la versión del catálogo; el selector del sistema se abre después de confirmar. [ADR 0009](adr/0009-alertas-cobertura-y-reporte.md)

## Límites de confianza

| Límite | Información que lo cruza | Cómo se interpreta |
| --- | --- | --- |
| Android → APK | Ajustes expuestos, componentes, paquetes visibles, instalador registrado, estado del bloqueo y capacidades de la red activa | Cada dato describe lo que el perfil permite observar en ese momento. Los estados desconocidos aparecen en el informe y tienen acceso a revisión manual cuando corresponde. |
| Aplicaciones instaladas → informe | Etiquetas legibles e identificadores aportados por el inventario | Se quitan los controles bidireccionales de la etiqueta antes de mostrarla o leerla con TalkBack. Si queda vacía se usa el paquete. El identificador del componente o paquete figura en el detalle. |
| Kotlin → biblioteca nativa | Lote UTF-8 delimitado por bytes cero | El puente comprueba la cardinalidad de la respuesta y que cada marca pertenece al contrato. Una marca corresponde al paquete de la misma posición. La función JNI contiene cualquier pánico con `catch_unwind` y lo convierte, igual que un error de la JVM, en una excepción Java. El inspector la captura y la revisión continúa con el catálogo «Sin verificar». Este límite de representación comparte proceso y permisos con la APK. [ADR 0007](adr/0007-endurecimiento-del-motor.md) |
| Informe → Ajustes | Acción de Android y, para detalles de una aplicación, URI de su paquete | Se consulta a Android qué paquetes del sistema ofrecen Ajustes generales y qué actividad exportada de esos paquetes atiende la acción. Se abre el componente explícito. Si el fabricante separó esa pantalla en otra app, se intenta Ajustes generales sin URI. |
| Vista previa → selector de Android | Texto de una sola señal tras confirmación | El selector no tiene destinatario predefinido. No se crea un archivo ni se concede acceso a una URI. La aplicación de destino queda fuera del control de Qhawak. |

La cobertura y sus diferencias por versión están documentadas junto a las referencias del SDK. Los requisitos tienen criterios de aceptación independientes para distinguir clasificación, navegación y observación del dispositivo. [Fuentes de Android](fuentes-android.md) · [Requisitos y aceptación](requisitos.md)
