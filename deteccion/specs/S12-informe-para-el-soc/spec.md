# S12 · Informe para el SOC

**En breve.** La persona puede exportar un solo hallazgo en un archivo para Seguridad. Antes ve, en lenguaje claro, todo lo que lleva. Nada sale del teléfono por sí solo.

## Problema

Seguridad necesita saber qué app es y qué se vio. La persona necesita saber qué está compartiendo. Quien la vigila no debería encontrarse el archivo.

## Alcance

- Contrato JSON, vista previa y bytes de un hallazgo.
- Decidir entre STIX y un formato propio: [ADR 0017](../../docs/decisiones/0017-informe-para-el-soc.md).

## Fuera de alcance

- Enviarlo: el motor no usa red. Lo comparte la persona desde la app.
- Cómo lo recibe el SOC: *pendiente de Seguridad*.
- Firmarlo o cifrarlo: sin un canal definido no hay para quién.

## Requisitos

**S12-R01.** El informe DEBE tratar de una sola app señalada. NO DEBE incluir el inventario, ni cuántas apps hay, ni el nombre de otras apps.

**S12-R02.** Solo la app que la instaló PUEDE nombrarse, y solo si la persona lo acepta aparte.

**S12-R03.** NO DEBE incluir identificadores del teléfono o de la persona, ni su modelo, ni datos que escribió, ni la etiqueta visible de la app sin limpiar.

**S12-R04.** DEBE llevar: paquete, versión, certificados, origen, cada regla con su versión y gravedad, señales presentes y sin comprobar, accesos que tiene, versión de reglas e indicadores, si se comprobó que ya no está, y cobertura. DEBE poder hacerse también cuando la app ya se quitó, con lo que guarda su caso y el día del primer aviso. CUANDO la app cambiara de firma, DEBE decirlo: puede ser otra con el mismo identificador, y los avisos de antes, no ser suyos.

**S12-R05.** La cobertura DEBE decir qué no se pudo comprobar, si el archivo se analizó y qué detecciones no aplica esta versión, solo por su código: su título nombraría amenazas que esta app no tiene.

**S12-R06.** Los bytes DEBEN poder obtenerse solo a partir de una vista previa. El motor NO DEBE ofrecerla sin un canal de Seguridad comprobado, como S10-R36: el archivo solo serviría a quien se haga pasar por ella. **[app]** Que la persona aceptara de verdad solo puede asegurarlo la interfaz.

**S12-R07.** La vista previa DEBE mostrar todos los datos del archivo, y nada que no esté en él. Un código DEBE ir con su significado en palabras corrientes.

**S12-R08.** La vista previa DEBE avisar siempre de que otra persona podría ver el archivo, de que lo borre después y de que nadie debería pedírselo. DEBE decir que no se envíe desde este teléfono si cree que la vigilan con él: una app con accesibilidad vería la vista previa y el envío. Una regla «por revisar» también puede tratar de una app de vigilancia.

**S12-R09.** Ninguna respuesta de la persona DEBE incluirse, ni nada que permita deducirla: los pasos hechos y cómo se cerró el caso tampoco. Dos personas con lo mismo en el teléfono y respuestas distintas DEBEN exportar lo mismo.

**S12-R10.** El mismo informe DEBE producir siempre los mismos bytes, dentro de un tamaño máximo.

**S12-R11.** NO DEBE afirmar que la app es maliciosa ni que el teléfono está limpio.

**S12-R12.** El motor NO DEBE guardar el informe ni que se exportó.

## Abusos posibles

| Abuso | Respuesta |
| --- | --- |
| Una etiqueta que engaña a quien lee el informe | No se incluye. R03 |
| Convencer a la persona de enviar el archivo a otro | El motor no lo evita. No lleva claves, cuentas ni otras apps |
| Quien vigila lo encuentra | Aviso antes, y no se guarda copia. R08, R12 |
| La app señalada mira la pantalla mientras se exporta | Aviso de hacerlo desde otro teléfono. **No se puede impedir.** R08 |
| Una app nueva hereda los avisos de otra con el mismo identificador | Se dice que cambió la firma. R04 |

**Lo que sí se puede deducir**, y no se evita: el tipo de origen y el instalador pueden revelar la marca del teléfono; un motivo como `version_android` acota la versión; y `app.gestionada_por_mdm`, que hay una empresa.

## Límites de Android

| Límite | Fuente | Comprobado |
| --- | --- | --- |
| Lo que se comparte con otra app deja de estar bajo control de Qhawak | [Compartir archivos](https://developer.android.com/training/secure-file-sharing) | Documentación |
