# Borrador de reglas para la fase B

**Aprobado con cambios el 2026-12-26.** Este documento conserva lo que se acordó y por qué. Las reglas que rigen son los archivos de [`reglas/`](../reglas), resumidos en el [catálogo](catalogo-de-reglas.md).

## Resumen

| Regla | Qué dice a la persona | Gravedad · confianza | Guía | P11 | Decisión |
| --- | --- | --- | --- | --- | --- |
| ESP-01 | Posible software espía | Crítica · alta | Pedir ayuda | **Sí** | Aprobada |
| ESP-02 | Posible app de vigilancia o control remoto | Alta · media | Prudente | No | Aprobada, experimental |
| ESP-03 | Su certificado coincide con el de una app de espionaje | Media · media | Prudente | No | Aprobada |
| ESP-04 | App de supervisión | Alta · alta | Pedir ayuda | No | Aprobada |
| ESP-05 | (No es una regla) Un acceso o el origen nunca bastan | | | No | Lo impone el motor |
| ESP-06 | Su nombre de paquete coincide con el de una app de espionaje | Media · baja | Prudente | No | Aprobada |
| ESP-07 | Coincide en parte con una app de supervisión o de doble uso | Media · baja | Confirmar si la reconoce | No | Pedida al cerrar la fase |
| ESP-08 | Usa el nombre de una app conocida, pero su firma es otra | Media · baja | Prudente | No | Propuesta por la segunda revisión |
| DOB-01 | App que puede compartir tu ubicación o actividad | Media · alta | Confirmar si la reconoce | No | Pedida al cerrar la fase |
| TRO-01 | Posible troyano bancario | Crítica · media | Cortar conexión y llamar al banco | No | Aprobada, experimental |
| ACC-01 | App con accesos potentes | Informativa · media | Revisar en Ajustes | No | Nueva, experimental |
| SUP-01 a SUP-03 | Posible suplantación | | | No | Pospuestas |
| NFC | | | | | Pospuesta |

## Cambios pedidos al aprobar

- **Identidad confirmada.** Es un tipo de evidencia propio y solo ESP-01 puede usarlo. Exige paquete y certificado de la misma familia. No vale con certificados de prueba, públicos o compartidos.
- **Origen.** Distingue `play`, `tienda_fabricante`, `otro`, `desconocido` y `no_comprobable`. Una tienda sin verificar cuenta como `otro`. Verificada, ESP-02 y TRO-01 bajan a «por revisar» con guía prudente.
- **Supervisión.** WiseMo y FindMyKids cuentan como supervisión. Eso solo anula ESP-01: ESP-02 y TRO-01 se mantienen.
- **Guía prudente**, en este orden: no usar apps bancarias ni escribir claves en este teléfono; desde otro teléfono, revisar las cuentas y llamar al banco si hay algo raro; pedir ayuda a Seguridad desde otro teléfono; no desinstalar todavía.
- **TRO-01** exige SMS concedido o lectura de notificaciones activa. La superposición declarada se muestra como declarada.
- **ACC-01**, nueva: la combinación de TRO-01 en una app de Play.
- **Sistema y MDM.** Excluirlos exige comprobarlo con el sistema. No aplica a ESP-01.
- **Señal que falta:** la regla no se descarta y la revisión queda incompleta.
- **Activación.** ESP-02, TRO-01 y ACC-01 son experimentales hasta [medirlas con apps reales](medicion-de-falsos-positivos.md).

## Espionaje

### ESP-01 · Posible software espía

- **Se cumple si** el paquete y el certificado pertenecen a la misma familia de `ioc.yaml`.
- **No se cumple si** la familia figura también en `watchware.yaml`, o si el certificado es público, de prueba o compartido entre familias.
- **Falsos positivos:** un error en la fuente; una app usada con conocimiento de la persona.
- **Límite:** de las 149 familias, 108 publican ambos datos y 2 de ellas cuentan como supervisión. Quedan 106 que pueden abrir P11.

### ESP-02 · Posible app de vigilancia o control remoto

- **Se cumple si** a la vez hay accesibilidad activa, no hay icono visible, el origen no es Google Play y existe al menos uno de estos accesos: lectura de notificaciones activa, SMS concedido o administrador activo.
- **No se cumple si** está comprobado que es del sistema o que la instaló el MDM.
- **Falsos positivos:** herramientas de accesibilidad o de asistencia instaladas fuera de Play; apps de empresa instaladas a mano.

### ESP-03 y ESP-06 · Coincidencia parcial

- **ESP-03:** coincide solo el certificado, y no es público ni compartido. Puede ser otra app del mismo autor.
- **ESP-06:** coincide solo el paquete. Cualquiera puede usar un nombre de paquete, por eso pesa menos.

Se separaron porque la confianza es distinta y cada regla solo admite una.

### ESP-04 · App de supervisión

