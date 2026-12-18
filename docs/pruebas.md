# Verificación en Android

## Pruebas instrumentadas

En un dispositivo de pruebas o un emulador desbloqueado, ejecuta la tarea desde la raíz. En Windows usa `gradlew.bat` y en Linux o macOS usa `./gradlew`.

```sh
./gradlew :app:connectedDebugAndroidTest
```

El informe HTML queda en `app/build/reports/androidTests/connected/debug/index.html` con Android Gradle Plugin 8. El conjunto abre la actividad desde el lanzador, realiza una consulta del perfil, contrasta el instalador de la propia app con Android y envía un lote a la biblioteca Rust mediante JNI. El lote contiene coincidencias exactas, identificadores ajenos y una entrada repetida para comprobar su posición en la respuesta. También se verifica la selección de componentes explícitos de Ajustes, el rechazo del propio paquete como destino y la limpieza de controles bidireccionales en etiquetas multilingües.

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
