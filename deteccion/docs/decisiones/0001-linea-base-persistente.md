# 0001 · Línea base persistente y mínima

**Estado** Aceptada el 2026-12-26. El núcleo está implementado. El almacén de Android existe desde la fase C: `AlmacenEnArchivo` en `noBackupFilesDir`.

## Contexto

Detectar un cambio de firma o un permiso nuevo exige recordar el estado anterior. Los ADR del repositorio mantienen todo en memoria.

## Qué reemplaza

Solo dentro del motor de detección:

- **ADR 0001**, la frase de la decisión «Mantener el informe en memoria», únicamente en lo que impide guardar una línea base. El informe sigue sin guardarse.
- **ADR 0009** (rama `dotcita/qhawak-backend-ci`), la consecuencia «los informes en memoria», con el mismo alcance.

Siguen vigentes el análisis local, la ausencia de permiso de Internet, la decisión de la persona sobre cada ajuste y el reporte voluntario. También debe revisarse NFN-01, que verifica la ausencia de persistencia. Los originales no se editan aquí: el cambio está en [integracion.md](../integracion.md).

## Decisión

- Por app se guarda: paquete, versión, SHA-256 de los certificados, instalador, último origen confirmado con su fecha y sus certificados, accesos sensibles declarados y concedidos, y fecha de la última revisión. Ni etiqueta, ni contenido, ni uso.
- La primera revisión crea la línea base y no informa cambios: son no comprobables, con motivo `primera_revision`.
- Si falta el registro de una app o la línea base está dañada, el cambio es no comprobable. Una línea base dañada se reemplaza y el informe lo dice. Lo que pudo cambiar queda en duda en cada revisión hasta que la persona lo acepta, y el informe lo enumera en `cambios_sin_comprobar`.
- Si la lectura falla, no se guarda nada: el fallo puede ser pasajero y guardar borraría datos válidos.
- Una línea base escrita por otra versión de la app cuenta como lectura fallida y no se reemplaza.
- Un cambio se sigue informando mientras difiera de la referencia y la persona no lo acepte. Si se actualizara solo, bastaría no mirar un informe para perder la señal.
- Solo se acepta lo que mostró un informe concreto. `aceptar_cambios` recibe ese informe, no una observación nueva, para no ocultar un cambio posterior. Un informe hecho sin poder leer la línea base no se puede aceptar.
- Una lectura no comprobable no borra lo que ya se sabía. Un acceso o certificado que nunca se pudo comparar sigue en duda hasta que se acepte.
- El registro de una app se elimina cuando deja de estar en el inventario completo. Con una lista parcial no se elimina ninguno.
- La persona puede borrar todo.

## Requisitos para el almacén de Android

Almacenamiento interno privado, excluido de copias y de transferencias entre dispositivos; reemplazo atómico; y distinción entre archivo dañado y error de lectura.

## Límites

- Un cambio que se revierte antes de aceptarse deja de informarse.
- Se informa que hay permisos nuevos, pero no cuáles.
- Tras un daño, las apps que no se observaron en esa revisión se tratan después como recién instaladas. Conviene una revisión completa.
- Si una app se desinstala y se reinstala con otra firma, y hubo una revisión en medio, su registro ya se borró y el cambio no se detecta.
- El archivo no está autenticado. Quien tenga root o acceso al almacenamiento privado puede alterarlo.
- Una rotación legítima de certificado aparece como cambio. El historial de firmas de Android permitiría distinguirla y no se usa todavía.
