# 0009 · Paquetes de reglas firmados

**Estado** Aceptada en la fase E. Completa la [0003](0003-reglas-compiladas.md). El ADR 0001 del repositorio exige otra versión de la app para actualizar el catálogo: **recibir paquetes necesita además una decisión del repositorio**.

## Decisión

Reglas e indicadores viajan juntos, con una sola versión. La app trae uno incluido y puede aceptar otro más nuevo si está firmado.

| Parte | Contenido |
| --- | --- |
| Marca | `QHAWAKP1` |
| Clave | SHA-256 de la clave pública, 32 bytes |
| Firma | Ed25519, 64 bytes, sobre `qhawak/paquete/v1`, un byte 0 y el paquete |
| Paquete | Cabecera JSON canónica con formato, versión, emisión, vencimiento y tamaños; después, las reglas y los indicadores |

- **El incluido** se reconoce por su SHA-256, fijado al compilar. No necesita clave.
- **La firma se comprueba antes de analizar nada**, con `verify_strict`. Se rechazan claves débiles y repetidas.
- **Hoy no se acepta ninguno de fuera.** `CLAVES_DE_PRODUCCION` está vacía hasta que exista la clave. El motor no descarga nada.

## Cuál se usa

El válido con la versión más alta, entre el incluido y el guardado. Solo se conserva uno guardado: si se daña, se usa el incluido, que puede ser más antiguo, y el informe lo dice en `paquete.guardado_descartado`.

- **La versión solo crece.** Uno nuevo debe superar al incluido, al guardado y a la marca, un registro aparte con la versión, la clave y la huella del último aceptado. El mismo paquete se admite otra vez, para reparar un archivo dañado, incluso si ya venció.
- **Volver atrás a mano no sirve.** Un paquete guardado anterior a la marca se descarta y se informa en `version_perdida`.
- **Al vencer se sigue revisando.** El informe pasa a `vencido` y la app debe decirlo. No se puede instalar uno ya vencido. Si la fecha del teléfono es anterior a la emisión, la vigencia es `no_comprobable`.
- **Primero se guarda el paquete y luego la marca.** Un corte entre los dos no pierde el paquete, y la marca se completa al abrirlo.
- **Si la marca no se puede leer o está dañada**, se usa el paquete auténtico que haya y el informe lo dice en `paquete.marca_sin_comprobar`. Podría no ser el más nuevo. Una dañada se repara al instalar otro paquete. Una que no se puede leer impide instalar hasta que se lea; si no se arregla, hay que borrar los datos de la app.

## Rotación

Las claves públicas van en la app. Una actualización añade la nueva y limita la anterior con `hasta_version`. Una marca firmada por una clave que ya no se acepta deja de contar. Así, quien robe una clave no puede bloquear las actualizaciones con una versión enorme. El procedimiento está en [claves de las reglas](../claves-de-reglas.md).

## Límites

- **Riesgo aceptado (2026-12-26).** Con root se pueden cambiar el paquete y la marca, y volver a cualquier paquete firmado más nuevo que el incluido, sin aviso si se borra la marca. Nunca a uno sin firma. Quien controla el sistema puede alterar cualquier dato local y también lo que lee el motor. Publicar la app con un incluido reciente reduce ese margen.
- Una versión enorme firmada por error bloquea las siguientes. `qhawak-lab` se niega a preparar o sellar una que no siga a la anterior, salvo con dos aprobaciones firmadas. Solo protege de errores: quien tenga la clave puede firmar sin la herramienta. La salida, con una actualización de la app, está en [claves](../claves-de-reglas.md) y probada en `se_sale_de_una_version_demasiado_alta`.
- Una clave robada vale hasta que la persona actualiza la app. No hay lista de revocación, porque no hay red.
- La fecha es la del teléfono y se puede cambiar. Decide el aviso de vencimiento y si se instala un paquete vencido: adelantada, rechaza uno válido; atrasada, admite uno vencido.

## Alternativas descartadas

- **Firmar reglas e indicadores por separado.** Permitiría mezclar versiones que nunca se probaron juntas.
- **Dejar de revisar al vencer.** Dejaría a la persona sin protección por un descuido nuestro.
- **Generar la firma con `qhawak-lab`.** La clave privada pasaría por nuestro código. Se firma fuera y la herramienta solo comprueba el resultado.
