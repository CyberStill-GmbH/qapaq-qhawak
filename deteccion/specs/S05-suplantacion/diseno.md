# S05 · Diseño

**En breve.** Un crate nuevo, `similitud`, normaliza nombres y calcula la huella de un icono. Se une al motor envolviendo el catálogo de indicadores, así que nada cambia mientras la lista esté vacía.

## Piezas

```mermaid
flowchart LR
    accTitle: De la app a la señal
    accDescr: Kotlin entrega el nombre y el icono reducido. El crate similitud los compara con la lista protegida. Hacen falta dos parecidos para la regla SUP-01.
    A["Nombre visible"] --> N["Normalizar<br/>y comparar"]
    B["Icono de 32 × 32"] --> H["Huella"]
    P["Paquete"] --> C{"¿Es el de<br/>una protegida?"}
    L["Lista protegida<br/>(vacía)"] --> N
    L --> H
    L --> C
    N --> R{"¿Dos o más, y no<br/>es la original?"}
    H --> R
    C --> R
    R -->|"Sí"| S["SUP-01<br/>(inactiva)"]
```

*Qué mirar: ninguna flecha llega sola a SUP-01.*

| Pieza | Dónde |
| --- | --- |
| `Visible`: nombre e icono del lanzador. `Icono`, 1024 valores de gris | `dominio` |
| Señales derivadas `app.nombre_parecido`, `app.icono_parecido`, `app.paquete_de_protegida` | `dominio::Rasgo` |
| `Protegidas`, `HuellaDeIcono`, `Nombre` | `similitud` |
| `ConApariencia<I>`, que envuelve un `CatalogoIndicadores` | `similitud` |
| `InformeApp::parecida`, la entidad a la que se parece en dos cosas | `aplicacion` |
| Nombre e icono del lanzador, solo si se piden con `iconos = true` | Kotlin, `LectorDeApp` |

## Nombre

1. Se quitan los invisibles y adornos como «™», y las letras dibujadas pasan a letras. NFKC y esqueleto de UTS 39, con [`unicode-security`](https://crates.io/crates/unicode-security). Después, sin marcas, en minúsculas y solo letras y números.
2. **Dos veces:** pasando a minúsculas antes del esqueleto y después. «I» y «l» solo se confunden en mayúscula, y «0» con «O». Basta con que coincida una.
3. El esqueleto parte la «m» en «rn». Se vuelve a juntar, para que una letra no cuente como dos. «i» y «l» se unen, y también las cifras que se leen como letras, si la palabra tiene alguna letra.
4. Parecido: 100 si son iguales; si no, `100 − distancia × 100 / longitud mayor`. Intercambiar dos letras seguidas cuenta como un cambio. Umbral: 80.
5. Con un parecido suficiente hace falta además una palabra propia en común, que no sea «banco», «app» o parecidas.
6. O bien lleva todas las palabras propias de la protegida y lo que sobra se puede partir entero en palabras comunes, reclamos y cifras.
7. Si tiene un carácter que da la vuelta al texto, se lee también al revés.

Se elige la entidad con más coincidencias, y las tres señales hablan solo de ella.

## Icono

Gris de 32 × 32, sin la forma del lanzador. Una rejilla de 8 × 8 compara cada celda con la de su derecha y la de abajo: hay borde si la claridad cambia al menos 12 tonos de 255, y se anota hacia dónde. Con menos de 16 bordes, de 128, no hay huella.

La diferencia entre dos iconos es la parte de los bordes de cualquiera de los dos en que no coinciden. Umbral: 25 de 100. **El fondo no cuenta**, porque compartir un fondo liso no es parecerse. **Su punto débil** son las formas: con dibujos sintéticos, dos discos claros del mismo tamaño con símbolos distintos salen parecidos casi siempre. Por eso el icono solo no basta.

El color no se usa: los lanzadores lo cambian.

## Una regla que nadie aplica

SUP-01 nace con un estado nuevo, `inactiva`: se valida y se ejecutan sus pruebas al compilar, pero no entra en ningún canal y siempre consta en `sin_activar`, también en laboratorio. El formato del paquete no cambia. Pasa a experimental cuando haya lista.

Dejarla experimental con la lista vacía haría que todas las apps dijeran «no se pudo comprobar», o peor, «no se parece a nada».

## Límites de recursos

100 entidades con 16 valores de cada clase, 200 caracteres por etiqueta, 1024 puntos por icono. Se descarta antes por longitud.

## Alternativas descartadas

| Alternativa | Motivo |
| --- | --- |
| Tabla propia de caracteres parecidos | UTS 39 la mantiene Unicode |
| Reconocer el icono con un modelo de aprendizaje | Sin datos que lo validen, el encargo lo prohíbe |
| Comparar el icono en Kotlin | Las decisiones van en Rust |
| Guardar los iconos originales en el repositorio | Son marcas de otros. Basta la huella |
| Lista en el paquete firmado, ya | Cambiaría su formato para algo vacío. Se añade cuando se apruebe |
