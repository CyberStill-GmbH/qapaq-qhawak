# 0008 · Apps de la empresa

**Estado** Propuesta. Nada de esto está programado.

## Contexto

En un teléfono administrado, ESP-02, TRO-01, TRO-02, ACC-01, ACC-02 y ACC-03 pueden avisar de apps legítimas de la empresa. Android no dice qué apps instaló la administración, y ADB puede nombrar dueña del dispositivo a cualquier app. Por eso el recolector nunca afirma `app.gestionada_por_mdm`.

## Propuesta

La organización define una lista permitida, y solo la lee la variante `gestionada`.

1. **Contenido.** Versión creciente, vencimiento y, por app, el paquete, sus certificados SHA-256 y el motivo. Sin comodines, y sin aceptar solo el paquete o solo el certificado.
2. **Entrega.** Como [configuración administrada](https://developer.android.com/work/managed-configurations): el MDM la escribe y la app la lee con `RestrictionsManager`. No necesita red ni permisos.
3. **Firma.** El texto va firmado con una clave de la organización, distinta de la clave de las reglas y del mismo formato que en [0009](0009-paquetes-firmados.md). Su parte pública se incluye al compilar `gestionada`. Sin firma, una app espía nombrada dueña por ADB podría escribir su propia excepción.
4. **Efecto.** Si coinciden paquete y certificado, el núcleo marca `app.gestionada_por_mdm` como presente. Esa señal ya excluye las reglas de comportamiento, y el informe la muestra en `reglas_excluidas`.
   - **ACC-03 pide además que el sistema confirme que la app es la dueña del dispositivo o del perfil.** Hoy no tiene exclusiones: sin la lista, toda app con ese control aparece «por revisar», con un texto que no acusa.
5. **Nunca anula ESP-01**, que no admite exclusiones. Tampoco ESP-03, ESP-06, ESP-07, ESP-08 ni DOB-01.
6. **Si falta, venció o no es válida, no hay excepciones** y la app lo dice.

## Falta decidir

- Quién aprueba cada entrada y quién guarda la clave.
- Si la persona ve qué apps permitió su empresa. Se recomienda que sí.
- Qué MDM se usa y su límite de tamaño para una configuración.
