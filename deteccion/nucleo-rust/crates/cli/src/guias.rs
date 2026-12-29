//! Todos los textos que ve la persona cuando sigue un plan, para que Seguridad los revise. Salen del código: lo aprobado
//! es lo que se enseña.

use std::fmt::Write;

use dominio::{
    AccesoRetirable, AccionSistema, AvisoComprobacion, AvisoPlan, Cierre, ComoSeComprueba, Falta,
    Guia, InstaladorDelGrupo, MotivoBloqueo, Paso, PasoConcreto, PreguntaPlan, Quien,
    ResultadoRetirada, SobreElInstalador, TipoResto, UltimoRecurso,
};

const INICIO: &str = "# Guías para revisar con el SOC

<!-- Generado con `qhawak-lab guias`. No editar a mano. -->

**En breve.** Estos son todos los textos que ve la persona al seguir un plan. Salen del código, así que lo que se apruebe aquí es lo que se enseña. **Nada está aprobado todavía.** Para pedir un cambio, basta citar el código entre comillas invertidas.

## Qué hace falta de Seguridad

| | Qué | Por qué |
| --- | --- | --- |
| 1 | Al menos un canal de ayuda: nombre, teléfono, horario y fecha en que se comprobó | Sin él, los planes no se activan en la app publicada |
| 2 | Revisar los textos, sobre todo los de violencia de pareja y los de una llamada falsa en curso | Un consejo mal puesto puede poner en peligro a alguien |
| 3 | Decidir cuántos días se guarda un caso cerrado. Propuesta: 90 | Sirve para reabrirlo si la app vuelve. Quien use el teléfono podría verlo |
| 4 | Decir cómo recibe Seguridad los datos de la app | Hoy solo se guardan en el teléfono |
| 5 | ¿Vuelve a avisar una app que la persona decidió conservar cada vez que se actualiza? | Hoy sí. Avisar mucho enseña a no mirar; no avisar deja pasar una actualización dañina |
| 6 | Que lea los textos una organización que acompañe a víctimas de violencia de pareja | Lo recomendó un revisor. Nadie con esa experiencia los ha visto |
| 7 | Nombrar a dos personas que aprueben una excepción de reglas | El procedimiento ya las exige |

**No los inventa este motor.** Los teléfonos deben salir de una fuente oficial.

## Por dónde empieza cada caso

```mermaid
flowchart TB
    accTitle: Primer paso de cada caso
    accDescr: Un posible troyano empieza por cortar la conexión y llamar al banco. El posible espionaje empieza por pedir ayuda. Una duda empieza por preguntar si la reconoce y quién se la pidió. Ninguno empieza por desinstalar.
    A[\"Posible troyano\"] --> B[\"Cortar la conexión<br/>y llamar al banco\"]
    C[\"Posible espionaje,<br/>supervisión o ambiguo\"] --> D[\"Pedir ayuda desde<br/>otro teléfono\"]
    E[\"Duda\"] --> F{\"¿La reconoce?\"}
    F -->|\"No, o no sabe\"| D
    F -->|\"Sí\"| G{\"¿Se la pidió alguien?\"}
    G -->|\"Nadie\"| H[\"Se conserva\"]
    G -->|\"Un conocido o su trabajo\"| D
    G -->|\"Un desconocido, el banco,<br/>soporte o no sabe\"| I[\"Cortar, banco y ayuda\"]
    B --> J[\"Quitar accesos, desinstalar,<br/>comprobar y cambiar claves\"]
    D --> J
    I --> J
```

*Qué mirar: ninguna flecha lleva directamente a desinstalar.*

**Si teme por su seguridad, o no contesta**, el orden pasa a ser: pedir ayuda, llamar al banco y, al final, cortar la conexión, que es lo que más se nota. Los tres siguen a la vista y ninguno espera a otro. Que teme no queda guardado en el teléfono.

**Si hay alguien conectado ahora y no teme**, cortar la conexión va primero.

**Conservar una app** pregunta siempre quién se la pidió. Si la guio un desconocido, solo Seguridad puede cerrar el caso.

";

fn tabla<'a>(
    texto: &mut String,
    titulo: &str,
    nota: &str,
    filas: impl Iterator<Item = (&'a str, &'a str)>,
) {
    let _ = write!(
        texto,
        "## {titulo}\n\n{nota}\n\n| Código | Texto |\n| --- | --- |\n"
    );
    for (codigo, descripcion) in filas {
        let _ = writeln!(texto, "| `{codigo}` | {descripcion} |");
    }
    texto.push('\n');
}

macro_rules! filas {
    ($tipo:ty) => {
        <$tipo>::TODOS.iter().map(|x| (x.nombre(), x.descripcion()))
    };
}

fn comprobacion(como: ComoSeComprueba) -> &'static str {
    match como {
        ComoSeComprueba::Observada(_) => "Se mira el teléfono",
        ComoSeComprueba::Inventario => "Ya no está en la lista de apps",
        ComoSeComprueba::Desactivada => "Consta como desactivada",
        ComoSeComprueba::PalabraDeLaPersona => "Lo dice la persona",
    }
}

