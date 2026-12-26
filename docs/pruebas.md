# Verificación en Android

## Pruebas en el equipo de compilación

```sh
cargo fmt --manifest-path nucleo/Cargo.toml --all -- --check
cargo test --locked --manifest-path nucleo/Cargo.toml
cargo clippy --locked --manifest-path nucleo/Cargo.toml --workspace --all-targets -- -D warnings
python3 scripts/comprobar_dependencias.py
./gradlew :android:app:assemblePersonalDebug :android:app:assembleGestionadaDebug :android:app:assemblePersonalDebugAndroidTest :android:core:diseno:verifyPaparazziDebug :android:core:navegacion:testDebugUnitTest :android:app:lintPersonalDebug :android:app:lintGestionadaDebug
python3 scripts/comprobar_manifiesto.py
```

Paparazzi compara las previas de botones y tarjetas en `android/core/diseno`. El manifiesto fusionado de `personalDebug` no debe declarar `INTERNET`. `gestionadaDebug` sí lo declara.

## Pruebas instrumentadas

En un dispositivo de pruebas o un emulador desbloqueado:

```sh
./gradlew :android:app:connectedPersonalDebugAndroidTest
```

Gradle guarda el informe HTML bajo `android/app/build/reports/androidTests/connected/` y los resultados XML bajo `android/app/build/outputs/androidTest-results/connected/`. [Guía de pruebas de Android](https://developer.android.com/studio/test/command-line?hl=es-419)

## Cobertura automatizada

| Requisitos | Prueba | Qué comprueba |
| --- | --- | --- |
| FN-01 a FN-07 | `recolectaElPerfilYElNucleoDevuelveResumen` | Recolecta el perfil actual, ejecuta `EjecutarRevision` por UniFFI y comprueba que `ObtenerResumen` lee el mismo resultado. |
| FN-07 | `dirigeLaNavegacionSoloAComponentesExplicitosDeAjustes` | Resuelve una actividad del sistema, descarta el paquete de la aplicación y comprueba la URI cuando hay una ficha específica. |
| NFN-06 | `abreDesdeElLanzadorYPresentaLaMarca` | Abre la actividad principal y comprueba que el contenido se muestra. |
| Ventana segura | `inicioNoDejaFlagSecureFijoYElMecanismoCubreDialogos` | En Inicio, `FLAG_SECURE` no queda fijo. El mecanismo lo aplica y lo retira en la actividad y en un diálogo. |
| Ventana segura | `PoliticaVentanaSeguraTest` | Solo las rutas `sesion`, `alerta` y `vincular` piden ventana segura. |
| Sistema de diseño | `botones` y `tarjetas` | Captura Paparazzi de las previas de `core/diseno`. |

El flujo de integración prueba el núcleo en el equipo de compilación, ensambla las APK de las dos variantes, verifica la firma, busca `libqhawak.so` en las cuatro ABI y comprueba la alineación de 16 KB. La instrumentación se ejecuta en un emulador x86_64 con API 35 cuando hay KVM. [Flujo de integración](../.github/workflows/android.yml) · [Pruebas instrumentadas](../android/app/src/androidTest/java/pe/qapaq/qhawak/RevisionInstrumentadaTest.kt) · [Pruebas de catálogo](../nucleo/crates/dominio/src/catalogo.rs)

La matriz siguiente cubre lo que requiere una configuración controlada o un dispositivo real. [Criterios FN y NFN](requisitos.md)

## Matriz de aceptación manual

Usa un teléfono de pruebas con el que puedas cambiar las opciones y anota fabricante, modelo, API, ABI y revisión Git. Registra para cada fila el valor observado en Ajustes, el texto del informe y el resultado.

| Caso | Preparación y acción | Criterio de aceptación |
| --- | --- | --- |
| USB | Compara el interruptor activado y desactivado. Vuelve desde Opciones de desarrollador tras cada cambio. | En API 26–36, urgente al leer uno y correcto al leer cero. En API 37+, una lectura cero queda sin verificar. La revisión se actualiza al pulsar Revisar ahora. |
| Depuración inalámbrica | En API 30+, conéctate a una red Wi-Fi de pruebas y conmuta la opción en Ajustes. Repite en un emulador API 26–29. | Si el ajuste es legible, el valor coincide con Ajustes. En un sistema que omite el valor aparece «No comprobable». En API 26–29 no aplica. |
| Accesibilidad | Activa un servicio conocido del catálogo, por ejemplo TalkBack. Contrasta con un servicio de prueba propio cuyo paquete esté fuera del catálogo. | El conocido se identifica como informativo. El otro queda por revisar. |
| Administración | En un dispositivo de laboratorio con un administrador ya configurado, contrasta sus componentes con Seguridad. | La lista refleja el perfil en uso. |
| Control remoto | Compara un perfil vacío con otro que tenga una app del catálogo, por ejemplo AnyDesk. | Aparece el identificador exacto. El hallazgo queda por revisar y no abre P11. |
| Instalador | Contrasta una app instalada por Play, otra instalada por una tienda diferente y una con instalador ausente. | La de Play queda fuera de los pendientes de origen. El instalador distinto figura por nombre. La fuente ausente queda sin verificar. Qhawak no se marca si coinciden paquete y certificado. |
| Navegación provisional | Recorre las cuatro pestañas. | Inicio, Hallazgos, Apps y accesos y Ajustes se abren. P01–P13 aún no están implementadas. |
| Ciclo de vida y accesibilidad | Gira el teléfono durante una revisión y pulsa «Revisar ahora». Aumenta el tamaño del texto. | La revisión vigente finaliza. Los estados tienen texto además de color. |
