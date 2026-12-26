# ADR 0004 · Persistencia local y extracción de datos

**Estado** Aceptada.

## Contexto

La versión 0.1.0 mantenía el informe solo en memoria. La revisión ahora debe sobrevivir a la rotación y al cierre del proceso.

## Decisión

Preferencias en DataStore Preferences. Hallazgos y resumen en DataStore tipado con un serializador propio. `allowBackup=false` no basta: `dataExtractionRules` y `fullBackupContent` excluyen todos los dominios.

El inventario completo sigue sin salir del teléfono. En gestionada, cuando exista el canal, solo se enviarán hallazgos y los campos de P03/P12.

## Consecuencias

Cambia el modelo «solo memoria» del README y de NFN-01. Room queda fuera mientras no haga falta historial consultable.
