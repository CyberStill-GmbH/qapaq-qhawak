# Familias de la región

<!-- Generado con `qhawak-lab familias`. No editar a mano. -->

**En breve.** Qué publican sus fuentes de cada familia, qué puede ver Qhawak y qué no. Es para el equipo y el SOC: la persona nunca ve estos nombres. **Un aviso no prueba que sea una de ellas:** solo que el comportamiento es compatible con el que describen, y muchas apps legítimas comparten rasgos.

**Con cuidado.** Las fuentes se leyeron con una herramienta que las resume, no enteras. Antes de citarlas hacia fuera hay que releerlas. Los comportamientos se prueban con señales inventadas y con todas las reglas, también las experimentales: **en la app publicada, casi ninguna de estas avisaría todavía.**

## Qué avisaría

| Familia | Comportamiento simulado | Avisa |
| --- | --- | --- |
| BTMOB | accesibilidad y SMS, sin icono, de fuera de Google Play | ESP-02 |
| BTMOB | solo accesibilidad y con icono | **Nada. Es un hueco** |
| Relés NFC | inverso: de fuera de Google Play y elegida para pagar | NFC-02 |
| Relés NFC | puede hacer de tarjeta y no es la elegida | NFC-01 |
| Relés NFC | directo: solo lee la tarjeta de la víctima | **Nada. Es un hueco** |
| SpyNote | oculta, con accesibilidad, SMS, cámara y micrófono, de fuera de Google Play | ESP-02 |
| SpyNote | con icono y administradora del teléfono | ACC-03 |
| Zanubis | accesibilidad que toca la pantalla y SMS, de fuera de Google Play | TRO-02 |
| Zanubis | lo mismo, declarando que se muestra sobre otras apps | TRO-01 |
| Zanubis | solo accesibilidad, antes de volverse la app de mensajes | **Nada. Es un hueco** |

## BTMOB

Programa de control remoto que se alquila, activo en Brasil y Argentina según sus fuentes. Con él se crean apps falsas distintas en poco tiempo. Consultado el 2026-12-29.

| Etapa | Qué dicen las fuentes | Fuentes |
| --- | --- | --- |
| Cómo llegó | Se instala desde páginas y tiendas falsas. Las versiones recientes usan una app que lleva otra dentro. | ZI, E1, E2 |
| Cómo convencieron a la persona | Se presenta como un servicio de películas, una app conocida modificada o un organismo público, con una falsa pantalla de actualización. | ZI, E1, E2 |
| Qué accesos consiguió | Pide la accesibilidad y con ella se concede otros permisos. | ZI, E2, KB |
| Cuánto controla el teléfono | Muestra la pantalla a quien la maneja, toca por la persona, y lee archivos y contactos. | ZI, E1 |
| Si se oculta | Una fuente dice que oculta su icono. Otra, que tapa los avisos con una pantalla negra. | ZI, KB |
| Si puede leer códigos | Imita la pantalla de bloqueo para quedarse con el PIN y lee SMS y lo copiado. | ZI |

**Qhawak puede ver:** `accesibilidad.activo`, `sms.concedido`, `app.sin_icono_visible`, `app.arranque_automatico`, `app.instalador_fuera_de_play`.

**No puede ver:**

- La pantalla de bloqueo falsa y lo que se copia.
- La segunda app antes de que se instale.

**Dura entre versiones:**

- Instalarse desde fuera de la tienda.
- Usar la accesibilidad para concederse lo demás.
- Quedarse con el PIN del teléfono.

**Caduca:**

- El nombre, el icono y el señuelo.
- Si viene en una o en dos partes.

**No coinciden:**

- El icono oculto solo aparece en el resumen de una fuente.
- Impedir que la desinstalen aparece en una fuente y no en las demás.

**En el Perú:** En el resumen leído de estas fuentes no aparece el Perú. Hablan de Brasil, de Argentina y de Latinoamérica en general. (ZI, E1, E2, KB)

