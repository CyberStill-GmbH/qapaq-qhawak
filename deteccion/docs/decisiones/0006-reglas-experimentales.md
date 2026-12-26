# 0006 · Reglas experimentales y canales

**Estado** Aceptada en la fase B.

## Contexto

ESP-02, TRO-01 y ACC-01 describen combinaciones que también usan apps legítimas. No deben llegar al público sin medirlas.

## Decisión

- Cada regla declara `estado`: `experimental` o `activa`.
- El paquete se compila para un canal, `laboratorio` o `publicacion`. En publicación las experimentales **no se incluyen**: no viajan desactivadas.
- El teléfono indica qué canal espera. Rechaza un paquete de otro canal y uno de publicación que contenga una regla experimental.
- En laboratorio, cada hallazgo indica si viene de una regla experimental.

Para activar una regla hay que cumplir la [medición](../medicion-de-falsos-positivos.md) y cambiar su `estado` en una revisión.

## Consecuencias

La versión publicada no avisa de troyanos ni de vigilancia desconocida hasta terminar esa medición. Es preferible a alarmar sin saber cuántas veces se equivoca.
