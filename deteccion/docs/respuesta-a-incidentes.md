# Respuesta a incidentes

**Existe:** la guía que acompaña a cada hallazgo y la que resulta de combinarlos. **Planeado para la fase E:** la máquina de estados que acompaña la desinstalación segura.

## Guías

| Guía | Cuándo | Primer paso |
| --- | --- | --- |
| `pedir_ayuda_antes_de_desinstalar` | Posible software espía o app de supervisión | Pedir ayuda desde otro teléfono. Desinstalar puede alertar a quien la instaló |
| `cortar_conexion_y_llamar_al_banco` | Posible troyano bancario | Cortar la conexión y llamar al banco desde otro teléfono |
| `prudente` | No se distingue espionaje de troyano | No desinstalar todavía, usar otro teléfono, pedir ayuda y, si hubo movimientos extraños, llamar al banco |
| `revisar_en_ajustes` | Configuración o app por revisar | Comprobar en Ajustes si se reconoce y se autorizó |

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
