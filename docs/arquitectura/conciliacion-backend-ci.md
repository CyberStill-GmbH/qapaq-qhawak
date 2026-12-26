# Conciliación con `dotcita/qhawak-backend-ci`

La arquitectura oficial es la de `cursor/fase-2-base-android-7999`. La rama `dotcita/qhawak-backend-ci` no se fusiona, no se modifica y no se borra. Este documento registra qué se conserva de sus commits. El rango `main..dotcita/qhawak-backend-ci` contiene 12 commits, no 10.

Fuente de los ADR 0003 a 0009: rama `dotcita/qhawak-backend-ci`, commit `be2b984848349b311d76c3e6b21b1d44efad71aa`.

## Commits

| Commit | Elemento | Decisión | Destino | Responsable | Estado |
| --- | --- | --- | --- | --- | --- |
| `ce0e1b1` | Separar reglas del informe y ampliar verificación | Conservar la idea de reglas puras; no portar `Reglas.kt`. | ADR 0003; dominio Rust | Motor de detección, fase B | Reemplazado en parte |
| `669a7f0` | Destino de cada acción y validación de marcas | Conservar el requisito de nombrar el destino; el contrato JNI no se porta. | ADR 0005; NFN-04 | App Android | Reemplazado en parte |
| `411f353` | ADR 0003 a 0006 | Traer texto y número; cambiar solo el estado. | `docs/adr/` | Documentación | Hecho |
| `67b44de` | Verificar privacidad y compatibilidad en la APK | Rescatar comprobaciones de APK que aún faltan; ver propuesta de CI. | CI | App Android | Pendiente de decisión |
| `7eda553` | Endurecer motor y declarar catálogo con fuentes | No copiar el crate JNI. El catálogo oficial sigue en `nucleo/crates/dominio`. Faltan fuentes y cinco paquetes. | ADR 0007 | Motor de detección | Pendiente |
| `2c7d590` | FN-09 a FN-12 | Anotar como pendientes. No implementar en esta conciliación. | `docs/requisitos.md`, ADR 0008 | Motor de detección | Pendiente |
| `fefd6b8` | Documentar endurecimiento y FN-09 a FN-12 | Traer ADR 0007 y 0008 con estado nuevo. | `docs/adr/` | Documentación | Hecho |
| `b08aa69` | Backend de catálogo y disco del emulador | No integrar `backend/`. El ajuste de disco del emulador se propone, no se porta el servicio. | CI | App Android | No integrar backend |
| `536862c` | Separar pruebas Android para reservar disco | Proponer job instrumentado aparte. | CI | App Android | Pendiente de decisión |
| `0f6cea0` | Diagnóstico de disco previo al emulador | Proponer `df` antes del emulador. | CI | App Android | Pendiente de decisión |
| `d9bf38a` | Comparación local de versiones del catálogo | No portar el comparador ni el backend. | — | — | No integrar |
| `be2b984` | Alertas, cobertura y reporte voluntario | Conservar ADR 0009 como pendiente. No portar el reporte. | ADR 0009 | Producto | Pendiente |

## Archivos en conflicto, comparados a mano

| Archivo | Qué sigue siendo cierto | Qué no se rescata |
| --- | --- | --- |
| `.github/workflows/android.yml` | Capas baratas primero, `fmt`, `clippy`, pruebas, lint, APK y emulador. | Backend, exportación de catálogo, `app/` y acciones sin hash. |
| `.gitignore` | Ignorar artefactos de Gradle, APK, claves y `__pycache__/` de los scripts Python. | `native/target/` pasa a `nucleo/target/`. |
| `CONTRIBUTING.md` | Pedir fuente del paquete y prueba de coincidencia exacta. | Rutas `app/` y `Motor.kt`. |
| `README.md` | APK de prueba fuera de Play y SHA-256. | Un solo `applicationId` y ausencia de persistencia. |
| `docs/motor.md` | Compilar `libqhawak.so` y el benchmark. | Rutas `native/` y JNI. |
| `docs/pruebas.md` | Matriz manual en teléfono. | Pruebas JVM de `Reglas.kt`. |
| `docs/requisitos.md` | FN-01 a FN-08. Los criterios de FN-09 a FN-12 se anotan como pendientes, con el texto de origen. | FN-13 a FN-15 y NFN-08/09 no se pidieron. NFN-01 de esa rama niega la persistencia; aquí la revisión sí se guarda. |
| `app/*` y `native/*` | Catálogo y comprobaciones actuales. | El árbol oficial es `android/` y `nucleo/`. |

## Detecciones que faltan mientras tanto

- FN-09 Opciones de desarrollador
- FN-10 Bloqueo de pantalla
- FN-11 Acceso a notificaciones
- FN-12 VPN activa
- Paquetes de catálogo de esa rama que no están aquí: `com.anydesk.adcontrol.ad1`, `com.logmein.rescuemobile`, `com.splashtop.sos`, `com.splashtop.streamer.addon.knox`, `com.zoho.assist.agent`
- FN-13 a FN-15 (alertas, cobertura y reporte) del ADR 0009

`Reglas.kt` no se porta. El motor de detección deberá cubrir esos casos detrás de `MotorDeteccion`.

## Controles de CI de esa rama que aquí faltan

Propuesta, sin aplicarlos en este cambio:

1. `concurrency` con `cancel-in-progress`.
2. `cargo clippy` también para `aarch64-linux-android`.
3. Ensamblar `personalRelease` y comprobar la APK con `aapt2 dump permissions` y `minSdk` 26.
4. Separar el job instrumentado y registrar `df` antes del emulador.
5. Publicar informes de lint y pruebas aunque falle una capa.
6. Comprobar `INTERNET` también en la APK, no solo en el manifiesto fusionado.

No se proponen las pruebas del backend ni la exportación del catálogo.
