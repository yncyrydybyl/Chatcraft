# Matrix-Apps, deren APKs sich zu prüfen lohnen

Stand: 30. Dezember 2026. Gesucht sind Android-Apps, die Matrix nutzen und dabei eigene Event-Typen verwenden könnten, die in keinem öffentlichen Quellcode stehen.

**Am meisten versprechen Reddit, Beeper, der ByCS-Messenger und die deutschen TI-Messenger.** Bei Reddit ist über eigene Typen fast nichts bekannt. Bei den TI-Messengern sieht die Spezifikation eigene Hersteller-Typen ausdrücklich vor. Mehrere bekannte Kandidaten scheiden dagegen aus, weil ihr Quellcode offen liegt: Tchap, BundesMessenger, Twake Chat und das belgische BEAM.

So ist die Liste zu lesen:

- **Keine APK wurde heruntergeladen oder untersucht.** Der Ertrag ist eine Einschätzung, kein Befund.
- **Paket-ID:** Jede ID in den Tabellen stammt von einer geöffneten Google-Play-Seite; der App-Name ist dorthin verlinkt. Die Downloadzahlen sind Plays Angaben.
- **Beleg:** *Belegt* heißt, Hersteller, Behörde oder Code nennen Matrix. *Dritte* heißt, nur Außenstehende sagen es. *Verdacht* heißt, es ist eine Schlussfolgerung.
- **Quellcode „nicht gefunden“** heißt nicht „existiert nicht“. Eine GitHub-Codesuche war ohne Anmeldung nicht möglich.
- **GitHub-Repositories** wurden per Git abgefragt; die Webseiten selbst waren von hier aus gesperrt.
- **Bezug:** Wenn nichts anderes dasteht, ist Google Play der einzige gefundene legitime Weg.

## Rangliste

### Gruppe A: zuerst prüfen

