# 0006 · Reglas experimentales y canales

**Estado** Aceptada en la fase B.

## Contexto

ESP-02, TRO-01, TRO-02, ACC-01, ACC-02 y ACC-03 describen combinaciones que también usan apps legítimas. No deben llegar al público sin medirlas.

## Decisión

- Cada regla declara `estado`: `experimental` o `activa`.
- El paquete se compila para un canal, `laboratorio` o `publicacion`. En publicación las experimentales **no se incluyen**: no viajan desactivadas.
- El teléfono indica qué canal espera. Rechaza un paquete de otro canal y uno de publicación que contenga una regla experimental.
- **Lo que falta se declara.** El paquete de publicación lleva el identificador, la versión y el título de cada regla excluida, sin su condición. El informe los entrega en `detecciones_sin_activar`.
- En laboratorio, cada hallazgo indica si viene de una regla experimental.

Para activar una regla hay que cumplir la [medición](../medicion-de-falsos-positivos.md) y cambiar su `estado` en una revisión.

## ESP-08 en publicación

ESP-08 sigue experimental, pero lo que busca no queda en silencio. ESP-06, ya activa, pregunta «No pudimos confirmar la identidad de esta app. ¿La reconoces?», con gravedad informativa. Con ESP-08 activa, la sustituye y no se repite. El nombre de una app de espionaje conserva en ESP-06 su gravedad media y la guía prudente.

## Consecuencias

La versión publicada no avisa de troyanos ni de vigilancia desconocida hasta terminar esa medición. El informe lo dice. Es preferible a alarmar sin saber cuántas veces se equivoca.
