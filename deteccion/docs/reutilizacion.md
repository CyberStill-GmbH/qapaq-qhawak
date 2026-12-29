# Reutilización de código abierto

**En breve.** Qué existe ya, con qué licencia y qué hacemos con ello. Llega al teléfono una sola dependencia nueva, `miniz_oxide`; S05 añade `unicode-security`, que aún no llega. De AndroDR se aprenden ideas sin copiar nada. YARA-X espera a medirse en un arm64 real. Consultado el 2026-12-28.

## Decisiones

| Proyecto | Versión revisada | Licencia | Decisión |
| --- | --- | --- | --- |
| [AndroDR](https://github.com/yasirhamza/AndroDR), código | Commit `bb6d19d916fcdaf0547e190ab53add49cb361fd4` | Apache-2.0 | **Aprender la idea** |
| [android-sigma-rules](https://github.com/android-sigma-rules/rules), reglas y datos de AndroDR | Commit `0d57eccab8976e342296466df3593704e32b7e67` | CC BY 4.0, según su README. `ioc-data/trackers.yml` es **ODbL 1.0** | **Aprender la idea.** No se copia ninguna regla ni dato |
| [YARA-X](https://github.com/VirusTotal/yara-x) | 1.25.0, commit `ae2d36586f36726d268d634437ec23c701d941f2` | BSD-3-Clause | **Aplazar**, detrás de una `feature` |
| [Indicadores de Echap](https://github.com/AssoEchap/stalkerware-indicators) | Commit `426156175adc84af7fbdd41486c046f9ecb40436` | CC BY 4.0, según su README | **Se usan**, como datos. Sin cambios |
| [`miniz_oxide`](https://crates.io/crates/miniz_oxide) | 0.9.1 | MIT, Zlib o Apache-2.0 | **Usar como dependencia** en S01 |
| [`zip`](https://crates.io/crates/zip) | 9.10.1 | MIT | **Descartar** |
| [`apk-info`](https://crates.io/crates/apk-info) | 1.1.1 | Apache-2.0 | **Aprender la idea.** Contraste en laboratorio, fuera del workspace |
| [`dex-parser` de androguard](https://github.com/androguard/dex-parser) | Commit `30bde726dd30a0d8c442ea7006666da2ef72b9bd` | Apache-2.0 | **Descartar**: lee mucho más de lo necesario y no está pensado para anotar deformaciones |
| [`smali`](https://crates.io/crates/smali) | 0.7.0 | **GPL-3.0** | **Descartar** por licencia |
| [`petgraph`](https://crates.io/crates/petgraph) | 0.8.3 | MIT o Apache-2.0 | **Descartar**: bastan dos mapas ordenados |
| [`unicode-security`](https://crates.io/crates/unicode-security) | 0.1.4, con datos de Unicode 18 | MIT o Apache-2.0 | **Usar como dependencia** en S05. Trae `unicode-normalization` y `unicode-script` |
| [STIX 2.1](https://docs.oasis-open.org/cti/stix/v2.1/os/stix-v2.1-os.html) | OASIS Standard, 2021-06-10 | Términos de OASIS | **No se usa.** [ADR 0017](decisiones/0017-informe-para-el-soc.md) |
| [ATT&CK Mobile](https://github.com/mitre-attack/attack-stix-data) | 20.2, del 2026-12-23 | Términos de MITRE, con atribución | **Usar** solo identificadores y nombres |

No se copió código de ningún proyecto. No se evaluó MVT: su licencia está excluida.

## AndroDR

Es lo más parecido a Qhawak: una app de Android que evalúa reglas tipo SIGMA en el teléfono y tiene reglas de secuencia en el tiempo.

**Qué se aprende**

- Separar el código de las reglas, y publicarlas firmadas con una versión que no puede retroceder. Aquí ya existe.
- Una regla que nombra un catálogo desconocido no se evalúa y **se dice**. Coincide con nuestro «no comprobable».
- Un presupuesto de tiempo para la correlación, y avisar cuando no alcanzó. Se adopta como recorte explícito en S03.
- Rechazar un ZIP cuyo directorio central y cabeceras no coinciden. AndroDR lo hace al importar informes; S01 lo convierte en evidencia.

**En qué nos separamos y cómo se demostrará**

| Diferencia | AndroDR, en los commits de arriba | Nuestra propuesta | Prueba que lo mostrará |
| --- | --- | --- | --- |
| Consejo ante una app vigilante | La regla `androdr-017` recomienda desinstalar de inmediato | Primero pedir ayuda, desde otro teléfono | `s10_r04_nunca_empieza_por_retirar`, `s10_r02_primer_paso_por_tipo` |
| Orden en el tiempo | `androdr-corr-001` usa una ventana de una hora | Intervalos sin ventana máxima; un orden dudoso no cuenta | `s04_r03_orden_posible_no_es_determinante` |
| Varias apps | Sus reglas de secuencia agrupan por paquete en `androdr-corr-001` | Unir instalador y app instalada, aunque el primero ya no esté | `s04_r15_instalador_retirado` |
| Técnicas de MITRE | `androdr-corr-001` cita `T1098`, que no está en la matriz móvil | Comprobar cada identificador contra una versión fijada | `s04_r04_tecnicas_vigentes` |

Solo se han leído su arquitectura y algunas reglas, no todo el proyecto. **No hemos medido su detección ni la nuestra una frente a otra**, así que esto no dice cuál detecta mejor. AndroDR hace cosas que aquí no se planean: red, DNS, informes de error y CVE.

**Por qué no copiar sus reglas.** CC BY 4.0 lo permitiría con atribución. No encajan: dependen de listas de apps confiables por nombre de paquete, sus consejos no siguen nuestra guía y habría que medir sus falsos positivos como los de cualquier regla nueva. `trackers.yml` se descarta además por licencia: ODbL obliga a compartir igual la base derivada que se distribuya.

## YARA-X

Permite patrones de bytes escritos por analistas. Se aplaza:

- **Peso.** 212 paquetes al resolverlo para Android arm64, con sus funciones por defecto. Incluye `wasmtime` y `cranelift`, un compilador en ejecución. No se ha medido cuánto ocupa en arm64.
- **Licencias.** Varias dependencias usan `Apache-2.0 WITH LLVM-exception` y dos `Zlib`. `deny.toml` no las admite: habría que aprobarlas.
- **Datos.** Un motor sin patrones propios y verificados no detecta nada, y muchos conjuntos públicos son GPL.

Se decide con cifras de un arm64 real: tamaño, memoria y tiempo sobre las mismas apps, con y sin YARA-X.

## Indicadores de Echap

Ya se usan, con el commit fijado y atribución. El proyecto recibió cambios después del nuestro, el 2026-12-16 según GitHub. Actualizar exige revisar las diferencias como pide [CLAUDE.md](../CLAUDE.md) y no es parte de esta entrega.

## `miniz_oxide`

- Solo descomprime *deflate*, el único método que Android descomprime en un APK.
- Declara `#![forbid(unsafe_code)]`. Se añade `adler2`, y nada más.
- Descomprime por partes, así que el límite de tamaño lo controlamos nosotros.
- Su licencia se añade a [licencias.md](licencias.md) cuando entre en el código, no antes.

## Obligaciones

| Qué | Dónde se cumple |
| --- | --- |
| Atribución de Echap | En el paquete compilado. La app debe mostrarla |
| Aviso de MITRE al citar ATT&CK | En los documentos generados y en los créditos de la app. *Pendiente, con S04* |
| Texto de licencia de cada dependencia que llega al teléfono | En los créditos de la app. *Pendiente, integración* |

AndroDR no tiene archivo `NOTICE` en el commit revisado. Si alguna vez se adaptara un fragmento suyo, habría que conservar su licencia y señalar los cambios.
