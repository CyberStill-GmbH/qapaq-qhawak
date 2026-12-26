# Modelo de amenazas del motor y del paquete de reglas

Alcance: lo que existe en la fase A. Las filas marcadas *planeado* no protegen todavía.

## Qué se protege

El resultado de la revisión, el inventario de apps, la línea base y las reglas. También a la persona: un aviso visible o una desinstalación apresurada puede ponerla en riesgo si la espía alguien cercano.

## Límites de confianza

1. **App observada → recolector.** Etiqueta, manifiesto y nombres los elige un posible atacante.
2. **Recolector → núcleo.** JSON por la frontera nativa.
3. **Almacenamiento → núcleo.** La línea base puede estar dañada o alterada.
4. **Distribución → núcleo.** El paquete de reglas puede llegar alterado.

## STRIDE

| Amenaza | Ejemplo | Control | Estado |
| --- | --- | --- | --- |
| Suplantación | Una app usa el nombre de paquete de otra | Los certificados viajan con la observación. Comparar paquete y certificado juntos | Datos: existe. Reglas: *planeado, fase B* |
| Suplantación | Un paquete de reglas falso | Firma Ed25519 | *Planeado, fase E*. Hoy solo se valida la estructura |
| Manipulación | Reglas alteradas para ocultar un hallazgo | Se rechazan reglas inválidas, ciclos de sustitución y formas no canónicas. Un paquete alterado pero válido **sí se acepta** hasta que haya firma | Parcial |
| Manipulación | Una regla leve que oculta otra grave | El validador rechaza esa sustitución | Existe |
| Manipulación | Volver a un paquete antiguo | Bloqueo de versiones anteriores | *Planeado, fase E* |
| Manipulación | Línea base truncada o editada | Un archivo no canónico cuenta como dañado. Una edición canónica no se detecta | Parcial |
| Repudio | No se sabe qué regla causó un aviso | Cada hallazgo incluye regla, versión, versión del conjunto y señales | Existe |
| Divulgación | Nombres de apps en registros | Los errores indican campo y posición, nunca el valor. El núcleo no escribe registros ni usa la red | Existe |
| Divulgación | Copia de seguridad con la línea base | Exclusión de copias y transferencias | *Planeado, fase C* |
| Denegación | JSON enorme, anidado o con miles de elementos | Límite de bytes antes de analizar, límites por lista, condiciones de profundidad 6 y 64 nodos | Existe |
| Denegación | Una observación rechazada deja una app sin revisar | El error es explícito. La interfaz debe mostrarla como no comprobada | Núcleo: existe. Interfaz: *pendiente* |
| Elevación | Fallo de memoria al leer datos hostiles | Crates propios con `forbid(unsafe_code)`. Fuzzing de contrato, línea base, paquete y YAML | Existe |

## Evasión

- **Provocar lecturas fallidas.** No reduce la gravedad: la regla queda sin comprobar con su gravedad completa.
- **Provocar un rechazo del contrato.** Un nombre visible de más de 200 caracteres invalida la observación. El recolector debe recortarlo; si no, una app podría evitar su revisión.
- **Hacerse pasar por app del sistema o gestionada.** `salvo` confía en esas señales. La fase C debe leerlas de fuentes que la app no controle.
- **Declarar Google Play como instalador.** Quien instala por ADB podría indicar `com.android.vending` como origen. Es una posibilidad que la fase C debe verificar. Que no conste un origen dudoso no prueba que la app venga de Play.
- **Superar el máximo de 2000 apps.** La revisión devuelve error, no un resultado parcial.

## Fuera de alcance

Un sistema comprometido con root puede falsear cualquier lectura. El motor no lo impide ni garantiza un teléfono limpio.