**MITRE ATT&CK:** T1516, T1628.001, T1636.004. Compatible con, no confirmado.

| Fuente | Título | Fecha |
| --- | --- | --- |
| ZI | [BTMOB RAT now targets Alipay PINs](https://zimperium.com/blog/from-lock-screen-to-wallets-btmob-rat-now-targets-alipay-pins), Zimperium | 2025-04-23 |
| E1 | [BTMOB: el troyano de acceso remoto que avanza en la región](https://www.eset.com/blog/es/hogar/seguridad-digital/btmob-el-troyano-de-acceso-remoto-que-avanza-en-la-region), ESET | 2026-04-06 |
| E2 | [BTMOB: stealthy RAT burrowing deep into Android devices](https://www.eset.com/blog/en/home-topics/cybersecurity-protection/btmob-stealthy-rat-burrowing-deep-android-devices), ESET | 2026-05-26 |
| KB | [BeatBanker: A dual-mode Android Trojan](https://securelist.com/beatbanker-miner-and-banker/119121/), Kaspersky | 2026-03-10 |

## Relés NFC

Varias familias, como NGate, SuperCard X, PhantomCard o RatOn, que llevan el pago de una tarjeta de un teléfono a otro. Hay dos maneras: leer la tarjeta de la víctima, o hacer que su teléfono presente la del estafador. Consultado el 2026-12-29.

| Etapa | Qué dicen las fuentes | Fuentes |
| --- | --- | --- |
| Cómo llegó | Se instala desde fuera de la tienda, a veces por otra app maliciosa que ya estaba. | E2, TP, GI |
| Cómo convencieron a la persona | Dice que protege o verifica la tarjeta. Suele haber una llamada o un mensaje del supuesto banco. | E2, TP, CS |
| Qué accesos consiguió | Pide muy poco: casi siempre solo NFC. Una familia, RatOn, usa además la accesibilidad y la administración. | E2, TP, CS, TR |
| Cuánto controla el teléfono | Directo: la víctima acerca su tarjeta y escribe el PIN, y otro teléfono paga con ella. Inverso: la app pide ser la elegida para pagar y el teléfono de la víctima presenta la tarjeta del estafador en un cajero. | E1, CS, KN |
| Si puede leer códigos | El PIN se pide en la propia app o por teléfono. | E1, E2, CS |

**Qhawak puede ver:** `app.emula_tarjeta_nfc`, `app.pago_predeterminado`, `app.instalador_fuera_de_play`.

**No puede ver:**

- En el modo directo, que la app lea una tarjeta: solo exige un permiso muy común.
- El PIN que se escribe y el otro teléfono.
- Desde Android 15, cuál es la app elegida para pagar.

**Dura entre versiones:**

- Instalarse desde fuera de la tienda.
- El pretexto de proteger la tarjeta.
- Pedir pocos permisos.
- Juntar la tarjeta con su PIN.

**Caduca:**

- El nombre, el icono y la marca.
- Sobre qué programa están hechas.

**No coinciden:**

- Ser la app elegida para pagar es imprescindible en el modo inverso y no hace falta en el directo.
- Una fuente describe cómo hacen de tarjeta y en el resumen de otras no aparece.

**En el Perú:** En el resumen leído de estas fuentes no aparece el Perú. Hay casos descritos en Brasil. (E1, E2, TP, CS, KN, TR, GI)

**MITRE ATT&CK:** T1644, T1417.002. Compatible con, no confirmado.

| Fuente | Título | Fecha |
| --- | --- | --- |
| E1 | [NGate Android malware relays NFC traffic to steal cash](https://www.eset.com/blog/en/research/ngate-android-malware-relays-nfc-traffic-to-steal-cash/), ESET | 2024-08-22 |
| E2 | [New NGate variant hides in a trojanized NFC payment app](https://www.eset.com/blog/en/research/new-ngate-variant-hides-in-a-trojanized-nfc-payment-app), ESET | 2026-04-21 |
| TP | [PhantomCard: New NFC-driven Android malware emerging in Brazil](https://www.threatfabric.com/blogs/phantomcard-new-nfc-driven-android-malware-emerging-in-brazil), ThreatFabric | 2025-08-14 |
| CS | [SuperCard X: exposing a Chinese-speaker MaaS for NFC Relay fraud](https://www.cleafy.com/cleafy-labs/supercardx-exposing-chinese-speaker-maas-for-nfc-relay-fraud-operation), Cleafy | 2025-04-18 |
| KN | [NFC skimming attacks](https://www.kaspersky.com/blog/nfc-gate-relay-attacks-2026/55116), Kaspersky | 2026-01-13 |
| TR | [The Rise of RatOn](https://www.threatfabric.com/blogs/the-rise-of-raton-from-nfc-heists-to-remote-control-and-ats), ThreatFabric | 2025-09-09 |
| GI | [WindRelay y SpyNote](https://www.group-ib.com/blog/windrelay-nfc-spynote-rat-combo-fraud/), Group-IB | 2026-08-12 |

## SpyNote

Programa de control remoto que se vende o se filtra, también con los nombres SpyMax y CypherRat. Sirve para espiar y para robar cuentas. Consultado el 2026-12-29.

| Etapa | Qué dicen las fuentes | Fuentes |
| --- | --- | --- |
| Cómo llegó | Llega por un mensaje con un enlace o por una página que copia la tienda oficial. Se instala desde fuera de ella. | CL, FS, DT |
| Cómo convencieron a la persona | Se presenta como un banco, una app conocida o una app bancaria certificada. A veces lo acompaña un programa legítimo de asistencia remota. | TF, CL |
| Qué accesos consiguió | Pide primero la accesibilidad y con ella se concede los demás. Declara cámara, micrófono y SMS. | CL, FS |
| Cuánto controla el teléfono | Ve la pantalla, usa la cámara, graba llamadas y sigue la ubicación. | TF, CL, FS, AT |
| Si se oculta | No muestra su icono y se quita de la lista de apps recientes. | CL, FS, DT |
| Si puede leer códigos | Registra lo que se escribe, lee SMS y copia códigos de apps que los generan. | TF, CL, DT |

**Qhawak puede ver:** `accesibilidad.activo`, `sms.concedido`, `camara.concedido`, `microfono.concedido`, `ubicacion.concedido`, `app.sin_icono_visible`, `app.instalador_fuera_de_play`, `app.exenta_de_bateria`.

**No puede ver:**

- Lo que ve o graba, y con quién se comunica.
- Que cierre los Ajustes para impedir que la desinstalen: solo se nota al intentarlo.

**Dura entre versiones:**

- Empezar por la accesibilidad.
- Registrar lo que se escribe.
- Dificultar la desinstalación.
- No mostrar icono.

**Caduca:**

- El nombre y la marca que imita.
- El servidor y la forma de cargar su segunda parte.
- Los nombres con que se vende.

**No coinciden:**

- Una fuente da SpyMax y CypherRat como otros nombres suyos. La ficha de MITRE no los recoge.
- Ser administradora del teléfono solo aparece en una fuente, y como posibilidad.

**En el Perú:** En el resumen leído de estas fuentes no aparece el Perú. Una habla de clientes europeos en 2023 y otra ve señuelos en portugués. (TF, CL, FS, DT, AT)

**MITRE ATT&CK:** T1429, T1430, T1636.004, T1624.001. Compatible con, no confirmado.

| Fuente | Título | Fecha |
| --- | --- | --- |
| TF | [Spyware with RAT capabilities targeting Financial Institutions](https://www.threatfabric.com/blogs/spynote-rat-targeting-financial-institutions), ThreatFabric | 2023-01-05 |
| CL | [SpyNote continues to attack financial institutions](https://cleafy.com/cleafy-labs/spynote-continues-to-attack-financial-institutions), Cleafy | 2023-07-31 |
| FS | [Take a note of SpyNote malware](https://www.f-secure.com/en/articles/take-a-note-of-spynote-malware), F-Secure | No consta |
| DT | [SpyNote Malware Part 2](https://dti.domaintools.com/spynote-malware-part-2/), DomainTools | 2025-08-22 |
| AT | [SpyNote RAT S0305](https://attack.mitre.org/software/S0305/), MITRE | 2025-04-25 |

## Zanubis

Troyano bancario dirigido a entidades del Perú. Se hace pasar por organismos y empresas conocidas y usa la accesibilidad. Consultado el 2026-12-29.

| Etapa | Qué dicen las fuentes | Fuentes |
| --- | --- | --- |
| Cómo llegó | Se instala desde fuera de las tiendas. La versión de 2025 usa una app que lleva otra dentro. | K1, KP |
| Cómo convencieron a la persona | Se presenta como un lector de documentos, como la autoridad tributaria, como la factura de una eléctrica o como un banco. | K1, K2, K7, KP |
| Qué accesos consiguió | Pide la accesibilidad y quedar fuera del ahorro de batería. | K1, K2, K7 |
| Cuánto controla el teléfono | Registra lo que se escribe o graba la pantalla con ciertas apps abiertas. Una falsa actualización bloquea el teléfono. | K1, K2 |
| Si puede leer códigos | Dibuja pantallas falsas, y puede leer y borrar SMS con códigos al volverse la app de mensajes por defecto. | K1, K7 |
| Si se oculta | Una fuente dice que oculta su icono. En el resumen de las demás no aparece. | K7 |

**Qhawak puede ver:** `accesibilidad.activo`, `sms.concedido`, `app.exenta_de_bateria`, `app.instalador_fuera_de_play`, `app.sin_icono_visible`.

**No puede ver:**

- Las pantallas falsas, lo que se escribe y lo que graba.
- Que se haya vuelto la app de mensajes por defecto: hoy Qhawak no lo lee.

**Dura entre versiones:**

- Usar la accesibilidad.
- Hacerse pasar por entidades del Perú.
- Quedarse con claves.

**Caduca:**

- El nombre y la marca que imita.
- Las apps que vigila.
- Cómo se instala y cómo se esconde del análisis.

**No coinciden:**

- La fuente de 2022 ya mostraba la autoridad tributaria como señuelo. Otra lo sitúa en 2023.
- Una fuente de 2025 dice que dejó de apuntar a monederos de criptomonedas. Otra del mismo día aún lo menciona.

**En el Perú:** Todas las fuentes lo sitúan en el Perú. En 2025 se hablaba de más de 130 víctimas en la última campaña. (K1, K2, K7, KP)

**MITRE ATT&CK:** T1453, T1417.002, T1636.004. Compatible con, no confirmado.

| Fuente | Título | Fecha |
| --- | --- | --- |
| K1 | [Zanubis in motion](https://securelist.com/evolution-of-zanubis-banking-trojan-for-android), Kaspersky | 2025-05-28 |
| K2 | [Informe de crimeware sobre ASMCrypt Lumma y Zanubis](https://securelist.com/crimeware-report-asmcrypt-loader-lumma-stealer-zanubis-banker/110512/), Kaspersky | 2023-09-28 |
| K7 | [An upsurge of new Android Banking Trojan Zanubis](https://labs.k7computing.com/index.php/an-upsurge-of-new-android-banking-trojan-zanubis/), K7 Labs | 2022-12-07 |
| KP | [Mobile malware posing as an invoice](https://www.kaspersky.com/about/press-releases/mobile-malware-posing-as-an-invoice-steals-banking-credentials-from-users), Kaspersky | 2025-05-28 |
