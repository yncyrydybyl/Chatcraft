# Matrix-Nutzer über DNS und Zertifikate finden

Stand: 30. Dezember 2026. Schneller erster Durchlauf, keine vollständige Erfassung.

**Ergebnis:** 114 Domains haben einen antwortenden Matrix-Server, 79 weitere verweisen auf einen, der von hier aus nicht zu bestätigen war. Am wertvollsten sind Reddit (jetzt aus erster Hand belegt), Charité und UKE (viele `com.famedly.*`-Schlüssel), Schulchat RLP (`de.rlp.backup`) und die Stadt Stuttgart (`de.bwi`). Zertifikatslisten taugten nur für einzelne, schon bekannte Domains.

## Vorgehen und Zahlen

| Schritt | Umfang | Ergebnis |
|---|---|---|
| Kandidatenliste | 143.948 Domains: Tranco Top 100.000, weitere Behörden-Domains aus der Tranco-Million, Hochschulliste (Hipo), US-`.gov`-Liste (CISA), deutsche Behördenliste (robbi5), 303 selbst gewählte | |
| DNS-SRV `_matrix-fed._tcp` und `_matrix._tcp` | alle 143.948, über DNS-over-HTTPS (dns.google) | 147 Domains mit Eintrag, davon ein Teil Fehltreffer |
| `/.well-known/matrix/server` | 42.355 Domains (ohne Tranco 10.001 bis 100.000 und ohne kommunale US-Domains) | mit dem nächsten Schritt zusammen 105 Domains mit gültigem JSON |
| `/.well-known/matrix/client` | zuerst nur die 303 eigenen Domains, danach jede Domain mit Server-Treffer | siehe oben |
| Gegenprobe `/_matrix/client/versions` und `/_matrix/federation/v1/version` | 236 Domains mit irgendeinem Treffer | 114 bestätigt, 79 nur Verweis, 43 Fehltreffer |
| Zweite kleine Runde | 9 Namen aus Zertifikaten | 6 mit gültiger Matrix-Konfiguration (nicht in den 114 enthalten) |

- **Bestätigt** heißt: Der Server lieferte bei `/_matrix/client/versions` gültiges JSON mit `versions`. Mehrere Domains können denselben Server nutzen; es sind 106 verschiedene Serveradressen (Rastatt fünfmal, FAU, HHU und Mozilla je zweimal).
- **Verweis** heißt: gültige well-known-Datei oder plausibler SRV-Eintrag, aber keine bestätigende Antwort.
- **Software:** 64 Domains meldeten Synapse, der Rest überwiegend nichts. Tuwunel fand sich bei altlinux.org, sgu.ru und vg-oberding.de, continuwuity bei explodie.org.

## Bestätigte Funde mit eigenen Schlüsseln

Die Schlüssel stehen in der öffentlichen Datei `/.well-known/matrix/client`, sofern nichts anderes angegeben ist. Es sind **Konfigurationsschlüssel, keine Event-Typen**. Sie zeigen aber, welche Zusatzfunktionen und Namensräume der Client kennt.

| Domain | Organisation | Server | Eigene Schlüssel und Bedeutung |
|---|---|---|---|
| `reddit.com` | Reddit | Software nicht genannt | well-known verweist auf `https://matrix.redditspace.com`. In `/versions` steht zusätzlich `com.reddit.storage_version: 2023-03-06`. Verschlüsselung ist als Standard abgeschaltet |
| `ti-messenger.charite.de` | Charité, TI-Messenger | Synapse 1.165.0 | 17 `com.famedly.*`-Schlüssel, darunter `room_tasks`, `message_highlighting`, `group_management`, `reported_messages_administration`, `server_notices_administration`, `file_sharing_capabilities`, `applock_forced`, `tim_vzd`. Der Registrierungsdienst liegt unter `tim-x-tention.de` |
| `uke.de` | Universitätsklinikum Hamburg-Eppendorf | nicht genannt | `com.famedly.content_scanner`, `tim_vzd`, `recovery_key_string_only`, `custom_support_links`, `livekit_calls` |
| `famedly.de` | Famedly selbst | Synapse 1.167.1 | zusätzlich `com.famedly.organization_spaces`, `room_tasks`, `user_feedback_survey` |
| `schulchat.rlp.de` | Schulchat Rheinland-Pfalz | nicht genannt | `de.rlp.backup` mit Sicherheitsfragen, vermutlich für die Schlüsselsicherung |
| `stuttgart.de` | Stadt Stuttgart | Synapse 1.151.0 | `de.bwi` mit `federation` und `migration_bumx`; gleicher Aufbau wie `demo.bundesmessenger.de`, also sehr wahrscheinlich BundesMessenger |
| `linagora.com`, `twake.app` | Linagora | Synapse 1.160.0 (linagora.com) | `app.twake.chat` (Assistenten, Meet, gemeinsame Einstellungen), `t.server`, `m.federated_identity_services` |
| `beeper.com` | Beeper | Synapse 1.167.1 | Nur `com.beeper.msc4169` und `com.beeper.msc4446`; beide melden auch viele normale Synapse-Server, also **nichts Exklusives** |

