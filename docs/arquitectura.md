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
        servicios["Servicios y proveedores del sistema<br/>Ajustes globales, accesibilidad, políticas y paquetes"]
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
        inspector["Inspector · Kotlin<br/>Lectura y construcción de secciones"]
        puente["Motor · Kotlin<br/>Codificación del lote y validación del tamaño"]
        rust["libqhawak · Rust<br/>Clasificación exacta de identificadores"]
        ui -->|"Ejecuta revisar en un hilo de trabajo"| inspector
        inspector -->|"Entrega paquetes únicos"| puente
        puente -->|"Una llamada JNI por lote no vacío"| rust
        rust -->|"Una marca por identificador, en orden"| puente
        inspector -->|"Secciones, hallazgos y destinos"| ui
    end
    inspector -->|"Consulta"| sdk["Servicios de Android"]
    ui -->|"Abre"| ajustes["Ajustes"]
```

El clasificador recibe identificadores de paquete. Las etiquetas de las aplicaciones, los nombres de los componentes, el instalador, la representación visual de un hallazgo y las decisiones sobre cada ajuste permanecen en Kotlin. Este reparto mantiene el código que depende del fabricante y del nivel de API junto a las consultas que lo producen. [Decisión sobre el motor nativo](adr/0002-motor.md)

## Recorrido de una revisión

1. Al entrar, reanudar la actividad o tocar «Volver a revisar», la actividad inicia una generación de revisión y muestra el progreso. Un ejecutor de un solo hilo realiza las consultas.
2. El inspector obtiene el inventario visible y los servicios de accesibilidad activos. Deduplica sus paquetes para clasificarlos en un lote y asocia cada marca a su identificador.
3. El inspector construye cinco secciones. Una lectura fallida produce un resultado sin verificar en la comprobación afectada. Si el motor nativo falla, las comprobaciones independientes, como administración y origen, pueden continuar.
4. La actividad publica el informe en el hilo principal si corresponde a la generación vigente. Al detenerse, invalida la generación y solicita cancelar la tarea. La lista reutiliza las vistas de los elementos visibles.
5. Cada acción usa el destino asociado al hallazgo. Si falta la pantalla específica o Android deniega su apertura, la actividad intenta abrir los ajustes generales y explica el cambio. Al regresar se vuelven a consultar los datos.

## Límites de confianza

| Límite | Información que lo cruza | Cómo se interpreta |
| --- | --- | --- |
| Android → APK | Ajustes expuestos, componentes, paquetes visibles e instalador registrado | Cada dato describe lo que el perfil permite observar en ese momento. Los estados desconocidos aparecen en el informe y tienen acceso a revisión manual cuando corresponde. |
| Aplicaciones instaladas → informe | Etiquetas legibles e identificadores aportados por el inventario | Se quitan los controles bidireccionales de la etiqueta antes de mostrarla o leerla con TalkBack. Si queda vacía se usa el paquete. El identificador del componente o paquete figura en el detalle. |
| Kotlin → biblioteca nativa | Lote UTF-8 delimitado por bytes cero | El puente comprueba la cardinalidad de la respuesta. Una marca corresponde al paquete de la misma posición. Este límite de representación comparte los permisos de la APK. |
| Informe → Ajustes | Acción de Android y, para detalles de una aplicación, URI de su paquete | Se consulta a Android qué paquetes del sistema ofrecen Ajustes generales y qué actividad exportada de esos paquetes atiende la acción. Se abre el componente explícito. Si el fabricante separó esa pantalla en otra app, se intenta Ajustes generales sin URI. |

La cobertura y sus diferencias por versión están documentadas junto a las referencias del SDK. Los requisitos tienen criterios de aceptación independientes para distinguir clasificación, navegación y observación del dispositivo. [Fuentes de Android](fuentes-android.md) · [Requisitos y aceptación](requisitos.md)