| # | App und Hersteller | Paket-ID | Matrix-Beleg | Quellcode | Warum interessant |
|---|---|---|---|---|---|
| 1 | [Reddit](https://play.google.com/store/apps/details?id=com.reddit.frontpage), reddit Inc., 100 Mio.+ | `com.reddit.frontpage` | Dritte: „Reddit chat runs on Matrix (homeserver: https://matrix.redditspace.com)“ ([redact-reddit](https://github.com/Alig1493/redact-reddit/blob/249cf2e822e37d082e243731accdbe6ebf61edaf/redact_reddit_chat.py#L5)); [Rexit](https://github.com/MPult/Rexit/blob/39ee3203f04e4e99ed3ae5f2ae41e65294de1387/src/ReAPI/login.rs#L121) nutzt denselben Server | Nicht gefunden | Größte Reichweite, kaum dokumentiert. Denkbar sind Typen für Moderation, Community-Kanäle und Anfragen |
| 2 | [Beeper](https://play.google.com/store/apps/details?id=com.beeper.android), Automattic, 1 Mio.+ | `com.beeper.android` | Belegt: Architektur „heavily based on Matrix“ ([Beeper](https://blog.beeper.com/2024/04/09/how-beeper-android-works/)) | App nicht gefunden; Bridges und Bibliotheken [offen](https://developers.beeper.com/open-source/) | 13 Typen sind öffentlich. Interessant ist die Differenz: Labels, zusammengeführte Chats, Snooze, KI |
| 3 | [ByCS-Messenger](https://play.google.com/store/apps/details?id=de.bayern.stmuk.messenger.android), Manage Now für den Freistaat Bayern, 100.000+ | `de.bayern.stmuk.messenger.android` | Belegt: „private fork of Element Web“ (README im [Web-Quellpaket](https://bycs-messenger.manage-now.de/bycs-messenger-web.zip)) | [Web und Backend](https://www.bycs.de/rechtliche-dokumente/messenger/lizenz/index.html) ja; Android dort nicht angeboten | Eigene Typen sind im Web-Code schon nachgewiesen (siehe unten). Die App hat weitere Funktionen wie Notfallkontakte und Ruhezeiten |
| 4 | [Famedly](https://play.google.com/store/apps/details?id=com.famedly.talk), Famedly GmbH, 5.000+ | `com.famedly.talk` | Belegt: [gematik-Zulassung](https://fachportal.gematik.de/zulassungstabelle/import/CombinedZulassungenAll.xml) „Famedly TI-M Pro Client android“ | [SDK offen](https://github.com/famedly/matrix-dart-sdk), App nicht gefunden | Basis für weitere Produkte, etwa den Apotheken-Messenger; ein Fund könnte sich mehrfach auszahlen |
| 5 | [CHERRY TIM.Pro](https://play.google.com/store/apps/details?id=chat.amp.tim.cherry), Cherry Digital Health, 50+ | `chat.amp.tim.cherry` | Belegt: „based on the Matrix protocol“ ([Cherry](https://cherry-health.de/en/software/cherry-ti-messenger/)) | Nicht gefunden | Die Paket-ID deutet auf die AMP-Plattform von Awesome Technologies (Verdacht) |
| 6 | [AMP.chat](https://play.google.com/store/apps/details?id=chat.amp.messenger), Awesome Technologies, 100+ | `chat.amp.messenger` | Belegt für die Produktfamilie: Messenger „Matrix-basiert“ ([Hersteller](https://awesome-technologies.de/)) | App nicht gefunden | Wirbt mit Anbindungen an Schwesternnotruf, Dienstplan und Pflegeakte |
| 7 | [Caritas Messenger](https://play.google.com/store/apps/details?id=care.amp.messenger.caritas), Awesome Technologies, 5.000+ | `care.amp.messenger.caritas` | Belegt: seit 2018 „als Caritas Messenger im produktiven Einsatz“ ([Hersteller](https://awesome-technologies.de/)) | Nicht gefunden | Austausch von Patientendaten, abgestufte Rechte; guter Vergleich mit Nr. 6 |
| 8 | [Schulchat RLP](https://play.google.com/store/apps/details?id=de.rlp.schulchat), Pädagogisches Landesinstitut / fairkom, 10.000+ | `de.rlp.schulchat` | Belegt: „Fork of FluffyChat and Synapse“ ([Folien](https://matrix-2025.pages.dev/slides/slides_QTBJP3.pdf)) | Repository nicht gefunden; fairkom nennt für seine FluffyChat-Clients [AGPL](https://www.fairkom.eu/en/fairchat-matrix) | Aktive Lesebestätigung, Meldefunktion, Adressbuch mit Rollen |

### Gruppe B: gute Kandidaten mit mehr Unsicherheit

| # | App und Hersteller | Paket-ID | Matrix-Beleg | Quellcode | Warum interessant |
|---|---|---|---|---|---|
| 9 | [Next](https://play.google.com/store/apps/details?id=im.next.app), 2N Medya (Türkei), 10.000+ | `im.next.app` | Dritte: [Euronews](https://tr.euronews.com/2025/07/31/ovgu-elestiri-ve-tartismalar-10-soruda-next-sosyal-ve-next-mesajlasma) nennt Matrix als Basis; Elements Mitgründer spricht von einem Fork | Nicht gefunden; Element wirft [AGPL-Verletzung](https://www.thestack.technology/tchap-use-french-prime-minister/) vor (einseitiger Vorwurf) | Geschlossener Fork mit eigener Weiterentwicklung |
| 10 | [Element Pro](https://play.google.com/store/apps/details?id=io.element.enterprise), Element, 10.000+ | `io.element.enterprise` | Belegt in der Play-Beschreibung | Basis [Element X](https://github.com/element-hq/element-x-android) offen; laut Play mit zusätzlichen proprietären Teilen | Sauberer Vergleich gegen Element X zeigt genau die Pro-Zusätze |
| 11 | [ePost](https://play.google.com/store/apps/details?id=ch.klara.epost), ePost Service AG (Schweizerische Post), 100.000+ | `ch.klara.epost` | Belegt als Vorhaben: „messaging based on matrix“ ([Konferenz 2024](https://cfp.matrix.org/matrixconf2024/talk/FUXFHY/)) | Nicht gefunden | Briefe, Rechnungen und Signaturen; offen ist, ob sie über Matrix laufen |
| 12 | [Meedio](https://play.google.com/store/apps/details?id=io.meedio.android), Meedio (Dänemark), 5+ | `io.meedio.android` | Belegt: „based on the open Matrix communication standard“ (Play) | Nicht gefunden | Eigener Client; der Chef nennt „medical case boards“ als Schwerpunkt ([Element](https://element.io/blog/meedio-partners-with-element-to-deliver-sovereign-communications-across-europe/)) |
| 13 | [TI-Messenger PRO by Concat](https://play.google.com/store/apps/details?id=de.concat.timessengerprobyconcat), Concat, 1+ | `de.concat.timessengerprobyconcat` | Belegt: „Based on the open Matrix protocol“ (Play) | Nicht gefunden | Sehr neu; technischer Zulieferer unklar |
| 14 | [UROVISION TI-Messenger Pro](https://play.google.com/store/apps/details?id=de.cherry.tim.urovision), Cherry, 1+ | `de.cherry.tim.urovision` | Verdacht: „powered by CHERRY“, also wohl wie Nr. 5 | Nicht gefunden | Verordnungen und Befunde als Anwendungsfälle |
| 15 | [ApoPortal](https://play.google.com/store/apps/details?id=de.gedisa.apo_connect), GEDISA, 5.000+ | `de.gedisa.apo_connect` | Belegt für den Messenger: „bauen wir auf den Matrix-Messenger von Famedly auf“ ([Famedly](https://www.famedly.com/)); dass diese App ihn enthält, ist Verdacht | Nicht gefunden | Chat zusammen mit Terminverwaltung und Kundenanfragen |
| 16 | [TK-App](https://play.google.com/store/apps/details?id=de.tk.tkapp), Techniker Krankenkasse, 5 Mio.+ | `de.tk.tkapp` | Belegt für den [TI-Messenger der TK](https://element.io/matrix-in-europe); App als ePA-Frontend [zugelassen](https://fachportal.gematik.de/zulassungstabelle/import/CombinedZulassungenAll.xml) | Nicht gefunden | Versichertenseite: Fragebögen, Einwilligungen |
| 17 | [AOK Mein Leben](https://play.google.com/store/apps/details?id=de.aok.digen), AOK / EY, 1 Mio.+ | `de.aok.digen` | wie Nr. 16 | Nicht gefunden | Anderer Hersteller als TK, daher eigener Vergleichspunkt |
| 18 | [KKH ePA](https://play.google.com/store/apps/details?id=com.rise_world.epa.kaufmaennischeKrankenkasse), KKH / RISE, 100.000+ | `com.rise_world.epa.kaufmaennischeKrankenkasse` | Belegt: TI-Messenger „directly integrated into their ePA app“ ([RISE](https://cfp.2025.matrix.org/matrix-conf-2025/talk/CJSBUZ/)); die KKH [verlangt die ePA-App](https://www.kkh.de/digitale-gesundheit/epa/ti-messenger/faq) dafür | Nicht gefunden | Stellvertretend für viele Kassen-Apps mit `com.rise_world.epa.*`; eine genügt zunächst |
| 19 | [BARMER eCare](https://play.google.com/store/apps/details?id=de.barmer.ecare), BARMER / IBM, 500.000+ | `de.barmer.ecare` | wie Nr. 16 | Nicht gefunden | IBM-Linie, dritter unabhängiger ePA-Hersteller |

### Gruppe C: später oder bei freier Kapazität

| # | App und Hersteller | Paket-ID | Matrix-Beleg | Quellcode | Warum interessant |
|---|---|---|---|---|---|
| 20 | [NI2CE](https://play.google.com/store/apps/details?id=int.nato.ni2ce), NATO / Element, 1.000+ | `int.nato.ni2ce` | Belegt: „fork of the open source Element app“ ([Element](https://element.io/case-studies/nato)) | Fork nicht gefunden | „some customisations“; vermutlich wenige eigene Typen |
| 21 | [Luxchat4Gov](https://play.google.com/store/apps/details?id=lu.etat.ci.luxchat.gov.android), Staat Luxemburg, 5.000+ | `lu.etat.ci.luxchat.gov.android` | Belegt: „based on the Matrix technology“ ([Luxchat](https://www.luxchat.lu/en/technical-details/)) | Nicht gefunden | Eigene Zugangsregeln denkbar |
| 22 | [Luxchat](https://play.google.com/store/apps/details?id=lu.luxchat4gpe.android.x), LU-CIX, 100+; dazu [Classic](https://play.google.com/store/apps/details?id=lu.luxchat4gpe.android) und [Luxchat4Pro](https://play.google.com/store/apps/details?id=lu.luxchat4pro.android.x) | `lu.luxchat4gpe.android.x` | wie Nr. 21 | Nicht gefunden | Vergleich alte gegen neue App-Generation |
| 23 | [UMessenger](https://play.google.com/store/apps/details?id=de.unimedizin_mainz.im), Universitätsmedizin Mainz, 1.000+ | `de.unimedizin_mainz.im` | Belegt in der Play-Beschreibung; mit [IBM](https://2024.matrix.org/documents/talk_slides/LAB4%202024-09-20%2014_00%20Hans%20H%C3%BCppelsh%C3%A4user%20-%20Running%20a%20large-scale%20matrix%20messenger%20at%20university%20medical%20center%20mainz.pdf) aufgebaut | Nicht gefunden | Klinikfunktionen außerhalb der gematik-Welt |
| 24 | [BwMessenger](https://play.google.com/store/apps/details?id=de.bwi.bwmessenger), BWI, 100.000+ | `de.bwi.bwmessenger` | Belegt: „based on the open-source protocol Matrix“ (Play) | Eigenes Repository nicht gefunden; der [BundesMessenger](https://gitlab.opencode.de/bwi/bundesmessenger/clients/bundesmessenger-android) entsteht aus demselben Prozess | Die meisten `de.bwi.*`-Typen sind schon öffentlich; nur die Differenz zählt |
| 25 | [xt4health Messenger](https://play.google.com/store/apps/details?id=at.xtention.healthcare_messenger), x-tention, 10+ | `at.xtention.healthcare_messenger` | Verdacht: x-tention ist TI-M-Anbieter; die App-Seite nennt Matrix nicht | Nicht gefunden | Chat im Patientenportal |
| 26 | [LaoApp](https://play.google.com/store/apps/details?id=com.unitel.mocha.app), Unitel Lao, 1 Mio.+ | `com.unitel.mocha.app` | Dritte: laut Elements Mitgründer ein Fork ([The Stack](https://www.thestack.technology/tchap-use-french-prime-minister/)); die Zuordnung zu dieser App beruht auf dem Namen | Nicht gefunden | Super-App, weit weg vom Original; unsicher, ob noch Matrix |
| 27 | [Oodrive Work](https://play.google.com/store/apps/details?id=com.oodrive.work), Oodrive, 100+ | `com.oodrive.work` | Belegt für das Produkt: „We chose the Matrix protocol“ ([Konferenz 2025](https://cfp.2025.matrix.org/matrix-conf-2025/talk/A9YW3B/)); ob der Chat in dieser App steckt, ist Verdacht | Nicht gefunden | Chat neben Dokumentfreigabe |
| 28 | [NetSfere](https://play.google.com/store/apps/details?id=com.infinite.netsfere), Infinite Convergence, 50.000+ | `com.infinite.netsfere` | Verdacht: „NetSfere TI-Messenger“ seit 14.12.2026 [zugelassen](https://fachportal.gematik.de/zulassungstabelle/import/CombinedZulassungenAll.xml), aber vielleicht eine andere App | Nicht gefunden | Erst prüfen, wenn die TI-M-App klar ist |

## Warum die TI-Messenger so weit oben stehen

Die gematik-Spezifikation erwartet eigene Event-Typen. Ein „Fachverfahren“ ist dort eine Verkettung von Events „mit bestimmten Event-Typen und -Inhalten“; die Bezeichner müssen umgekehrte Domainnamen sein ([gemSpec_TI-M_Basis 1.3.0, Kap. 5.8.1](https://gemspec.gematik.de/downloads/gemSpec/gemSpec_TI-M_Basis/gemSpec_TI-M_Basis_V1.3.0.pdf)). Als Beispiel nennt sie den ausdrücklich „imaginären“ Typ `de.divi.notfalleinsatzprotokoll.v6`. Ob Hersteller das schon nutzen, ist offen.

**Beim Scannen heißt das: `de.gematik.*` ist bekannt, alles daneben ist der eigentliche Fund.**

## Was über eigene Typen schon bekannt ist

| App | Öffentlich bekannt | Lücke |
|---|---|---|
| Reddit | Nur der **Login**-Typ `com.reddit.token` ([Rexit](https://github.com/MPult/Rexit/blob/39ee3203f04e4e99ed3ae5f2ae41e65294de1387/src/ReAPI/login.rs#L121)), kein Event-Typ | Keine Liste eigener Event-Typen gefunden |
| Beeper | 13 Typen in [mautrix-go](https://github.com/mautrix/go/blob/main/event/type.go), etwa `com.beeper.room_features`, `com.beeper.transcription`, `com.beeper.stream.update` | Typen, die nur die App kennt |
| ByCS | State-Event `m.room.hashed_pin` (Raum-PIN), Raumtyp `m.custom_emergency`, Raum-Tag `m.emergency` (eigene Auswertung der [Quellpakete](https://www.bycs.de/rechtliche-dokumente/messenger/lizenz/index.html)) | Namen der Account-Data für Notfallgruppen und Ruhezeiten stehen nur in der nicht veröffentlichten Konfiguration |
| BundesMessenger | `de.bwi.room.user_function_labels`, `de.bwi.personal_notes_room`, `de.bwi.notification_times`, `de.bwi.notifications`, `de.bwi.account_restrictions`, `de.bwi.analytics` ([Code](https://gitlab.opencode.de/bwi/bundesmessenger/clients/bundesmessenger-android)) | Zusätze nur im BwMessenger |
| TI-Messenger | `de.gematik.tim.room.name`, `de.gematik.tim.room.topic`, `de.gematik.tim.account.permissionconfig.pro.v1`, `de.gematik.questionnaire.*` und weitere ([Basis](https://gemspec.gematik.de/downloads/gemSpec/gemSpec_TI-M_Basis/gemSpec_TI-M_Basis_V1.3.0.pdf), [Pro](https://gemspec.gematik.de/downloads/gemSpec/gemSpec_TI-M_Pro/gemSpec_TI-M_Pro_V1.1.0.pdf)) | Herstellertypen |

Der ByCS-Fund ist methodisch wichtig: Diese Typen beginnen mit `m.`, obwohl dieser Bereich der Matrix-Spezifikation vorbehalten ist. **Ein Scanner darf `m.*` deshalb nicht pauschal ausblenden, sondern muss gegen die Liste der offiziellen Typen prüfen.**

## Kontrollproben: Quellcode offen

Mit diesen Apps lässt sich messen, ob ein Scanner findet, was im Code steht.

| App | Paket-ID | Bezug | Quellcode | Nutzen als Test |
|---|---|---|---|---|
| Element X | `io.element.android.x` | [F-Droid](https://f-droid.org/en/packages/io.element.android.x/), Play | [GitHub](https://github.com/element-hq/element-x-android) | Kotlin mit Rust-SDK; Basis vieler neuer Forks |
| Element Classic | `im.vector.app` | [F-Droid](https://f-droid.org/en/packages/im.vector.app/), Play | [GitHub](https://github.com/element-hq/element-android) | Kotlin/Java; Basis älterer Forks |
| FluffyChat | `chat.fluffy.fluffychat` | [F-Droid](https://f-droid.org/en/packages/chat.fluffy.fluffychat/), Play | [GitHub](https://github.com/krille-chan/fluffychat) | Flutter; Vergleich für Schulchat |
| SchildiChat Next | `chat.schildi.android` | [F-Droid](https://f-droid.org/en/packages/chat.schildi.android/), Play | [GitHub](https://github.com/SchildiChat/schildichat-android-next) | Fork von Element X mit eigenen Typen |
| Twake Chat | `app.twake.android.chat` | Play | [GitHub](https://github.com/linagora/twake-on-matrix) | **Bester Positivtest:** viele `app.twake.*`-Kennungen, etwa `app.twake.chat.thread_resolved` |
| BundesMessenger | `de.bwi.messenger` | Play | [Open CoDE](https://gitlab.opencode.de/bwi/bundesmessenger/clients/bundesmessenger-android) | Bekannte `de.bwi.*`-Typen |
| BundesMessengerX | `de.bwi.messenger.x` | Play | [Open CoDE](https://gitlab.opencode.de/bwi/bundesmessenger/clients/bundesmessenger-x-android) | Fork der Element-X-Generation |
| Tchap | `fr.gouv.tchap.android.x` | Play | [GitHub](https://github.com/tchapgouv/tchap-x-android) | Behörden-Fork von Element X |
| BEAM (Belgien) | `be.bsc.app` | Play, nur Belgien | [GitHub](https://github.com/bsc-oss/beam-android) | Fork von Element X 26.03.2; keine eigenen Typen bei kurzer Suche |
| Tammy | `de.connect2x.tammy` | Play | [GitLab](https://gitlab.com/connect2x/tammy) | Eigenes SDK (Trixnity), weder Element noch Flutter |

## Geprüft und nicht aufgenommen

- **Rocket.Chat:** [App](https://play.google.com/store/apps/details?id=chat.rocket.android) und Projekt sind Open Source; Matrix betrifft nach dem [Konferenzvortrag](https://cfp.2025.matrix.org/matrix-conf-2025/schedule/export/schedule.json) den Server.
- **Decentraland:** Der neue Client nutzt das alte Matrix-System nicht mehr ([ADR-208](https://adr.decentraland.org/adr/ADR-208)), und der [Code](https://github.com/decentraland/godot-explorer) ist offen.
- **eM Client:** Matrix ist für [Version 11](https://www.emclient.com/blog/em-client-11-sneak-peek--matrix-chat-support-815) angekündigt. Für die Mobil-App fand sich kein Beleg.
- **Radar Chat:** kein Hinweis auf Matrix gefunden.
- **Texts:** Die Integrationen gehörten zur alten Desktop-App und werden [nicht mehr gepflegt](https://developers.beeper.com/open-source/).
- **LOGINEO NRW Messenger:** Die [Anleitung des Landes](https://www.logineo.schulministerium.nrw.de/_LOGINEO-NRW/Messenger/Installationanleiung/Installationsanleitung-LOGINEO-NRW-Messenger.pdf) verweist laut Suchauszug auf Element; eine eigene App fand sich bei Play nicht.
- **Dating, Gaming, Banking, Sport:** keine belegte Matrix-App gefunden. Die Suche war hier nur stichprobenartig.

## Empfohlenes Vorgehen

1. Scanner an Twake Chat, FluffyChat und Element X eichen.
2. Element Pro gegen Element X vergleichen. Die Basis ist bekannt, die Differenz klein.
3. ByCS prüfen. Zu erwarten ist mindestens `m.room.hashed_pin`.
4. Danach Reddit, Beeper und Famedly.
5. Bei den Kassen-Apps mit je einer App pro Hersteller beginnen: TK, AOK, KKH (RISE), BARMER (IBM).

Ein Treffer belegt nur, dass eine Zeichenkette in der App steckt, nicht dass der Typ gesendet wird. Umgekehrt können Verschleierung oder zur Laufzeit gebaute Namen Typen verbergen. Vor dem Zerlegen proprietärer Apps sollten Lizenzbedingungen und Rechtslage geprüft werden; das war nicht Teil dieser Recherche.

## Offene Punkte

- **TI-M-Apps ohne gefundene Android-ID** (alle „nicht verifiziert“): akquinet hat einen zugelassenen Android-Client, bei Play fand er sich nicht. Bei CompuGroup Medical und BITMARCK blieb offen, ob es eine Android-App gibt. T-Systems und RISE haben als Pro-Client in der [gematik-Liste](https://fachportal.gematik.de/zulassungstabelle/import/CombinedZulassungenAll.xml) nur Web-Versionen, Arvato nur Desktop.
- **Weitere Matrix-Installationen ohne App-Zuordnung:** [Element](https://element.io/matrix-in-europe) nennt unter anderem Delta (Ukraine), SAFOS (Schweden), MijnBureau (Niederlande) und als „classified“ geführte Installationen in Estland, Polen und der Schweiz. Eigene öffentliche Apps wurden dafür nicht gefunden; UNICC nutzt laut derselben Seite Element.
- **Reddit:** Eine offizielle Bestätigung fehlt. Ein einschlägiger TechCrunch-Artikel war nicht abrufbar (HTTP 403).
- **Datenbank als Abkürzung:** AppGoblin bietet nach [eigener Beschreibung](https://appgoblin.info/llms.txt) eine Suche nach Apps mit einem bestimmten SDK-Paketnamen. Eine Abfrage für `org.matrix` oder `org.matrix.rustcomponents` könnte unbekannte Matrix-Apps aufdecken, ist aber kostenpflichtig (HTTP 402) und wurde nicht genutzt.
- **Play-Suche:** Sie ist unvollständig und länderabhängig. BEAM erschien in der deutschen Suche nicht, in der belgischen schon.
