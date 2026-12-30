# S08 · Pruebas

| Requisito | Prueba | Entrada | Resultado esperado |
| --- | --- | --- | --- |
| R01 | `s08_r01_nueve_datos` | Todos presentes, ausentes e ilegibles | Nueve filas siempre, con sus textos |
| R01 | `s08_r01_un_telefono_corriente_no_queda_incompleto` | Sin poder leer el root ni la depuración inalámbrica | La revisión no consta incompleta. Los dos datos dicen que no se saben |
| R02 | `s08_r02_solo_informan` | Las reglas DIS | Informativas, `configuracion_de_riesgo`, experimentales |
| R03 | `s08_r03 certificado añadido` | Kotlin: nombres `user:` y `system:` | Solo si hay alguno. En emulador, uno de prueba |
| R04 | `s08_r04_antiguedad_del_parche` | 365 y 366 días; reloj atrasado; ilegible | No; sí; sin comprobar; sin comprobar |
| R05 | `s08_r05_root_nunca_descartado` | Sin indicios | Sin comprobar, y así lo dice |
| R06 | `s08_r06_con_administracion` | Con dueño, sin él y sin saberlo | Lo dice en el primero y el último |
| R07 | `s08_r07_no_toca_las_apps` | Propiedad: dispositivo al azar | Mismas apps, gravedad y guía |
| R08 | `s08_r08_solo_con_relacion` | ADB con depuración; sin bloqueo en CAD-01 y CAD-03; parche antiguo | Se menciona; solo en CAD-03; nunca. Mismas etapas |
| R09 | `s08_r09_sin_identificadores` | Esquema de la observación | Sin campos de modelo, fabricante ni identificador |
| R10 | `s08_r10_sin_regla` | Solo VPN, administración, opciones de desarrollador e indicios de root | Sin hallazgo |
| R11 | `s08_r11_cada_regla_abre_su_ajuste` | Cada regla DIS | `ajustes_de_riesgo` da su pantalla y el aviso |
| R12 | `s08_r12 otro perfil deja la duda` | Kotlin: ausente con uno y con dos perfiles | Ausente; sin comprobar |

## Legítimos

Teléfono de empresa con certificado, VPN y administración; quien programa, con depuración; persona mayor sin bloqueo. Nada se presenta como un ataque.