**Für das App-Scannen:** `com.famedly.*`, `de.rlp.*`, `de.bwi*` und `com.reddit.*` sind jetzt als echte Namensräume belegt und gehören in die Suchmuster.

**x-tention:** Der bisherige Verdacht wird stärker. Die Charité-Konfiguration nutzt Famedly-Technik und zugleich einen Dienst unter `tim-x-tention.de`. Der xt4health Messenger könnte also auf Famedly aufbauen; bewiesen ist das nicht.

## Weitere bestätigte Organisationen

| Bereich | Domains |
|---|---|
| EU und Forschung | `ec.europa.eu` (Server `synapse-01.matrix.tech.ec.europa.eu`, eigene Anmeldung und Videodienst; der Name „tech“ lässt offen, ob das Haus breit damit arbeitet), `dlr.de`, `mpg.de`, `fz-juelich.de`, `gfz.de`, `ictp.it`, `kit.edu`, `gwdg.de` |
| Netzbetreiber der Wissenschaft | `sunet.se`, `surf.nl`, `switch.ch` |
| Kommunen (DE) | `alzenau.de`, `heusweiler.de`, `marburg.de`, `neu-wulmstorf.de`, `neuburg-donau.de` (Servername enthält `opendesk`), `treuchtlingen.de`, `rastatt.de`; auf den Rastatter Server verweisen auch `iffezheim.de`, `plankstadt.de`, `tengen.de` und `wiesloch.de`; `oberding.de` und `eitting.de` teilen sich einen Server |
| Hochschulen (DE) | TU Dresden, TUM, FAU, HHU, HU Berlin, Hamburg, Jena, Kassel, Köln, Mainz, Oldenburg, Osnabrück, Paderborn, Ulm, Augsburg, Bielefeld, Göttingen, Bochum, Freiberg, Wuppertal, THM, Hochschule München, Ostfalia, Bremerhaven |
| Hochschulen (Ausland) | TU Wien, Universität Wien, Innsbruck, Linköping (`liu.se`), Caen, UFRJ (Brasilien), Franklin (USA), Saratow (`sgu.ru`) |
| Firmen und Medien | `smi2.ru` (Russland), `moodle.com`, `geofabrik.de`, `catalyst.net.nz`, `sankakucomplex.com`, `netzpolitik.org`, `parity.io`, `polkadot.io`, `robonomics.network`, `openproject.com`, `zendis.de` |
| Bekannte Open-Source-Projekte | Mozilla, Ubuntu, Fedora, KDE, GNOME, NixOS, Arch, openSUSE, Blender, F-Droid, curl, Perl, Inkscape, Ansible |

Aus der Zertifikatsrunde kommen hinzu: Tchap mit eigenen Servern je Ressort (geprüft: `agent.elysee` und `agent.interieur`), `demo.bundesmessenger.de` sowie die Famedly-Testsysteme `tim-gamma.staging` und `laek-bw.staging`. Bei diesen fünf wurde nur die well-known-Datei gelesen.

## Nur Verweis gefunden

Diese Domains zeigen auf einen Matrix-Server, aber eine Antwort fehlt. Das kann an Sperren, internem Betrieb, veralteten Einträgen oder unserem Netzzugang liegen.

