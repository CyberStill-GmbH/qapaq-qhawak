# S06 · Pruebas

| Requisito | Prueba | Entrada | Resultado esperado |
| --- | --- | --- | --- |
| R01 | `s06_r01_ficha_completa` | Cada ficha sin uno de sus apartados | Rechazada |
| R02 | `s06_r02_etapas_y_peru_con_fuente` | Etapa sin fuente; fuente inexistente, sin usar o sin fecha ni aviso | Rechazada |
| R03 | `s06_r03_sin_indicadores` | Huellas, dominios, direcciones y paquetes, también disimulados | Rechazada |
| R03 | `s06_r03_las_fuentes_tampoco` | Indicador en el título; enlace a un sitio desconocido; fecha futura | Rechazada |
| R04 | `s06_r04_estable_y_caduca` | Las fichas del repositorio | Los dos apartados, con contenido |
| R05 | `s06_r05_los_comportamientos_se_cumplen` | Cada comportamiento contra las reglas | Exactamente las reglas declaradas |
| R06 | `s06_r06_la_persona_no_ve_familias` | Reglas, cadenas, guías y un informe | Ningún nombre de familia |
| R07 | `s06_r07_no_llegan_al_telefono` | Paquetes de los dos canales | Sin fichas |
| R08 | `s06_r08_peru` | Las fichas del repositorio | Apartado con fuente |
| R09 | `s06_r09_pago_predeterminado` | Emula y es la elegida; no lo es; sin saberlo; de Play | NFC-02; NFC-01; NFC-01 y NFC-02 pendiente; nada |
| R10 | `s06_r10_tecnicas_vigentes` | Técnica inexistente | Rechazada |

## Legítimos

Cartera de otra tienda elegida para pagar: NFC-02 pregunta. Está declarado como falso positivo.
