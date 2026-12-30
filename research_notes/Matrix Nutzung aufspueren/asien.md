# Matrix in Asien: Apps, Firmen, Behörden, Hochschulen

Stand: 30. Dezember 2026. Schnelle Suche, keine vollständige Erfassung.

**Ergebnis:** Zwei staatliche Messenger in Asien laufen nachweislich auf Matrix, und beide waren in unseren Notizen bisher nicht erfasst: **Beep Pakistan** (nationale IT-Behörde) und **Uchar** (Uzinfocom, Usbekistan). In China setzt **Alibaba** Matrix als Verbindung zwischen KI-Agenten und Menschen ein. In Vietnam gibt es mit **Owla** eine kleine Matrix-App. Für die Viettel-Familie außerhalb von Laos fand sich kein Beleg. Für Matrix in asiatischen Spielen oder IoT-Geräten fand sich ebenfalls nichts.

## Belegte Funde

„Selbst geprüft“ heißt: am 30.12.2026 die öffentliche Datei oder Schnittstelle abgerufen.

| Organisation | Land | Produkt und Zweck | Beleg | Android-Paket |
|---|---|---|---|---|
| National Information Technology Board (NITB) | Pakistan | [Beep Pakistan](https://play.google.com/store/apps/details?id=com.beeppk.app), Messenger für Regierungsangestellte | Selbst geprüft: [`beep.gov.pk/.well-known/matrix/server`](https://beep.gov.pk/.well-known/matrix/server) nennt `ms.beep.gov.pk:443`; [`/versions`](https://ms.beep.gov.pk/_matrix/client/versions) antwortet gültig bis v1.12. Die [Startseite](https://beep.gov.pk/) sagt „Your Beep homeserver is up and ready!“, offenbar eine umbenannte Synapse-Seite. Videodienst (LiveKit) in der Client-Datei | `com.beeppk.app`, 5.000+; iOS gleiche Kennung, Version 1.27.4 |
| Uzinfocom, laut Suchauszug staatlicher IT-Dienstleister | Usbekistan | [Uchar](https://play.google.com/store/apps/details?id=uz.uzinfocom.ucharmessenger), öffentlicher Messenger, früher „Efael“ | [Datenschutzerklärung](https://uchar.uz/en/privacy): „a decentralized messaging platform built on the Matrix protocol“. Laut [Code-Seite](https://git.oss.uzinfocom.uz/uchar) (Suchauszug) an örtliche Vorgaben angepasst. Selbst geprüft: `matrix.uchar.uz`, Synapse 1.167.1 | `uz.uzinfocom.ucharmessenger`, 1.000+ |
| Uzinfocom, eigene Domain | Usbekistan | zweiter Server neben Uchar, Zweck offen | Selbst geprüft: [well-known](https://uzinfocom.uz/.well-known/matrix/client) mit eigener Anmeldung und Videodienst; Server von hier nicht erreichbar | |
| Unitel Lao (Star Telecom) | Laos | LaoApp, Web-Version | Vertieft: [Konfiguration](https://chat.laoapp.la/config.json) im Format von Element Web, Marke „LaoApp“, Server `laoid.net`. Selbst geprüft: Synapse 1.155.1. Verschlüsselung ist laut [well-known](https://laoid.net/.well-known/matrix/client) nicht voreingestellt | `com.unitel.mocha.app`, 1 Mio.+ |
| Alibaba Cloud / Higress | China | HiClaw, inzwischen „AgentTeams“: KI-Agenten und Menschen arbeiten in Matrix-Räumen | [Hilfeseite](https://help.aliyun.com/zh/model-studio/hiclaw): „所有通信基于开放的 Matrix IM 协议“ (alle Kommunikation beruht auf Matrix). [README](https://github.com/alibaba/hiclaw): „Element IM Client + Tuwunel IM Server (both Matrix protocol-based)“ | keins; nutzt Element oder FluffyChat |
| deepin (Linux-Distribution) | China | Server der Gemeinschaft | Selbst geprüft: [well-known](https://deepin.org/.well-known/matrix/server), `matrix.getdeepin.org`, Synapse 1.167.1 | keins bekannt |
| Golden Owl Consulting | Vietnam (Ho-Chi-Minh-Stadt), Singapur | [Owla](https://play.google.com/store/apps/details?id=com.goldenowl.gochat), Team-Chat mit KI | [App Store](https://apps.apple.com/vn/app/owla/id6772884814): „a modern messenger built on the open Matrix protocol“ | `com.goldenowl.gochat`, 100+ |
| Präfekturuniversität Yamaguchi | Japan | Versuchsserver mit Element und Jitsi, an die Hochschulanmeldung angebunden | [Aufsatz, März 2025](https://ypir.lib.yamaguchi-u.ac.jp/yp/1881/files/168430): „本学で導入した Matrix は、学内の認証システムと連携をさせている“. Der Text nennt es ausdrücklich einen Versuch. `matrix.ypu.jp` antwortete uns nicht | |
| ULAKBİM (Teil von TÜBİTAK) | Türkei | Zweck offen | Bisher nur Verweis, jetzt bestätigt: DNS-Eintrag auf `matrix.ulakbim.gov.tr`; [`/versions`](https://matrix.ulakbim.gov.tr/_matrix/client/versions) antwortet gültig bis v1.17 | keins bekannt |
| Next Mesajlaşma | Türkei | Messenger | Schon bekannt. [Euronews](https://tr.euronews.com/2025/07/31/ovgu-elestiri-ve-tartismalar-10-soruda-next-sosyal-ve-next-mesajlasma) ergänzt: Die App schlug damals `matrix.org` als Standardserver vor | `im.next.app`, 10.000+ |

**Zu Beep:** Kein gefundener Pressebericht nennt Matrix; der Beleg stammt nur aus der eigenen Prüfung der Domain. Dass die App selbst diesen Server nutzt, ist sehr naheliegend, aber erst ein Scan zeigt es. Geplant war die Einführung bis [30. Juni 2026](https://www.arabnews.com/node/2626531/pakistan); ein Bericht spricht von rund [1.200 geschulten Beamten](https://www.techjuice.pk/govt-trains-1200-officers-yet-impact-of-digital-drive-remains-unclear/).

## Viettel: Nutzen Schwester-Apps dieselbe Basis?

**Belegt ist es nur für Laos.**

- **Mocha** (`com.viettel.mocha.app`, Viettel Media, 10 Mio.+): kein Hinweis auf Matrix. Die ähnliche Paket-ID der LaoApp beweist nichts über den heutigen Code.
- **Viettel Tammi** (`com.viettel.appviettel`, 10 Mio.+): neuer Messenger mit laut Viettel [20 Millionen Nutzern](https://www.sggp.org.vn/ung-dung-viettel-tammi-da-co-20-trieu-nguoi-dung-post878724.html) und teilweiser Ende-zu-Ende-Verschlüsselung. Das Protokoll wird nirgends genannt. In den 13 zuerst geladenen Skripten von [tammi.vn](https://tammi.vn/) steht nichts von Matrix; nachgeladene Teile wurden nicht geprüft.
- **uBond** (früher `com.unitel.laosappchat`, iOS `com.unitel.chat.laoapp`): Vorläufer oder Nebenprodukt der LaoApp, von deren Web-Konfiguration verlinkt. Bei Google Play nicht mehr abrufbar.
- **LaoOne** (`com.unitel.laoone`), **CamID** (`com.metfone.selfcare`, Kambodscha), **MyID** (`com.mytel.myid`, Myanmar): kein Hinweis in den Play-Seiten.
- Die geprüften Domains der Viettel-Töchter in Kambodscha, Myanmar, Osttimor, Burundi, Tansania, Mosambik, Peru, Haiti und Kamerun lieferten keinen Matrix-Eintrag.

## Verdachtsfälle

| Organisation | Land | Hinweis | Einschätzung |
|---|---|---|---|
| Staatlicher Technischer Dienst (`sts.kz`) | Kasachstan | DNS-Eintrag auf `matrix.sts.kz`, Port 443; Server nicht erreichbar | Mittel, neu |
| Einlagensicherung LPS (`lps.go.id`) | Indonesien | Unverändert: gültige Verweise auf `onetalk.lps.go.id`, Antwort 401. Kein Zusammenhang mit „OneTalk by TapTalk“ belegt | Stark, aber nicht öffentlich |
| Universität Teheran (`ut.ac.ir`) | Iran | DNS-Eintrag auf `chat.ut.ac.ir`; nicht erreichbar | Mittel |
| WanChat (万信) | China | Element-X-Ableger, in der [Matrix-Clientliste](https://matrix.org/ecosystem/clients/) als Beta geführt; [offener Code](https://github.com/lj92458/wanchat-android). Projekt ohne erkennbare Firma | Belegt als Matrix, aber keine Organisation |
| Wechaty | China | [Brücke zwischen WeChat und Matrix](https://matrix.org/ecosystem/bridges/wechat/); Docker-Abbild seit Jahren unverändert | Belegt, wohl eingeschlafen |

## Kein Beleg gefunden

- **Indien:** Sandes, der staatliche Messenger, nennt nirgends Matrix. Die Regierung [sperrte Element 2023](https://element.io/blog/india-bans-flagship-client-for-the-matrix-network).
- **Kasachstan:** Für den Messenger Aitu fand sich kein Hinweis.
- **Türkei:** ULAK.IM beschreibt andere Verschlüsselung (TreeKEM) und nennt Matrix nicht.
- **Südkorea, Taiwan, Hongkong, Malaysia, Singapur, Thailand, Philippinen, Kambodscha, Golfstaaten, Israel:** kein belegter Einsatz.
- **China, Behörden und Militär:** keine Firma gefunden, die Matrix für diesen Markt anbietet. Ein Konkurrent [bemängelt](https://www.cnblogs.com/xiaotianhulian/p/24020253) fehlende Anpassung an chinesische Prozessoren und Vorgaben; das ist Werbung in eigener Sache.
- **IoT und Spiele:** kein asiatisches Produkt. „Matrix IoT“ aus Riad trägt nur den Namen.

## Vorgehen und Zahlen

- **Domains:** 956 ausgewählte Domains in zwei Runden (621 und 337), also mehr als die geplanten 200 bis 400. Je Domain zwei DNS-Abfragen über dns.google und die beiden well-known-Dateien. Keine Portscans, keine Anmeldungen.
- **Treffer:** 8 Domains mit echtem Eintrag, davon 4 mit antwortendem Server (`beep.gov.pk`, `laoid.net`, `deepin.org`, `ulakbim.gov.tr`). `uchar.uz` kam als fünfter bestätigter Server von Hand dazu. Alle Treffer stammen aus der ersten Runde. Ein leerer Eintrag (`itri.org.tw`) zählt nicht.
- **Lücken:** 310 Domains antworteten gar nicht auf die well-known-Abfrage, darunter 19 von 37 unter `.cn`; 94 antworteten mindestens einmal mit 403. Für sie gilt nur das DNS-Ergebnis.

- **App Stores:** Apples Suche lehnte 27 von 31 Suchanfragen mit HTTP 403 ab. Die vier beantworteten ergaben nur drei Apps. Der App-Store-Teil ist damit **praktisch nicht erledigt**. Einzelne Produktseiten bei Apple und Google Play gingen.
- **Websuche:** rund 45 Anfragen, unter anderem auf Chinesisch, Vietnamesisch, Japanisch, Koreanisch, Indonesisch, Türkisch, Russisch, Hebräisch, Arabisch und Persisch. Thai, Laotisch, Khmer, Hindi und Kasachisch kamen nicht oder kaum vor.

## Grenzen

- Die Websuche läuft über einen US-Dienst und findet asiatische Seiten schlecht. „Nichts gefunden“ heißt nicht „gibt es nicht“.
- Viele Einrichtungen betreiben Matrix intern oder unter einer Unterdomain. Uchar fiel erst über die Support-Datei von Uzinfocom auf.
- Port 8448 ist von hier aus gesperrt. Server nur auf diesem Port erscheinen als unerreichbar.
- Einige Aussagen zu Uchar, Beep und Tammi stammen aus Suchauszügen, nicht aus der gelesenen Originalseite.
- Weggelassen wurden kleine private Server und eine App eines Einzelentwicklers.

## Zum Scannen, in dieser Reihenfolge

1. `com.beeppk.app` (Beep Pakistan)
2. `uz.uzinfocom.ucharmessenger` (Uchar); offener Code zum Abgleich vorhanden. Nicht verwechseln mit `uz.uzinfocom.uchar` von 2016
3. `com.goldenowl.gochat` (Owla)
4. `com.viettel.appviettel` (Tammi): nur Verdacht, aber größte Reichweite
5. `com.viettel.mocha.app`, danach `com.unitel.laoone`, `com.metfone.selfcare`, `com.mytel.myid`: klären, ob die LaoApp-Basis geteilt wird
6. `im.next.app` (Next)

Rohdaten und Skripte liegen nur vorübergehend in `/tmp/claude-0/s/461435542843/scratchpad/asia/`.
