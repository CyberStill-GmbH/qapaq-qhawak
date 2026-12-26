# P06 · Hallazgos

Lista de la última revisión guardada. Los conteos de las pastillas salen del resumen del núcleo.

## Comportamiento

- «Por revisar» muestra también los informativos debajo.
- Las otras pastillas filtran solo su grupo.
- Tocar una fila abre P09. Si `abreAlertaEspia` fuera verdadero, abre el provisional de alerta hasta P11.
- Volver del detalle conserva el filtro en el `HallazgosViewModel` de la actividad.
- Revisar de nuevo se pide con el texto de la lista. El gesto de deslizar queda pendiente de `PullToRefresh` estable.

## Estados

Cargando (esqueleto si supera 300 ms), contenido, vacío por filtro, nunca revisado y error.
