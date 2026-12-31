# Guía para crear una regla

**En breve.** Una regla nace de una fuente, se escribe en YAML con sus pruebas y sus evasiones, empieza **experimental** y no se publica hasta medirla en teléfonos y aprobarla. El ejemplo es real: [NFC-01](../reglas/NFC-01.yaml), que sigue en el paso 6.

```mermaid
flowchart LR
    accTitle: Vida de una regla
    accDescr: De la idea con su fuente se pasa a la especificación, el YAML, el compilador, el emulador, la medición en teléfonos y la aprobación. Si hay demasiados falsos positivos se vuelve al YAML.
    A["1. Idea<br/>con fuente"] --> B["2. Especificación"]
    B --> C["3. YAML<br/>experimental"]
    C --> D["4. Compilar"]
    D --> E["5. Emulador"]
    E --> F["6. Medir en<br/>teléfonos"]
    F -->|"Falsas alarmas"| C
    F --> G["7. Aprobar<br/>y publicar"]
```

*Qué mirar: entre el emulador y la publicación siempre hay teléfonos reales y dos aprobaciones.*

## 1. La idea

Hay fraudes que copian un pago sin contacto con una app que hace de tarjeta. Está descrito como [T1644 en ATT&CK Mobile](https://attack.mitre.org/techniques/T1644/).

- Anotar la fuente y su licencia en [licencias](licencias.md). No copiar código ni descargar malware.
- Preguntarse quién más se ve igual: carteras, transporte, llaves de acceso.
- Comprobar que Android deja leer la señal, y desde qué versión, en los [límites](limites-de-android.md).

## 2. La especificación

Añadir el requisito en `specs/`, con un número nuevo. El CI rechaza un cambio de reglas que no toque su especificación.

## 3. El YAML

```yaml
id: NFC-01
version: 1
estado: experimental
clasificacion: revisar
gravedad: media
guia: confirmar_si_la_reconoces
condicion:
  todas:
    - senal: app.emula_tarjeta_nfc
    - senal: app.instalador_fuera_de_play
salvo: [app.app_del_sistema, app.gestionada_por_mdm]
```

Es un resumen. El archivo real lleva también título, explicación, falsos positivos, pruebas, escenarios y evasiones. Todos los campos están en el [formato](../reglas/README.md).

| Decisión | En el ejemplo | Por qué |
| --- | --- | --- |
| Dos señales | Hace de tarjeta **y** vino de fuera de Play | Una sola avisaría de toda cartera |
| `revisar` | Pregunta, no acusa | Una cartera legítima se ve igual |
| `media` | No es urgente | No hay prueba de daño |
| Tres clases de prueba | Detecta, legítimo e incompleto | Sin las tres, no compila |
| Evasiones | Publicarse en Play, leer en vez de emular | Hay que saber qué no ve |

## 4. Compilar

Desde `deteccion/nucleo-rust`. Ejecuta las pruebas y las evasiones de cada regla y se detiene en el primer fallo.

```powershell
cargo run -q -p cli -- compilar ../reglas 1 laboratorio target/reglas.json
```

Después, volver a generar el [catálogo](catalogo-de-reglas.md) y la [trazabilidad](trazabilidad.md):

```powershell
cmd /c "cargo run -q -p cli -- catalogo ../reglas > ..\docs\catalogo-de-reglas.md"
```

```powershell
cmd /c "cargo run -q -p cli -- trazabilidad .. > ..\docs\trazabilidad.md"
```

## 5. Emulador

Una app inofensiva declara los accesos y se comprueba que la regla se cumple con lo que Android entrega de verdad. El CI lo hace en varias versiones de Android.

## 6. Medir

Seguir la [medición de falsos positivos](medicion-de-falsos-positivos.md). **Hoy ninguna regla experimental ha pasado de aquí.**

## 7. Aprobar y publicar

1. El responsable del proyecto y el SOC aprueban la lista de falsos positivos.
2. Se cambia `estado` a `activa` y se sube `version`.
3. Se genera otra vez el paquete que lleva la app, con los comandos de [`comprobar_reglas_incluidas.sh`](../../scripts/comprobar_reglas_incluidas.sh), y se copian el archivo y su huella. El CI rechaza cualquier diferencia.
4. Se publica una versión nueva de la app. Sin clave de producción no hay otra vía.
