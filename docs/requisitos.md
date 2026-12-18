# Requisitos y aceptación

La unidad de evaluación es una revisión del perfil Android actual. En las pruebas manuales conviene registrar el modelo, el nivel de API, la revisión de Git, el estado observado en Ajustes y el resultado mostrado después de regresar a la app. Las tablas definen criterios de aceptación. El resultado de cada ejecución se registra por separado.

## Requisitos funcionales (FN)

| ID | Función | Criterio de aceptación |
| --- | --- | --- |
| FN-01 | Revisar depuración USB | Comparar los dos estados del interruptor con el informe. Una lectura fiable de activación se marca en rojo y una de desactivación en verde, ambas con texto. Si el valor está oculto o Android puede enmascararlo, el estado es «Sin verificar» y permite abrir Opciones de desarrollador. |
| FN-02 | Revisar depuración inalámbrica | En Android 11 o posterior, contrastar el interruptor de vinculación inalámbrica en ambos estados. Un dato ausente o restringido requiere verificación manual. En Android 8–10 el informe explica el requisito de versión. |
| FN-03 | Enumerar servicios de accesibilidad activos | Con un servicio activo del catálogo y otro ajeno a él, verificar que aparecen sus componentes. El primero se identifica como conocido por paquete y el segundo se marca «Revisar». Desactivar uno y volver a la app debe retirarlo de la lista. |
| FN-04 | Enumerar administradores del dispositivo | Con un administrador activo en el perfil, comprobar paquete y componente. El botón abre Seguridad y la fila orienta hacia las aplicaciones de administración. Una consulta correcta sin componentes muestra «Sin hallazgos». |
| FN-05 | Detectar herramientas de control remoto | Instalar en un perfil de prueba un paquete del catálogo, por ejemplo QuickSupport. Verificar su identificador y abrir la ficha de la app desde el hallazgo. El ensayo del motor comprueba coincidencias exactas de las familias principales. |
| FN-06 | Revisar el origen de las aplicaciones de usuario | Comparar una app cuyo instalador registrado sea Google Play, una con otra tienda registrada y una con instalador ausente. La primera queda fuera de los hallazgos de origen, la segunda identifica la tienda y la tercera muestra «Sin verificar». Incluir en la comparación la propia APK. |
| FN-07 | Guiar la corrección manual | Tocar una acción y comprobar que se abre la pantalla específica o, si el dispositivo la rechaza, Ajustes generales con aviso. Al modificar una opción y regresar, el informe debe reflejar la nueva lectura. Abrir una pantalla por sí solo conserva el ajuste existente. |
| FN-08 | Facilitar la revisión posterior a la instalación | En el pie del informe, abrir el permiso de instalación de apps desconocidas. La explicación permite identificar el navegador o gestor de archivos al que se concedió el permiso. Volver a revisar después de desactivarlo. |

La depuración depende de la API y del fabricante. Los servicios, administradores e instaladores tienen semánticas distintas. Para escoger casos concretos por versión y entender los falsos negativos posibles, consultar la tabla de fuentes. [Qué puede observar la aplicación](fuentes-android.md)

## Requisitos no funcionales (NFN)

