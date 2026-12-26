# Verificación en Android

## Pruebas instrumentadas

En un dispositivo de pruebas o un emulador desbloqueado, ejecuta la tarea desde la raíz. En Windows usa `gradlew.bat` y en Linux o macOS usa `./gradlew`.

```sh
./gradlew :android:app:connectedDebugAndroidTest
```

Gradle guarda el informe HTML bajo `android/app/build/reports/androidTests/connected/` y los resultados XML bajo `android/app/build/outputs/androidTest-results/connected/`. [Guía de pruebas de Android](https://developer.android.com/studio/test/command-line?hl=es-419)

## Cobertura automatizada

| Requisitos | Prueba | Qué comprueba |
| --- | --- | --- |
| FN-01 a FN-07 | `consultaElPerfilYAsociaLosPendientesConAjustes` | Consulta el perfil actual, valida secciones y destinos de los pendientes y contrasta el instalador de la propia APK con una segunda lectura de Android. |
| FN-03, FN-05, NFN-03 | `cargaLaBibliotecaNativaYConservaElOrdenDelLote` | Carga la biblioteca en Android y compara las marcas de un lote con coincidencias, nombres desconocidos y un duplicado. |
| FN-07 | `dirigeLaNavegacionSoloAComponentesExplicitosDeAjustes` | Resuelve una actividad del sistema, descarta el paquete de la aplicación y comprueba la URI cuando hay una ficha específica. |
| NFN-04, NFN-07 | `conservaLasLetrasOriginalesYQuitaLosControlesDeDireccion` | Comprueba texto con escritura de derecha a izquierda, controles bidireccionales, saltos de línea y el identificador usado cuando la etiqueta queda vacía. |
| NFN-06 | `abreDesdeElLanzadorYPresentaLaRevision` | Abre la actividad principal y busca su cabecera visible. |
| NFN-02, NFN-05 | `unaRevisionCanceladaLiberaElHiloDeConsulta` | Ejecuta el inspector en un hilo ya interrumpido y comprueba que termina por cancelación antes de consultar el perfil. |

El flujo de integración prueba el clasificador en el equipo de compilación, ensambla las APK de aplicación y de pruebas, verifica la firma de la aplicación y busca `libqhawak.so` en las cuatro ABI. La instrumentación se ejecuta en un emulador x86_64 con API 35. Para asociar un resultado con una APK, comprueba la revisión Git de la ejecución, el resultado del paso **Probar en Android 35** y la suma del artefacto. [Flujo de integración](../.github/workflows/android.yml) · [Pruebas instrumentadas](../android/app/src/androidTest/java/pe/qapaq/qhawak/RevisionInstrumentadaTest.kt) · [Pruebas de catálogo](../nucleo/src/lib.rs)

La matriz siguiente cubre lo que requiere una configuración controlada o un dispositivo real, como contrastar interruptores con Ajustes, navegar con TalkBack y verificar las pantallas de distintos fabricantes. Los tiempos de revisión y desplazamiento se miden en el teléfono. [Criterios FN y NFN](requisitos.md)

## Matriz de aceptación manual

Usa un teléfono de pruebas con el que puedas cambiar las opciones y anota fabricante, modelo, API, ABI y revisión Git. Registra para cada fila el valor observado en Ajustes, el texto del informe y el resultado. Estos casos son un protocolo reproducible para la validación pendiente en cada modelo.

| Caso | Preparación y acción | Criterio de aceptación |
| --- | --- | --- |
| USB | Compara el interruptor activado y desactivado. Vuelve desde Opciones de desarrollador tras cada cambio. | En API 26–36, rojo al leer uno y verde al leer cero. En API 37+, una lectura cero queda sin verificar. La revisión se actualiza al regresar. |
| Depuración inalámbrica | En API 30+, conéctate a una red Wi-Fi de pruebas y conmuta la opción en Ajustes. Repite en un emulador API 26–29. | Si el ajuste es legible, el valor y el texto coinciden con Ajustes. En un sistema que omite el valor aparece «Sin verificar». En API 26–29 se explica la versión requerida. |
| Accesibilidad | Activa un servicio conocido del catálogo, por ejemplo TalkBack. Contrasta con un servicio de prueba propio cuyo paquete esté fuera del catálogo. | Aparecen los componentes habilitados. El conocido se identifica como informativo. El otro pide revisión y abre Accesibilidad. Al deshabilitarlo desaparece tras volver. |
| Administración | En un dispositivo de laboratorio con un administrador ya configurado, contrasta sus componentes con Seguridad. Repite con un perfil sin administradores. | La lista refleja el perfil en uso, cada entrada abre Seguridad y el estado vacío se describe de forma explícita. |
| Control remoto | Compara un perfil vacío con otro que tenga una app del catálogo, por ejemplo AnyDesk. Abre sus detalles desde el informe. | Aparece el identificador exacto en el segundo perfil y se abre la ficha de esa app. Una etiqueta visual similar por sí sola carece de efecto. |
| Instalador | Contrasta una app instalada por Play, otra instalada por una tienda diferente y una con instalador ausente. Usa la propia APK de pruebas cuando proceda. | La de Play queda fuera de los pendientes de origen. El instalador distinto figura por nombre. La fuente ausente queda sin verificar. Cada hallazgo abre la ficha correcta. |
| Navegación y preferencias | Toca el acceso a instalaciones desconocidas y selecciona el navegador o gestor de archivos utilizado. Comprueba también la navegación de un fabricante que omita algún destino. | El usuario puede revocar el permiso del instalador en Ajustes. Ante un destino indisponible se abre Ajustes generales o se indica la ruta manual. |
| Ciclo de vida y accesibilidad | Gira el teléfono durante una revisión, cambia de aplicación, regresa y pulsa «Volver a revisar». Aumenta el tamaño del texto y recorre las tarjetas con TalkBack. | La revisión vigente finaliza y los botones corresponden al hallazgo visible. Los estados tienen texto distinguible con el lector de pantalla y al prescindir del color. |

Para probar USB desconectado sin perder el informe al desactivar ADB, abre la aplicación desde el lanzador del propio teléfono. Al terminar, devuelve cada ajuste a su valor anterior. Para registrar resultados utiliza datos ficticios o una descripción anonimizada del perfil.