- **Se cumple si** el paquete y el certificado pertenecen a una familia de `watchware.yaml`. Hay 27, y 13 publican ambos datos.
- **Falsos positivos:** control parental acordado; soporte remoto autorizado. No se la llama maliciosa.

La prioridad sobre ESP-01 se decide al calcular la señal, así que no hace falta `sustituye` ni declarar ESP-04 crítica.

### DOB-01, ESP-07 y ESP-08 · Doble uso y coincidencia parcial

- **DOB-01:** paquete y certificado de una app de doble uso revisada. Ver [0007](decisiones/0007-doble-uso.md).
- **ESP-07:** coincide el paquete con una app de supervisión o de doble uso y no hay certificado con que compararlo. También si solo coincide el certificado de una de doble uso.
- **ESP-08:** coincide el paquete, pero la firma es otra.

Ninguna la llama espionaje.

## Troyanos bancarios y accesos

### TRO-01 · Posible troyano bancario

- **Se cumple si** a la vez hay accesibilidad activa, superposición declarada, un origen que no es Google Play, y SMS concedido o lectura de notificaciones activa.
- **No se cumple si** está comprobado que es del sistema o que la instaló el MDM.
- **Falsos positivos:** automatización, gestores de contraseñas o bloqueadores de llamadas instalados fuera de Play.
- **Límite:** el motor no exige que la superposición esté concedida, porque Android no deja comprobarlo.

Si una app cumple también ESP-02, la guía es la prudente. ESP-02 exige que no haya icono, y TRO-01, superposición.

### ACC-01 · App con accesos potentes

- **Se cumple si** se dan los accesos de TRO-01 y el origen es Google Play.
- **Por qué existe:** venir de Play no garantiza que una app sea segura, y sin esta regla ese caso no produce ningún hallazgo.
- **Límite:** en Android 10 o anterior el origen no se puede confirmar, así que la regla queda sin comprobar.
- Solo pide confirmar que la persona la reconoce y la necesita.

### Fraude con NFC · pospuesta

La señal actual detecta apps que *emulan* una tarjeta. En parte de estos fraudes la app de la víctima *lee* la tarjeta, y el permiso de NFC por sí solo es demasiado común.

## Suplantación · pospuesta

Requieren una lista cerrada de apps protegidas. Hay 25 [candidatas](propuesta-apps-protegidas.md) con dos fuentes y 19 pendientes.

### SUP-01 · La firma no es la oficial

- **Se cumple si** el paquete es el de una app protegida y su certificado no es el oficial.
- **Técnica:** T1655.001.
- **Falsos positivos:** rotación de certificado; versión de prueba interna.
- **Pruebas:** detecta: paquete protegido con otro certificado. Legítimo: certificado oficial. Incompleto: certificado ilegible.
- **Bloqueada** hasta tener cada certificado de la app instalada desde Play y de una segunda fuente independiente, con fecha, versión y método.

### SUP-02 · Se parece a una app protegida

- **Se cumple si** el nombre visible coincide con el de una app protegida al ignorar mayúsculas, espacios y letras que se ven iguales, el paquete es otro y el instalador registrado no es Google Play.
- **Técnica:** T1655.001.
- **Texto:** «El nombre de esta app se parece al de [marca], pero no es la misma app ni viene de Google Play.» No afirma que la firma sea falsa.
- **Falsos positivos:** otra app legítima de la misma marca; una marca con nombre común.
- **Pruebas:** detecta: mismo nombre con una letra de otro alfabeto. Legítimo: nombre distinto; app de Play. Incompleto: nombre o instalador ilegible.

### SUP-03 · App protegida con otro origen

- **Se cumple si** el paquete es el de una app protegida y el instalador registrado no es Google Play.
- **Clasificación:** «revisar». Una tienda del fabricante puede ser un origen válido.
- **Pruebas:** detecta: otro instalador. Legítimo: instalada desde Play. Incompleto: instalador sin registrar.

## Observaciones sobre los indicadores

Commit `426156175adc84af7fbdd41486c046f9ecb40436`.

- **WiseMo y FindMyKids están en las dos listas.** Sin la prioridad de la supervisión, abrirían P11.
- **Un certificado aparece en ambas**, `9B48840C…33D59`. Puede ser un error de la fuente. No sirve como prueba de espionaje. Para la supervisión sí vale, junto con el paquete; si no, WiseMo no podría reconocerse.
- **Tres paquetes** pertenecen a dos familias de espionaje cada uno. No afecta: ambas son del mismo tipo.
- **La lista de espionaje incluye apps de doble uso.** Se [revisaron una a una](reclasificacion-doble-uso.md).
- **WebWatcher y ScreenTime** publican el mismo sitio web en listas distintas. **No se unen:** compartir sitio no prueba que sean la misma app. Haría falta el mismo certificado o una fuente del fabricante.
- **Varios paquetes imitan nombres del sistema**, como `com.android.core.monitor`. «Es del sistema» sale del indicador de Android, nunca del nombre.
