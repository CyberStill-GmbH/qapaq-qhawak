# 0005 · Origen de la app y tiendas verificadas

**Estado** Aceptada en la fase B.

## Contexto

El instalador que declara Android puede falsearse: `adb install -i` lo fija a voluntad. Desde Android 11 también existe el *iniciador*, la app que pidió de verdad la instalación. Lo fija el sistema y esa opción no lo cambia, según la [documentación de `InstallSourceInfo`](https://developer.android.com/reference/android/content/pm/InstallSourceInfo) y el [código de AOSP](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/main/services/core/java/com/android/server/pm/PackageInstallerService.java). Falta comprobarlo en teléfonos reales.

## Decisión

| Origen | Cuándo |
| --- | --- |
| `play` | Instalador e iniciador son Google Play, y el sistema confirma que viene preinstalada |
| `tienda_fabricante` | Instalador e iniciador son la misma tienda aprobada, y su certificado coincide o el sistema confirma que viene preinstalada |
| `otro` | Cualquier otro caso con instalador o iniciador conocido. También una tienda sin verificar |
| `desconocido` | Android no registra ninguno |
| `no_comprobable` | No se pudo leer, o consta Google Play sin un iniciador que lo confirme |

- `desconocido` y `no_comprobable` no demuestran nada: las reglas que dependen del origen quedan sin comprobar.
- **Con tienda verificada** el hallazgo baja a `revisar`, conserva la guía prudente y se marca como rebajado. No desaparece ni sustituye a otros.
- Ni Google Play, ni ADB, ni el instalador de paquetes de Android pueden declararse como tienda.
- `firmas/tiendas.yaml` está vacío. Cada tienda rebaja avisos, así que necesita fuente oficial, certificado y aprobación. La primera será la de Samsung, con el paquete y el certificado leídos en un equipo real y contrastados con otra fuente.

## Cambios en el contrato v1

Se añaden como **opcionales** `iniciador`, `iniciador_certificados_sha256` y `app.iniciador_del_sistema`. Es posible sin crear una v2 porque ninguna app usa todavía la v1. Desde el primer consumidor la v1 queda congelada y todo cambio incompatible crea una versión nueva.

## Consecuencias

En Android 10 o anterior no hay iniciador, así que el origen nunca se confirma como Play. Una app de Play con los accesos de TRO-01 queda «sin comprobar» en vez de recibir ACC-01. Aprobado el 2026-12-26. Se prefiere esa duda visible a creer un dato que se puede falsear.

Google advierte que `FLAG_SYSTEM` no debe usarse para decisiones de seguridad. Aquí solo impide que una app corriente ocupe el nombre de Play. Cuando se obtenga el certificado oficial de Play, conviene exigirlo.
