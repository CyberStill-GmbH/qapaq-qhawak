# Revisión de apps de doble uso

**Traccar está aprobado, solo con el certificado de su autor.** Las 19 dudosas siguen como espionaje y falta que el SOC las valide: [resumen de una página](resumen-19-familias-soc.md). Revisión del 2026-12-26 de las 106 familias que podían abrir P11: 1 pasa a doble uso, 19 quedan dudosas y 86 siguen como espionaje. Criterio en [0007](decisiones/0007-doble-uso.md).

**Límites.** Nadie instaló las apps: lo dicho sobre avisos viene del fabricante o de su código. Salvo en Traccar, no consta que los certificados de la lista sean los de cada autor.

## Pasa a doble uso

| Familia | Paquete | Certificado | Uso legítimo | Avisa | Ocultación | Fuente |
| --- | --- | --- | --- | --- | --- | --- |
| Traccar | `org.traccar.client` | `AA752803…`, el de su autor en Google Play | Enviar tu posición a tu propio servidor | Icono y notificación al rastrear | Solo en `org.traccar.client.hidden`, que **sigue como espionaje** | [Play](https://play.google.com/store/apps/details?id=org.traccar.client), [compilación](https://raw.githubusercontent.com/traccar/traccar-client-android/v6.17/app/build.gradle), [certificado](https://reports.exodus-privacy.eu.org/en/reports/624302/), [aviso](https://raw.githubusercontent.com/traccar/traccar-client-android/v6.17/app/src/main/java/org/traccar/client/TrackingService.kt) |

El mismo paquete con cualquiera de los otros tres certificados que publica la fuente **sigue abriendo P11**: no son del autor y pueden ser copias modificadas. Exodus ya no lee la firma desde la versión 9.6, así que falta comprobar en un teléfono que la versión actual conserva ese certificado. Si lo cambió, no abrirá P11. Saldrá ESP-08, y solo en laboratorio, porque es experimental.

## Dudosas: siguen como espionaje

| Familia | Qué falta | A favor | En contra | Fuente |
| --- | --- | --- | --- | --- |
| **OneLocator** | Comparar su certificado con el de Google Play, y prueba de que no puede ocultarse | Comparte la ubicación con contactos invitados. Su web describe una notificación permanente | Todo lo que se sabe procede del fabricante | [Privacidad](https://locatorprivacy.com/) |
| **Bark** | Su certificado actual, y qué app usa hoy `com.pt.bark`: Play la llama «Bark for Chromebooks» | Control parental. El fabricante dice que los hijos sabrán que está | Lee mensajes por accesibilidad. No consta una notificación permanente. Encaja mejor en supervisión | [Ayuda](https://support.bark.us/en/articles/13461011-will-my-child-know-that-bark-is-installed), [Play](https://play.google.com/store/apps/details?id=com.pt.bark) |
| **Where's My Droid** | Si la versión de su web usa otro paquete | Encontrar tu teléfono. La de Play no se oculta | La de su web quita el icono y se abre desde una falsa calculadora | [Ocultar icono](https://www.wheresmydroid.com/support-content.html?t=hideicon) |
| **Cerberus** | Qué paquete lleva la versión disfrazada | Antirrobo. `com.lsdroid.cerberus.persona2` es el más cercano a pasar | Su web ofrece una versión disfrazada de componente del sistema | [Descargas](https://www.cerberusapp.com/downloads/en) |
| **TrackView** | Algún aviso a quien lleva el teléfono | Cámara de casa y localizar a la familia | Cámara, micrófono y grabación a distancia | [Preguntas](https://trackview.net/faq.html) |
| **SMSForward** | Si el certificado es el del autor | Código abierto, icono normal | Reenvía los SMS sin avisar. El autor retiró el APK porque se usaba en estafas | [Código](https://github.com/EnixCoda/SMS-Forward) |
| TrackMyPhones | Si las versiones antiguas también avisaban | Dos apps declaran una notificación permanente en Play | Incluye `com.app.spy_call_recorder` y `com.app.keylogger` | [Play](https://play.google.com/store/apps/details?id=com.gcm_call_sms_tracker.updated) |
| CallSMSTracker | Decidirla junto con TrackMyPhones: comparten un paquete | Declara notificación permanente | La fuente le atribuye `hiddensmstracker.com` | [Play](https://play.google.com/store/apps/details?id=com.gcm_call_sms_tracker.updated) |
| Unisafe | Cómo avisa | Antirrobo con seguro | Sin documentación técnica | [Play](https://play.google.com/store/apps/details?id=ru.usafe.usafe) |
| AllTracker | Si puede ocultarse | Uso familiar y de empresa | Cámara, micrófono y pantalla en directo. Avisar queda en manos del comprador | [Condiciones](https://alltracker.org/terms) |
| AndroidLost | Una fuente del fabricante: el dominio está aparcado | Buscar el teléfono | Se describe que puede ocultarse | Sin fuente directa |
| AntiFurtoDroid | Todo: la web no responde | Parece un antirrobo | Sin datos | Sin fuente |
| EasyLogger | Cómo avisa: las webs no abren | Seguridad infantil y de mayores | Sin datos | Sin fuente |
| FlashKeylogger | Todo: el dominio no existe | Nada comprobado | Registra lo que se teclea | Sin fuente |
| CouplerTracker | Una fuente del fabricante | Se presenta como app de pareja | Un paquete se llama «spyyourlovefree» | Sin fuente directa |
| AbsoluTrack | Todo: las webs no abren | Nombres de antirrobo | Sin datos | Sin fuente |
| WebWatcher | Algún aviso | Control parental y de empleados | El fabricante la llama discreta | [Web](https://www.webwatcher.com/faq/) |
| GPSTrackerLoki | Decidir si se separa `com.mobile.asgard`, que es solo el visor | Vigilar vehículos | Loki anuncia modo sigiloso y escucha a distancia | [Play](https://play.google.com/store/apps/details?id=com.mobile.loki) |
| MobileTrackerFree | Algún aviso | Hijos y empleados | Paquetes disfrazados, como `g.google.llc` | [Web](https://mobile-tracker-free.com/) |

## WebWatcher y ScreenTime

Siguen separadas. Una [nota de prensa de 2016](https://patch.com/connecticut/westport/awareness-technologies-acquires-screen-time-labs) dice que el fabricante de WebWatcher compró el control de Screen Time Labs. Hoy [su web](https://screentimelabs.com/) remite a Qustodio. Nada de eso prueba que las apps sean la misma.

La fuente también llama `ScreenTime` a WebWatcher, y `Discovenger` a Spynger, otra app de espionaje. `Discovenger` es a su vez una familia de supervisión. Las dos coincidencias están declaradas en `fuente.yaml` y ninguna une las familias.

## Siguen como espionaje

Salvo si se cita una web, el motivo sale de los nombres, sitios y paquetes de la propia fuente. «Sin prueba de aviso visible» indica que sigue aquí por la duda, sin investigarla a fondo.

- TheTruthSpy: marcas «spy» y paquetes com.systemservice, com.ttsapp.catchcheating.
- HelloSpy: paquetes disfrazados de ajustes: com.googlesettings.setting, com.wifiset.service.
- SpyAdvice: sitios spyadvice.com y freespyphone.net.
- Reptilicus: paquetes disfrazados: net.system_updater_abs341, net.androidcoreapp.androidbackup.
- PhoneSheriff: marcas Mobile Spy y RetinaSpy; phonesheriff.com redirige hoy a flexispy.com.
- OwnSpy: marca «spy» y paquete org.system.kernel.
- Cocospy: sitio best-mobile-spy.com y marcas «spy».
- VIPTrack: paquete com.mit.networkadapter imita un componente; sin prueba de aviso visible.
- Hoverwatch: paquetes com.android.core.mnt* imitan el sistema; marca SpyBubble.
- LetMeSpy: marca «spy»; la web ya no existe.
- Snoopza: paquetes com.android.core.mng* imitan el sistema.
- FlexiSpy: marca «spy»; paquetes com.telephony.android y com.android.phone.dialer.
- mSpy: marca «spy»; paquetes system.framework y android.sys.process.
- MeuSpy: sitios espiao.meuspy.com y espiaodecelulargratis.com.br.
- AppSpy: sitios appspy.com, freephonespy.net y mobilespyfree.net.
- iKeyMonitor: paquetes com.android.internet.* imitan el sistema.
- PanSpy: marca «spy».
- Spy24: marca «spy»; paquete app.spy24.systemwifi.
- CatWatchful: sin uso legítimo visible comprobado; paquetes opacos wosc.cwf.
- HighsterMobile: sitios bestcellphonespyapps.com y buyeasyspy.com; paquete org.secure.smsgps.
- iMonitorSpy: marca «spy»; paquete com.imonitor.ainfo.
- MobileTool: paquetes con palabras al azar (org.poleward.burghs…).
- ShadowSpy: marca «spy»; paquete com.runaki.synclogs.
- SpyHuman: marca «spy»; paquetes al azar y com.safesecureservice.
- uMobix: paquetes com.system.user y com.play.services imitan el sistema.
- Spymie: nombre «spy» y registrador de teclas en el paquete.
- TheOneSpy: marca «spy»; paquete com.android.services.
- ClevGuard: paquete com.kids.whatsapp (WhatsApp ajeno); sin prueba de aviso visible.
- EasyPhoneTrack: paquetes que imitan Snapchat: com.snapchat.trmonap; sitio spappmonitoring.com.
- SpyLive360: marca «spy»; paquetes com.wifi0, com.w0f0.
- XNSpy: marca «spy»; paquetes com.system.task y com.map.system.
- MobiSpy: marca «spy»; paquete com.psac.a.processservice.
- NeoSpy: marca «spy»; paquete com.nsmon.guard.
- SpyPhoneApp: nombre «spy»; comparte paquete con EasyPhoneTrack.
- AndroidMonitor: marca Ultimate Phone Spy; paquete com.ibm.fb usa nombre ajeno.
- TalkLog: paquetes disfrazados de ajustes: tech.logsettings, technic.settings.
- SpyMasterPro: marca «spy»; paquete con nombre de calculadora.
- FreeAndroidSpy: marca «spy».
- NetSpy: marca «spy»; paquete com.googleplay.settings.
- SpyMug: nombre «spy»; paquete com.service.mug.
- WtSpy: marca «spy».
- Xnore: paquete com.xno.systemservice imita el sistema.
- EspiaoAndroid: nombre «espião», sitio foxspy.com.br y paquete al azar.
- pcTattletale: paquete opaco com.avi.scbase; sin prueba de aviso visible.
- SpyEra: marca «spy».
- AiSpyer: marca «spy»; sitio disfrazado aivideoedit.com.
- SpyToApp: marca «spy»; paquete com.spytoapp.system.
- BlurSpy: marca «spy»; paquete …spyapp.
- AppMia: paquete com.android.system.devicelogs imita el sistema.
- TrackingSmartphone: paquete com.ts_settings; sin prueba de aviso visible.
- SpyphoneMobileTracker: sitios spyphone.com, spyfone.com y spy-phone-app.com.
- RealtimeSpy: marca «spy»; paquete …spyapp.
- jjspy: marca «spy»; paquete com.backup.tt disfrazado de copia.
- AndroidSpy: marca «spy»; paquetes de teclado, cámara y pantalla.
- AndroidPolice: paquetes al azar (afs.hbmoczc, bv.vemzye).
- Bulgok: paquete com.bulgakov.bug; sin prueba de aviso visible.
- Tracku: paquetes que imitan Google y Android: com.google.android.bacfup.
- KidsShield: marcas TiSpy y SelfSpy, paquetes al azar y com.android.inputmethod.latinmy; KidLogger (net.kidlogger.kidlogger) publica uso parental, pero no consta aviso.
- SpyKontrol: marca «spy»; paquetes al azar.
- Trackplus: marcas Spy2Mobile y SpyToMobile.
- MyCellSpy: marca «spy»; paquete com.sev.android.systemdev.
- Spylix: marca «spy»; paquete …spyapp.
- MonitorUltra: sitio spyequipmentuk.co.uk; paquete com.sec.provider.mobile.android.
- TheWiSpy: marca «spy».
- Observer: paquete com.system.settings imita el sistema.
- Mrecorder: su web anuncia modo sigiloso: sin icono ni notificaciones (https://mrecorder.com/).
- PhoneSpy: marca «spy»; paquete com.wlset.info.
- ShadySpy: marca «spy»; dominio hoy en venta, sin fuente del fabricante.
- SmartKeylogger: registrador de teclas; la web del fabricante no lo documenta.
- SpyNote: marca «spy»; paquete «stubspynote».
- MobiStealth: marca «stealth»; paquetes stealthLight.sys y phone.Secure.
- Ahmyth: paquete disfrazado net.droid.talk218; sin uso legítimo comprobado.
- BosSpy: marca «spy»; paquete com.android.preference.help.mole.
- Fenced: sitio y paquete mobilespy.io; fenced.ai no dice si avisa.
- Trackji: paquete com.android.wifi.tracker imita el sistema.
- XDSpy: marca «spy».
- SpyApp: marca «spy»; paquete al azar.
- MySpyApps: marca «spy».
- OneSpy: marca «spy»; paquetes com.android.system.app y com.android.settings.app.
- BrunoEspiao: nombre «espião»; paquetes al azar.
- Spyone: marca «spy»; paquetes al azar y «Aktualizacja.apps» (actualización).
- eagleSPY: marca «spy».
- Buhsam: paquete com.google.android.network imita a Google.
- Msafely: marcas SpyX y SpyPhone; paquete de un instalador ajeno.
- Stalkerware: el sitio y el nombre son literalmente «stalkerware»; paquete com.simundkarten.g4.cc.starter.
- Spynger: marca «spy»; paquete update.service.android.pynger, disfrazado de actualización.
