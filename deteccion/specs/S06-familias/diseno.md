# S06 · Diseño

**En breve.** Las fichas son datos, en `deteccion/familias/*.yaml`. `qhawak-lab familias` las valida, ejecuta sus comportamientos contra las reglas y escribe [familias.md](../../docs/familias.md). El CI comprueba que está al día.

## Formato

```yaml
id: zanubis
nombre: Zanubis
consultado: 2026-12-29
fuentes:
  - { id: K1, titulo: …, editor: Kaspersky, fecha: 2025-05-28, url: https://…, leida: resumen }
etapas:
  - etapa: accesos
    texto: Pide accesibilidad y quedar exenta del ahorro de batería.
    fuentes: [K1]
visible: [accesibilidad.activo, app.instalador_fuera_de_play]
no_visible: [Las pantallas que dibuja sobre un banco.]
estable: […]
caduca: […]
contradicciones: […]
peru: { texto: …, fuentes: [K1] }
tecnicas: [T1453]
comportamientos:
  - nombre: accesibilidad y lectura de SMS, de fuera de Google Play
    senales: [accesibilidad.activo, sms.concedido, app.instalador_fuera_de_play]
    avisa: [TRO-02]
```

`leida` es `completa` o `resumen`. Las fichas se escribieron con un lector que resume cada página, y así consta.

Las etapas son las de S04. Un comportamiento sin ninguna regla que avise se admite con `avisa: []` y se publica como **hueco**.

## NFC-02

| | |
| --- | --- |
| Condición | `app.emula_tarjeta_nfc`, `app.pago_predeterminado` y `app.instalador_fuera_de_play` |
| Clasificación, gravedad y guía | `revisar`, alta y `confirmar_si_la_reconoces` |
| Excluye | `app.app_del_sistema` y `app.gestionada_por_mdm`, como NFC-01 |
| Señal nueva | `app.pago_predeterminado`. La calcula el motor a partir de un detalle que Kotlin ya leía |
| Desde Android 15 | Sin comprobar. Sigue avisando NFC-01 |
| Sustituye | NFC-01 |

**Por qué no la guía prudente.** Una regla sin comprobar también da su consejo. Con esa guía, toda cartera de otra tienda en Android 15 diría «no uses el banco». El texto de NFC-02 ya dice que no se acerque el teléfono a un cajero si alguien lo pidió.

En el relé inverso, la víctima «ingresa» dinero en un cajero con su teléfono, y el teléfono presenta la tarjeta del estafador. CAD-04 la admite junto a NFC-01.

## Alternativas descartadas

| Alternativa | Motivo |
| --- | --- |
| Decir en el informe del teléfono «compatible con Zanubis» | Asusta, y una app legítima con los mismos accesos saldría igual |
| Regla para el permiso NFC | Lo declaran demasiadas apps. Es un hueco conocido |
| Regla para el nombre «protección de tarjeta» | Los señuelos caducan, según las fuentes |
| Fichas en prosa | Nadie comprobaría que las reglas siguen avisando |
