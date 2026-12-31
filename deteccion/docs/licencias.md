# Licencias y fuentes

**Pendiente legal:** el repositorio no tiene licencia. No se ha añadido ninguna.

`cargo deny` rechaza toda licencia que no esté en [`deny.toml`](../nucleo-rust/deny.toml): MIT, Apache-2.0, BSD-3-Clause y Unicode-3.0. El CI lo comprueba en cada push. Las versiones exactas están en `Cargo.lock`.

## Dependencias directas

| Crate | Versión | Licencia | Uso | Llega al teléfono |
| --- | --- | --- | --- | --- |
| `serde` | 1.0.230 | MIT o Apache-2.0 | Contrato y paquete | Sí |
| `serde_json` | 1.0.157 | MIT o Apache-2.0 | Contrato y paquete | Sí |
| `sha2` | 0.11.3 | MIT o Apache-2.0 | Huella del paquete, de las claves y de la identidad de una app | Sí |
| `ed25519-dalek` | 3.0.0 | BSD-3-Clause | Comprobar la firma del paquete. Firma solo en pruebas | Sí |
| `miniz_oxide` | 0.9.1 | MIT, Zlib o Apache-2.0 | Descomprimir APK | Sí, cuando se integre el análisis |
| `unicode-security` | 0.1.4 | MIT o Apache-2.0 | Caracteres que se confunden, según UTS 39 | No: `similitud` no está enlazado con `motor` |
| `unicode-normalization` | 0.1.26 | (MIT o Apache-2.0) y Unicode-3.0 | Normalizar nombres | No, igual |
| `serde-saphyr` | 3.1.0 | MIT o Apache-2.0 | Leer reglas e indicadores YAML al compilar | No |
| `proptest` | 1.12.0 | MIT o Apache-2.0 | Pruebas | No |
| `jsonschema` | 0.67.0 | MIT | Pruebas | No |
| `libfuzzer-sys` | 0.4.13 | (MIT o Apache-2.0) y NCSA | Fuzzing | No |

### Android

| Dependencia | Versión | Licencia | Llega al teléfono |
| --- | --- | --- | --- |
| Biblioteca estándar de Kotlin | 2.0.21 | Apache-2.0 | Sí |
| Android Gradle Plugin y Gradle | 8.7.3 y 8.9 | Apache-2.0 | No |
| JUnit | 4.13.2 | EPL-1.0 | No, pruebas |
| `androidx.test` runner y ext:junit | 1.6.2 y 1.2.1 | Apache-2.0 | No, pruebas |

Gradle comprueba el SHA-256 de cada pieza con `gradle/verification-metadata.xml`. Las sumas se contrastaron el 2026-12-26 con los repositorios oficiales y con las de `cursor/fase-2-base-android-7999`. El CI usa el SDK de la imagen de GitHub y no acepta licencias: si falta una pieza, falla.

`fuzz/` es un workspace aparte y `cargo deny` no lo revisa. Además de `libfuzzer-sys` incluye `r-efi`, que ofrece MIT, Apache-2.0 o LGPL-2.1 a elección. Solo se ejecuta en el CI y no se distribuye.

Herramientas: `cargo-deny` 0.22.3 y `cargo-fuzz` 0.13.2, ambas MIT o Apache-2.0. Para dibujar los diagramas, `@mermaid-js/mermaid-cli` 12.2.0, MIT, y `puppeteer` 25.19.0, Apache-2.0, con sus dependencias fijadas por suma en `comprobar-docs/package-lock.json`. De ellas, `elkjs` ofrece EPL-2.0 o GPL-3.0 a elección: se usa con la primera. Solo se ejecutan en el CI, no se copian y no llegan a la app. Acciones de CI, fijadas por hash: `actions/checkout` 7.0.1, `actions/upload-artifact` 7.0.2 y `actions/download-artifact` 8.0.2, las tres MIT.

## Fuentes de datos

### Indicadores de stalkerware

| Dato | Valor |
| --- | --- |
| Fuente | [AssoEchap/stalkerware-indicators](https://github.com/AssoEchap/stalkerware-indicators) |
| Commit | `426156175adc84af7fbdd41486c046f9ecb40436` |
| Importado | 2026-12-26 |
| Archivos | `ioc.yaml` y `watchware.yaml`, copias exactas en [`firmas/stalkerware-indicators`](../firmas/stalkerware-indicators), con su SHA-256 en `SHA256SUMS` |
| Licencia | CC BY 4.0, declarada en su README. El repositorio no tiene archivo de licencia. [Copia de la declaración](../firmas/stalkerware-indicators/LICENCIA.md) |
| Llega al teléfono | Sí, compilada: solo paquetes y certificados, sin nombres de familias |

**La app debe mostrar la atribución**, por ejemplo en su pantalla de créditos. El paquete la incluye y el motor la entrega con `Indicadores::atribucion()`.

La fuente identifica los certificados con SHA-1. Se usa solo para comparar con ella. Lo propio usa SHA-256.

### MITRE ATT&CK

Los identificadores de técnica de las reglas y las cadenas, y la lista de técnicas vigentes de `crates/cli/tests/datos/attack-mobile-20.2.txt`, salen de [ATT&CK Mobile 20.2](https://github.com/mitre-attack/attack-stix-data), del 2026-12-23. Solo se guardan identificador y nombre, y la lista no llega al teléfono. MITRE permite usarlo con esta atribución:

> © 2026 The MITRE Corporation. This work is reproduced and distributed with the permission of The MITRE Corporation.

### Consultas puntuales

El certificado de Traccar en `firmas/reclasificacion.yaml` ya figuraba en la fuente anterior. Se contrastó con los informes públicos de [Exodus Privacy](https://reports.exodus-privacy.eu.org/en/reports/624302/) el 2026-12-26. No se copió código ni se descargó ningún APK.

Para separar la app de quien supervisa se leyeron el 2026-12-31 las fichas de Google Play y las páginas de ayuda de cada autor. Solo se citan. Están en la [decisión 0018](decisiones/0018-app-de-quien-supervisa.md).

### Certificados públicos de AOSP

Huellas SHA-1 y SHA-256 de nueve certificados de prueba, en `crates/firmas/src/publicos.rs`. Son datos calculados, no se copió código. Salen de `target/product/security` en [platform/build](https://android.googlesource.com/platform/build/+/045a3d6a3e359633a14853a5a5e1e4f2a11cbdae/target/product/security/), commit `045a3d6a3e359633a14853a5a5e1e4f2a11cbdae`: todos los que publican también su clave privada. La clave de depuración de Android Studio no figura, porque cada equipo genera la suya.

No se ha copiado código GPL, AGPL ni de MVT.