| ID | Atributo | Criterio de aceptación y método |
| --- | --- | --- |
| NFN-01 | Privacidad local | Revisar el manifiesto fusionado de la variante que se distribuye y comprobar la ausencia del permiso de Internet. Ejecutar la revisión sin conectividad. Verificar por inspección que el inventario se conserva en memoria y que las rutas de consulta y presentación carecen de persistencia y telemetría. |
| NFN-02 | Fluidez de la interfaz | Perfilar una revisión con Android Studio en un dispositivo identificado. Las consultas a paquetes, lectura de instaladores y clasificación deben ejecutarse fuera del hilo principal. Medir por separado el tiempo hasta el informe y los tiempos de fotograma al desplazar una lista extensa. Registrar el número de paquetes y las condiciones de la medición. |
| NFN-03 | Coste de clasificación | Verificar en el puente una llamada JNI por lote no vacío, paquetes deduplicados y correspondencia de una marca por paquete. Ejecutar el benchmark Rust con el mismo equipo y versión del compilador al comparar revisiones. Este ensayo mide el cotejo puro y requiere una medición adicional en Android para cuantificar el tiempo total. |
| NFN-04 | Accesibilidad de la interfaz | Con TalkBack, recorrer encabezados, resultados y acciones. Cada estado dispone de texto además de color y el botón de cada hallazgo identifica su destino por nombre. Con tamaño de fuente ampliado, confirmar que se alcanzan las acciones mediante desplazamiento y que sus objetivos táctiles tienen al menos 48 dp de altura. |
| NFN-05 | Ciclo de vida y resultados vigentes | Iniciar una revisión, abrir Ajustes o rotar el teléfono y regresar. Una generación anterior no debe sobrescribir el informe más reciente. Al producirse un error de lectura, la sección correspondiente muestra incertidumbre y se conservan las comprobaciones que pudieron completarse. |
| NFN-06 | Compatibilidad de la APK | Ensamblar la variante de depuración y examinar su manifiesto y bibliotecas con APK Analyzer. Verificar el SDK mínimo 26 y una biblioteca para cada ABI configurada. Instalar la APK en al menos un dispositivo o emulador de las ABI empaquetadas y abrir el informe. |
| NFN-07 | Interpretación de resultados | Comprobar que control remoto informa de instalación, accesibilidad informa del componente y origen informa del instalador registrado. El texto de alcance debe explicar el perfil observado y la posibilidad de que un programa malicioso pase inadvertido. |

## Trazabilidad de implementación

| Requisitos | Puntos de inspección |
| --- | --- |
| FN-01 a FN-06, NFN-05 y NFN-07 | Lecturas de Android por sección, hilo de consulta y captura de lecturas fallidas. [Inspector.kt](../app/src/main/java/pe/qapaq/qhawak/Inspector.kt) |
| FN-01 a FN-08, NFN-04, NFN-05 y NFN-07 | Reglas de interpretación: estado, texto y destino de cada hallazgo, fiabilidad del cero USB por API, instalador, marcas del catálogo, resumen, nombre de cada botón y limpieza de etiquetas. Cada regla cita su requisito. [Reglas.kt](../app/src/main/java/pe/qapaq/qhawak/Reglas.kt) · [ADR 0003](adr/0003-reglas-en-la-jvm.md) |
| FN-01 a FN-08, NFN-03, NFN-04, NFN-05 y NFN-07 | Pruebas JVM con el requisito como prefijo del nombre y pruebas del formato del lote. [ReglasTest.kt](../app/src/test/java/pe/qapaq/qhawak/ReglasTest.kt) · [LoteTest.kt](../app/src/test/java/pe/qapaq/qhawak/LoteTest.kt) · [Plan de pruebas](pruebas.md) |
| FN-03, FN-05 y NFN-03 | Identificadores exactos del catálogo, constantes de marca, pruebas de clasificación, formato del lote, enlace JNI y benchmark. [lib.rs](../native/src/lib.rs) · [Motor.kt](../app/src/main/java/pe/qapaq/qhawak/Motor.kt) · [Contrato de marcas](adr/0005-contrato-de-marcas.md) · [Procedimiento de medición](motor.md) |
| NFN-02 | Secciones de traza `qhawak:revisar`, `qhawak:inventario`, `qhawak:clasificar` y `qhawak:origen`, visibles al grabar una traza del sistema en el Profiler de Android Studio o en Perfetto. [Inspector.kt](../app/src/main/java/pe/qapaq/qhawak/Inspector.kt) |
| FN-07, FN-08, NFN-02, NFN-04, NFN-05 y NFN-07 | Ciclo de vida de la actividad, cola de ejecución, lista reciclable, estados, botones y rutas de Ajustes. [MainActivity.kt](../app/src/main/java/pe/qapaq/qhawak/MainActivity.kt) |
| NFN-01 y NFN-06 | Permisos declarados, configuración de aplicación, lint, compilación, empaquetado por arquitectura y comprobación automática con `aapt2` del permiso de Internet, el SDK mínimo y las ABI en las APK de depuración y publicación. [Manifiesto](../app/src/main/AndroidManifest.xml) · [Módulo Android](../app/build.gradle.kts) · [Reglas de R8](../app/proguard-rules.pro) · [Configuración de lint](../app/lint.xml) · [Integración Rust](../app/native.gradle.kts) · [Flujo de integración](adr/0004-verificacion-por-capas.md) |
