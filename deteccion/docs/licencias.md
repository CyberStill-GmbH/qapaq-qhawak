# Licencias y fuentes

**Pendiente legal:** el repositorio no tiene licencia. No se ha añadido ninguna.

`cargo deny` rechaza toda licencia que no esté en [`deny.toml`](../nucleo-rust/deny.toml): MIT, Apache-2.0, BSD-3-Clause y Unicode-3.0. El CI lo comprueba en cada push. Las versiones exactas están en `Cargo.lock`.

## Dependencias directas

| Crate | Versión | Licencia | Uso | Llega al teléfono |
| --- | --- | --- | --- | --- |
| `serde` | 1.0.230 | MIT o Apache-2.0 | Contrato y paquete | Sí |
| `serde_json` | 1.0.157 | MIT o Apache-2.0 | Contrato y paquete | Sí |
| `serde-saphyr` | 3.1.0 | MIT o Apache-2.0 | Leer YAML al compilar | No |
| `proptest` | 1.12.0 | MIT o Apache-2.0 | Pruebas | No |
| `jsonschema` | 0.67.0 | MIT | Pruebas | No |
| `libfuzzer-sys` | 0.4.13 | (MIT o Apache-2.0) y NCSA | Fuzzing | No |

`fuzz/` es un workspace aparte y `cargo deny` no lo revisa. Además de `libfuzzer-sys` incluye `r-efi`, que ofrece MIT, Apache-2.0 o LGPL-2.1 a elección. Solo se ejecuta en el CI y no se distribuye.

Herramientas: `cargo-deny` 0.22.3 y `cargo-fuzz` 0.13.2, ambas MIT o Apache-2.0. Acción de CI: `actions/checkout` 7.0.1, fijada por hash.

## Fuentes de datos

| Fuente | Estado |
| --- | --- |
| [AssoEchap/stalkerware-indicators](https://github.com/AssoEchap/stalkerware-indicators), commit `426156175adc84af7fbdd41486c046f9ecb40436` | Aprobada, **sin importar todavía**. La licencia, CC BY 4.0, está declarada en su README; el repositorio no tiene archivo de licencia. Al importarla en la fase B se guardarán esa declaración, la atribución, la fecha y el hash del archivo |

No se ha copiado código GPL, AGPL ni de MVT.