fn nombre(paso: PasoConcreto) -> String {
    match paso {
        PasoConcreto::Quitar(acceso) => acceso.descripcion().to_owned(),
        PasoConcreto::QuitarInstalacion => "Quítale el permiso de instalar apps".to_owned(),
        PasoConcreto::Desactivar => "Desactívala, si venía con el teléfono".to_owned(),
        PasoConcreto::Desinstalar => "Desinstálala".to_owned(),
        PasoConcreto::CortarConexion => "Activa el modo avión y apaga el wifi".to_owned(),
        PasoConcreto::Ajuste(senal) => format!("Ajuste de riesgo: «{}»", senal.descripcion()),
    }
}

/// El documento entero.
pub(crate) fn documento() -> String {
    let mut t = INICIO.to_owned();
    t.push_str("## Guía de cada hallazgo\n\nSe ven siempre, también sin canal de ayuda.\n\n");
    for guia in Guia::TODOS {
        let _ = write!(t, "**`{}`**\n\n", guia.nombre());
        for (i, paso) in guia.pasos().iter().enumerate() {
            let _ = writeln!(t, "{}. {paso}", i + 1);
        }
        t.push('\n');
    }
    tabla(&mut t, "Pasos", "Qué toca ahora.", filas!(Paso));
    tabla(
        &mut t,
        "Avisos junto a un paso",
        "Se muestran antes de que la persona actúe.",
        filas!(AvisoPlan),
    );
    tabla(
        &mut t,
        "Preguntas junto a un paso",
        "Se pueden dejar sin contestar. Sin respuesta, se actúa con la mayor prudencia.",
        filas!(PreguntaPlan),
    );
    tabla(
        &mut t,
        "¿Alguien te pidió instalarla?",
        "Se pregunta siempre antes de aceptar «la reconozco»: a la víctima de una llamada falsa le hicieron instalarla.",
        filas!(Quien),
    );
    tabla(
        &mut t,
        "Accesos que se quitan, en este orden",
        "La accesibilidad primero: con ella, la app puede deshacer los demás pasos.",
        filas!(AccesoRetirable),
    );

    t.push_str("## Qué pantalla abre cada paso\n\nQhawak solo la abre. Si la primera no existe se prueba la segunda, y si tampoco, se explica por escrito.\n\n| Paso | Android 8 a 10 | Desde Android 11 | Si no está | Cómo se comprueba | Si falla |\n| --- | --- | --- | --- | --- | --- |\n");
    for paso in PasoConcreto::todos() {
        let (antes, ahora) = (paso.ficha(29), paso.ficha(34));
        let como = if antes.comprobacion == ahora.comprobacion {
            comprobacion(ahora.comprobacion).to_owned()
        } else {
            format!(
                "{}. Hasta Android 10, {}",
                comprobacion(ahora.comprobacion),
                comprobacion(antes.comprobacion).to_lowercase()
            )
        };
        let _ = writeln!(
            t,
            "| {} | {} | {} | {} | {como} | {} |",
            nombre(paso),
            pantalla(antes.accion),
            pantalla(ahora.accion),
            pantalla(ahora.alternativa),
            ahora.si_falla.descripcion(),
        );
    }
    t.push('\n');
    tabla(
        &mut t,
        "Cuando no se puede seguir en el teléfono",
        "Se vuelve a pedir ayuda. Siguen a la vista no usar el banco aquí y cambiar las claves desde otro teléfono.",
        filas!(MotivoBloqueo),
    );
    tabla(
        &mut t,
        "Último recurso",
        "Solo con el caso bloqueado y con Seguridad ya acompañando.",
        filas!(UltimoRecurso),
    );
    tabla(
        &mut t,
        "Quién instaló la app",
        "Cuando dos apps están relacionadas.",
        filas!(InstaladorDelGrupo),
    );
    tabla(
        &mut t,
        "¿Reconoces a quien la instaló?",
        "Solo si no tiene un aviso propio.",
        filas!(SobreElInstalador),
    );
    tabla(
        &mut t,
        "Resultado de la comprobación",
        "Después de desinstalar.",
        filas!(ResultadoRetirada),
    );
    tabla(
        &mut t,
        "Qué faltó por comprobar",
        "Con uno solo de estos, nunca se dice «resuelto».",
        filas!(Falta),
    );
    tabla(
        &mut t,
        "Avisos de la comprobación",
        "No cambian el resultado.",
        filas!(AvisoComprobacion),
    );
    tabla(
        &mut t,
        "Restos",
        "Nunca se llaman malware ni se aconseja desinstalarlos.",
        filas!(TipoResto),
    );
    tabla(
        &mut t,
        "Cómo termina un caso",
        "Se refiere a esa app, nunca a todo el teléfono.",
        filas!(Cierre),
    );
    t.truncate(t.trim_end().len());
    t.push('\n');
    t
}

fn pantalla(accion: AccionSistema) -> &'static str {
    match accion {
        AccionSistema::Indicaciones => "Ninguna: se explica por escrito",
        otra => otra.descripcion(),
    }
}