| Domain | Hinweis | Einschätzung |
|---|---|---|
| `epost.ch` | well-known nennt `https://community.epost.ch` und `org.matrix.msc3814` | Stark: ePost veröffentlicht die Matrix-Konfiguration selbst. Server nicht erreichbar |
| `lps.go.id` | Einlagensicherung Indonesien; Server `onetalk.lps.go.id`, Antwort HTTP 401; Verschlüsselung per Konfiguration abgeschaltet | Stark, **neu und kaum bekannt** |
| `mpba.gov.ar` | Staatsanwaltschaft der Provinz Buenos Aires; Antwort HTTP 403 | Stark, neu |
| `mikrotik.com` | well-known mit Videodienst | Stark |
| `samokat.ru` | Lieferdienst, Russland | Mittel bis stark |
| `canonical.com`, `cal.com`, `freebsd.org`, `alpinelinux.org` | well-known | Stark |
| `bitgo.com` | SRV auf `matrix-federation.bitgo-int.com`; Krypto-Verwahrer | Mittel, interessant |
| `frameo.biz`, `kartina.tv`, `windscribe.com`, `gemius.com`, `lanit.ru`, `qrator.net`, `bookline.hu` | nur SRV | Mittel |
| `agetic.gob.bo`, `ulakbim.gov.tr` | Behörden in Bolivien und der Türkei, nur SRV | Mittel |
| `awesome-technologies.de` | SRV auf `matrix.awesome-technologies.de`, dort HTTP 404 | Passt zum bekannten Hersteller |
| `rocket.chat` | SRV auf `open.rocket.chat` | Passt zur Matrix-Föderation von Rocket.Chat |
| `berlinmd.gov` | SRV auf `remote.berlinmd.gov` | Schwach, Zufallstreffer möglich |

## Namen aus Zertifikaten

Nur drei Domains brachten Brauchbares: `famedly.de`, `bundesmessenger.de` und `tchap.gouv.fr`.

Die Zertifikate von `famedly.de` enthalten Namen, die nach Kunden, Partnern oder Demos aussehen: `cliniserve`, `dedalus-ris-test`, `samedi-tim`, `stackit-tim`, `tim-techniker-epa`, `laek-bw`, `ukt`, `i-motion`, `ehex`, `leitstelle-1` bis `-5.116117` und `zi-testing.116117`. **Das ist nur ein Verdacht:** Ein Name im Zertifikat belegt keinen Vertrag und keinen laufenden Betrieb. `tim-techniker-epa` passt dazu, dass die TK einen TI-Messenger anbietet; offen bleibt, ob Famedly ihn liefert.

## Was nicht ging

- **Suche über alle Endungen:** crt.sh lehnt ein `%` mitten im Namen ab („Unsupported use of '%'“). Muster wie `matrix.%.gouv.fr` sind dort also nicht möglich, nur `%.beispiel.de`.
- **crt.sh** antwortete außerdem oft mit 429, 502 oder gar nicht. **Cert Spotter** brach bei `bund.de` nach 10 Sekunden ab und meldete später Überlastung; `amp.chat`, `luxchat.lu`, `gedisa.de` und `bycs-messenger.de` blieben deshalb ungeprüft.
- **Port 8448:** Kein einziger Server auf diesem Port war erreichbar, wohl wegen unseres Netzzugangs. Das ist der Standardport der Föderation. Viele „nur Verweis“-Fälle sind daher vermutlich echt.
- **Fehlende Antworten:** 19.238 von 42.658 well-known-Abrufen scheiterten (Zeitüberschreitung, Proxy-Fehler, Zertifikat, keine Webseite). Kein Treffer heißt also nicht „kein Matrix“.
- **Lücke bei Client-Dateien:** Wer nur `/client` veröffentlicht, wurde außerhalb der 303 eigenen Domains nicht gefunden. Genau so ist es bei Reddit, UKE, DLR und der EU-Kommission. Ohne Föderation fehlt die Server-Datei oft, und **gerade abgeschottete Dienste fallen so durch**.
- **Unterdomains:** Geprüft wurde fast nur die Hauptdomain. Die Charité fiel erst über ein Zertifikat auf.
- **Fehltreffer:** Ausgeschlossen wurden leere SRV-Ziele (`.`), nackte IP-Adressen von CDN-Anbietern, Skype-Einträge (`sipfed.online.lync.com`) und HTML-Seiten mit Status 200.

## Was sich als Nächstes lohnt

1. **`/client` für alle 42.000 Domains abfragen.** Größter erwarteter Ertrag; der Server-Durchlauf dauerte rund zehn Minuten.
2. **Kliniken und Krankenkassen gezielt prüfen**, mit Namen wie `ti-messenger.KLINIK.de` und `tim.KLINIK.de`, am besten aus Zertifikaten.
3. **Zertifikate mit einem Bezahl- oder Massenzugang durchsuchen**, um `matrix.*` und `ti-messenger.*` über alle Endungen zu finden.
4. **Verweise auf Port 8448 aus einem anderen Netz nachprüfen.**
5. **Die Apps von Famedly und Schulchat zuerst scannen.** Dort sind eigene Namensräume jetzt belegt.

Rohdaten und Skripte liegen nur vorübergehend in `/tmp/claude-0/s/461435542843/scratchpad/dns/` (`hits.json`, `hits.txt`, `srv.jsonl`, `wk.jsonl`).
