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
- **Una duda se avisa.** `app.origen_sin_confirmar` está presente cuando Android debería saber quién la instaló y no lo dice. Con accesibilidad activa y otro acceso delicado da ACC-02, «por revisar» y de gravedad alta. Cubre lo instalado por ADB en Android 11 a 13. Hasta Android 10, una app que declara Play no la activa: allí la duda afectaría a todas.
- **Una tienda sin comprobar equivale a ninguna.** En Android 10 o anterior no hay iniciador, así que nunca baja la gravedad ni quita el consejo de cortar la conexión. Lo exigen `en_android_10_o_anterior_una_tienda_no_rebaja_nada` y `una_tienda_dudosa_equivale_a_ninguna`.
- **Con tienda verificada** el hallazgo baja a `revisar`, conserva la guía prudente y se marca como rebajado. No desaparece, y solo sustituye a otros «por revisar».
- Ni Google Play, ni ADB, ni el instalador de paquetes de Android pueden declararse como tienda.
- `firmas/tiendas.yaml` está vacío. Cada tienda rebaja avisos, así que necesita fuente oficial, certificado y aprobación. La primera será la de Samsung, con el paquete y el certificado leídos en un equipo real y contrastados con otra fuente.

## Que desaparezca quien la instaló

Un instalador malicioso puede desinstalarse al terminar, y Android calla entonces de dónde vino la app. **Eso no reduce el riesgo.** La línea base guarda el último origen confirmado, con su fecha y los certificados de ese día.

| Situación | Qué hace el motor |
| --- | --- |
| El origen se perdió y antes se vio fuera de Play, en la misma app | Las reglas lo usan y mantienen su gravedad. El informe sigue diciendo el origen de hoy y añade `origen_anterior` con la fecha |
| El origen se perdió y nunca se vio, o la línea base falta o está dañada | ACC-02: alta, por revisar y con la guía prudente. Nunca crítica |
| Cambió el certificado | Es otra app: lo recordado no vale |
| El certificado no se pudo leer | Se mantiene. No saberlo no demuestra que haya cambiado |
| Perdió los accesos | Las reglas miran los de hoy, así que dejan de cumplirse. Si los recupera, el origen sigue recordado |
| Se actualizó desde otra tienda | Cuenta la última que Android confirme. Si es Google Play, la entrega Google y el origen viejo se olvida |
| Antes se vio Google Play o una tienda verificada | No se recuerda como favorable: queda en duda |

Un acceso **nuevo** no borra el origen: es justo lo que hace un troyano después de instalarse.

Hasta Android 10, una app que declara Google Play está siempre en duda y no significa que haya perdido nada. Si antes venía de otra tienda, sus reglas pasan a «sin comprobar», con su gravedad.

## Cambios en el contrato v1

Se añaden como **opcionales** `iniciador`, `iniciador_certificados_sha256` y `app.iniciador_del_sistema`. Es posible sin crear una v2 porque ninguna app usa todavía la v1. Desde el primer consumidor la v1 queda congelada y todo cambio incompatible crea una versión nueva.

## Consecuencias

En Android 10 o anterior no hay iniciador, así que el origen nunca se confirma como Play. Una app de Play con los accesos de TRO-01 queda «sin comprobar» en vez de recibir ACC-01. Aprobado el 2026-12-26. Se prefiere esa duda visible a creer un dato que se puede falsear.

Google advierte que `FLAG_SYSTEM` no debe usarse para decisiones de seguridad. Aquí solo impide que una app corriente ocupe el nombre de Play. Cuando se obtenga el certificado oficial de Play, conviene exigirlo.
