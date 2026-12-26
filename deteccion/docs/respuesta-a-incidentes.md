# Respuesta a incidentes

**Existe:** la guía que acompaña a cada hallazgo y la que resulta de combinarlos. **Planeado para la fase E:** la máquina de estados que acompaña la desinstalación segura.

## Guías

| Guía | Cuándo | Primer paso |
| --- | --- | --- |
| `pedir_ayuda_antes_de_desinstalar` | Posible software espía o app de supervisión | Pedir ayuda a Seguridad desde otro teléfono. Desinstalar puede alertar a quien la instaló |
| `cortar_conexion_y_llamar_al_banco` | Posible troyano bancario | Cortar la conexión y llamar al banco desde otro teléfono |
| `prudente` | No se distingue espionaje de troyano | No usar apps bancarias ni escribir claves en este teléfono |
| `confirmar_si_la_reconoces` | App de doble uso, o coincidencia solo por el nombre con una de supervisión o de doble uso | Decir si la reconoce. Si no la instaló, pedir ayuda a Seguridad desde otro teléfono antes de desinstalar |
| `revisar_en_ajustes` | Configuración o app por revisar | Comprobar en Ajustes si se reconoce y se autorizó |

La guía prudente tiene cuatro pasos, y el informe los entrega en este orden en `guia_pasos`:

1. No uses apps bancarias ni escribas claves en este teléfono.
2. Desde otro teléfono, revisa tus cuentas y llama al banco si ves algo raro.
3. Pide ayuda a Seguridad desde otro teléfono.
4. No desinstales la app todavía.

El compilador impide combinar una clasificación con una guía incompatible. Si en una app concurren espionaje y troyano, aunque uno esté sin comprobar, su guía es la prudente. Los hallazgos de apps distintas conservan cada uno la suya: la interfaz debe dar prioridad a la prudente si coinciden en el mismo teléfono.

## Flujo planeado

```mermaid
stateDiagram-v2
    [*] --> Clasificar
    Clasificar --> PedirAyuda: posible espionaje
    Clasificar --> CortarConexion: troyano bancario
    PedirAyuda --> GuardarEvidencia: la persona decide continuar
    CortarConexion --> GuardarEvidencia
    GuardarEvidencia --> QuitarAccesos: accesibilidad y administrador
    QuitarAccesos --> Desinstalar: diálogo del sistema
    Desinstalar --> Comprobar
    Comprobar --> RecuperarCuentas
    RecuperarCuentas --> [*]
```

Los teléfonos de ayuda y del banco están pendientes. Deben salir de fuentes oficiales y no se incluyen hasta verificarlos.
