# 0018 · La app de quien supervisa

**Estado** Aceptada por el responsable del proyecto el 2026-12-31. Completa la [0007](0007-doble-uso.md).

## Contexto

`watchware.yaml` junta en una familia la app de quien supervisa y la de quien es supervisado. El motor avisaba igual en las dos: un padre veía en su propio teléfono un aviso urgente que no podía quitar.

## Decisión

- Existe la categoría `de_quien_supervisa` en [`firmas/reclasificacion.yaml`](../../firmas/reclasificacion.yaml). **Ese paquete exacto, con su certificado, no da ningún aviso de supervisión.**
- **Criterio, los dos a la vez:** el autor dice que esa app es para el teléfono de quien supervisa, y no consta que el mismo paquete haya servido para el otro. **Ante la duda, sigue avisando.**
- La familia queda entera. Con otra firma, o sin poder leerla, se avisa como antes.
- Solo anula ESP-04. Las reglas que miran lo que la app hace se aplican igual, y sus accesos se siguen viendo.

## Qué se revisó

Solo las que daban el aviso urgente, porque la fuente publica su certificado. Las demás ya dan una pregunta que se puede responder.

| App | Qué dice su autor | Resultado |
| --- | --- | --- |
| MMGuardian, `com.mmguardian.parentapp` | [Es la del teléfono del padre o la madre](https://play.google.com/store/apps/details?id=com.mmguardian.parentapp), y el del hijo [necesita otra](https://www.mmguardian.com/faq/what-app-install) | **Se separa** |
| FamiSafe, `com.wondershare.famisafe` | Hoy describe [dos apps](https://play.google.com/store/apps/details?id=com.wondershare.famisafe.kids). En 2020 este paquete [preguntaba si era el teléfono del padre o el del hijo](https://www.cnx-software.com/2020/08/24/review-of-famisafe-phone-tracking-parental-control-app/), y su [ayuda](https://famisafe.wondershare.com/faq/product-use) todavía habla de elegir «Kid» | Sigue avisando |
| Findmykids | [Una sola app](https://findmykids.org/) para toda la familia | Sigue avisando |
| Boomerang | [Modo padre y modo hijo](https://play.google.com/store/apps/details?id=com.nationaledtech.Boomerang) en la misma app | Sigue avisando |
| Life360, GeoZilla | La misma app para todos, y [comparte la ubicación](https://play.google.com/store/apps/details?id=com.geozilla.family) de quien la lleva | Sigue avisando |
| Kidslox | Se instala [en cada dispositivo que se quiere controlar](https://play.google.com/store/apps/details?id=com.kidslox.app) | Sigue avisando |
| ZoeMob, WiseMo, Accountable2you, FamilyOrbit, SafeNet, FamiShield | Sin una fuente del autor que las separe. Por su nombre, los paquetes de WiseMo, FamilyOrbit, SafeNet y FamiShield parecen los del supervisado | Siguen avisando |

## Consecuencias

- Quien use Life360 o FamiSafe en su propio teléfono sigue viendo un aviso urgente que no puede quitar. La app no sabe qué papel tiene cada teléfono, y suponerlo dejaría sin aviso a quien es vigilado.
- Un teléfono con la app de MMGuardian para padres no recibe ningún aviso por ella, aunque la haya instalado otra persona. Según su autor, no supervisa el teléfono en el que está.
- Si la fuente se actualiza, hay que revisar otra vez esta lista.
