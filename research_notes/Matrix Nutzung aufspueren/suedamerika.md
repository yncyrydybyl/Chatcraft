# Matrix in Brasilien und im übrigen Südamerika

Stand: 30. Dezember 2026. Schneller Durchlauf von etwa 15 Minuten, keine vollständige Erfassung.

**Ergebnis:** Zwei Apps lohnen den nächsten Blick:

1. **MSG GOV** (Brasilien) steht doch öffentlich bei Google Play: `br.gov.comunicacaosegura`. Die Matrix-Basis ist durch zwei Konferenzvorträge belegt. Ein Fachartikel beschreibt außerdem msgX, einen Post-Quanten-Ersatz für Olm und Megolm.
2. **Nexxo Chat** (Kolumbien) ist neu: `co.com.holo.nexxo`. Der Hersteller nennt Matrix ausdrücklich und bewirbt den Chat als Modul einer militärischen Führungssoftware.

Dazu kommen vier weitere bestätigte Server (UFRJ, Universidad de la República, Sutty, Derechos Digitales) und zwei Behörden mit Verweis, aber ohne bestätigten Server.

## Vorgehen und Zahlen

| Schritt | Umfang | Ergebnis |
|---|---|---|
| Websuche (Portugiesisch, Spanisch, Englisch) | 17 Suchanfragen | MSG GOV und msgX; kein weiterer Behördeneinsatz, keine Ausschreibung |
| iTunes Search API | 56 Anfragen (7 Länder, 8 Begriffe) | **Nur 11 beantwortet, 45 mit HTTP 403 abgelehnt**, nicht wiederholt. 8 Apps geliefert, 3 davon nennen Matrix, eine ist aus Südamerika |
| Google Play | 4 bekannte Paketnamen abgerufen | 3 vorhanden, 1 nicht (404) |
| DNS-SRV `_matrix-fed._tcp`, `_matrix._tcp` | 726 handverlesene Domains und Subdomains | alle Abfragen beantwortet |
| `/.well-known/matrix/server` und `client` | dieselben 726 | 459 antworteten per HTTPS, 267 waren von hier nicht erreichbar |
| Gegenprobe `/versions` und Föderationsversion | 7 Serveradressen | 8 Domains mit Treffer: 5 bestätigt, 3 nur Verweis (zwei davon bei mpba) |

## Belegte Funde

| Organisation | Land | Produkt | Beleg | Serversoftware | Paketname |
|---|---|---|---|---|---|
| **ABIN/CEPESC, Serpro, Universität UFC**; Store-Konto „Serviços e Informações do Brasil“ | Brasilien | **MSG GOV**, Messenger der Bundesverwaltung | „a Matrix-based messaging platform for the Brazilian federal government“ ([Vortrag](https://cfp.2026.matrix.org/matrix-conference-2026/talk/LNVNTW/)); Einzelheiten unten | nicht bekannt | [`br.gov.comunicacaosegura`](https://play.google.com/store/apps/details?id=br.gov.comunicacaosegura) (5.000+, Stand 04.03.2026); iOS gleiche Kennung, [Version 2.1.11](https://apps.apple.com/br/app/msg-gov/id6624295607) |
| **HOLO (Holo Technologies SAS)** | Kolumbien | **Nexxo Chat**, Teil von „NEXXO C2“ | „Basada en el protocolo abierto Matrix“ ([Google Play](https://play.google.com/store/apps/details?id=co.com.holo.nexxo)); Einzelheiten unten | Synapse 1.140.0 auf `chat.nexxo.chat` | `co.com.holo.nexxo` (10+, Stand 13.05.2026) |
| **Universidade Federal do Rio de Janeiro (UFRJ)** | Brasilien | Server `matrix.ufrj.br` | SRV-Eintrag von `ufrj.br`: `10 0 443 matrix.ufrj.br`; keine öffentliche Beschreibung gefunden | Synapse 1.167.0 | keiner |
| **Universidad de la República**, Domain `interior.edu.uy` | Uruguay | Server `truco.interior.edu.uy` | [well-known](https://interior.edu.uy/.well-known/matrix/server): `"m.server": "truco.interior.edu.uy:443"`, dazu SRV. Zuordnung zur Universität nach Domainwissen, nicht eigens belegt | Synapse 1.163.0 | keiner |
| **Sutty** (Webkollektiv) | Argentinien (Vorwissen) | Server `matrix.sutty.nl` | [well-known](https://sutty.nl/.well-known/matrix/server) | Zendrite v4.0.1 | keiner |
| **Derechos Digitales** (NGO für digitale Rechte) | Chile (Vorwissen) | Domain nutzt fremd benannten Server `synapse.piratea.me` | [well-known](https://derechosdigitales.org/.well-known/matrix/server): `"m.server": "synapse.piratea.me:443"` | Synapse 1.166.0 | keiner |

### MSG GOV

- **Wer baut:** Laut [Convergência Digital](https://convergenciadigital.com.br/governo/governo-cria-o-msg-gov-o-whatsapp-para-chamar-de-seu/) entwickelte ABIN die App mit UFC und Serpro. Die staatliche Verschlüsselung stammt von CEPESC, dem Forschungszentrum der ABIN. Technischer Koordinator ist laut [Vortragsseite](https://cfp.2026.matrix.org/matrix-conference-2026/talk/TZ8ZYX/) ein Professor der UFC.
- **Verteilung:** Öffentlich in beiden Stores; Links bei [Mobile Time](https://www.mobiletime.com.br/noticias/08/09/2026/app-mensageria-msg-gov/). iOS seit 18.12.2025. Zugang haben laut Presse vorerst nur Mitglieder des Geheimdienstverbunds Sisbin.
- **Funktionen laut Store:** Text, Medien, Sprach- und Videoanrufe, Standort, Gruppen, gov.br-Anbindung. Matrix wird in den Stores nicht genannt.
- **Betrieb:** auf der souveränen Cloud von Serpro ausgelegt, mit eigenem Modul zwischen gov.br-Anmeldung und Matrix-Konten (Vortrag).
- **Kryptografie:** Erweiterung der Bibliothek vodozemac, hybrid mit ML-KEM und einem staatlichen Verfahren (Vortrag).
- **msgX:** Der Artikel [„msgX: Rumo a Mensagens Pós-Quânticas Soberanas para Implantações Governamentais do Protocolo Matrix“](https://sol.sbc.org.br/index.php/sbseg/article/view/44327) (CEPESC und UFC, 01.09.2026) ersetzt die Olm-Sitzungsverteilung durch PQXDH und einen geänderten Double Ratchet; **msgGX** ist eine Anpassung von Megolm. Es gibt zwei Profile, msgX-Γ und msgX-Σ. Gemessen wurden 14.040 Läufe auf Android. Die Migration soll die Föderation nicht brechen.
- **Verbindung von msgX zu MSG GOV:** naheliegend, weil Autoren und Institute sich überschneiden (Paulo Rego und Rodrigo Pacheco hielten den Vortrag und stehen im Artikel). Der Artikel nennt MSG GOV nach der Auswertung aber nicht.
- **Nicht gefunden:** Serverdomain, eigene Event-Typen, Namen neuer Raum-Algorithmen, öffentlicher Code. Zehn naheliegende Namen (etwa `msg.gov.br`, `msggov.serpro.gov.br`) brachten keinen Matrix-Treffer.
- **Rechtlicher Hinweis:** Die [Portaria 4.628](https://www.in.gov.br/web/dou/-/portaria-gab/dg/abin/cc/pr-n-4.628-de-28-de-julho-de-2026-730266881) nennt die App „material de acesso restrito que requer procedimentos especiais adequados de controle“. Laut Suchauszug aus Tecnoblog ist die Weitergabe untersagt; in der Auswertung der Portaria fand sich das nicht. Vor dem Laden über Drittseiten wie APKPure sollte das bewusst entschieden werden.

**Korrektur:** In `ausschreibungen_jobs_vortraege.md` steht noch „Keine Play-Seite gefunden“ und „kein APK-Kandidat“. Die Play-Seite gibt es.

### Nexxo Chat

- Der App-Text nennt Ende-zu-Ende-Verschlüsselung und die „Posibilidad de integrarse con servidores Matrix propios o dedicados“.
- [nexxo.chat](https://nexxo.chat/) beschreibt „NEXXO C2, plataforma de mando y control para las Fuerzas Militares de Colombia“. NEXXO Chat trägt dort den Status **„Piloto“**: „Comunicaciones seguras con cifrado end-to-end y asistente de IA integrado“.
- Weitere Module sind RADAR (Lagebild), IRIS (Feld-App mit Position, Munition, Lage- und Evakuierungsmeldungen), Memora (Dokumente) und HOLO AI.
- **Offen:** Ob Lagedaten auch über Matrix laufen, ist nicht belegt. Ob das Militär die Software wirklich nutzt, sagt nur der Hersteller; unabhängige Belege fanden sich nicht. Die Unterseite zum Chat kam leer zurück.

## Verdachtsfälle

| Organisation | Hinweis | Was fehlt |
|---|---|---|
| **Staatsanwaltschaft der Provinz Buenos Aires** (`mpba.gov.ar`), Argentinien | well-known für Server und Client gültig, auch unter `chat.mpba.gov.ar`. Eintrag `io.element.e2ee` mit `secure_backup_setup_methods: ["passphrase"]` spricht für eine bewusst eingerichtete Element-Umgebung | Server antwortet mit 403, Port 8448 war von hier nicht erreichbar. Kein öffentlicher Text dazu gefunden |
| **AGETIC**, Digitalagentur Boliviens | SRV von `agetic.gob.bo`: `10 0 8448 matrix.agetic.gob.bo`; der Name löst auf eine IP-Adresse auf | Keine Antwort auf 443 und 8448. Kann stillgelegt oder nur intern sein |

## Kein Treffer für Südamerika

- **Owla** (`com.goldenowl.gochat`) und **Hamkar** (`im.hamkar.sbs`): nennen Matrix, tauchten in der Suche für Ecuador auf, Anbieter ohne erkennbaren Bezug zu Südamerika.
- **C-COM** (GalactikPerspective): portugiesischer Text mit Matrix-Nennung, aber aus dem [App Store für Mosambik](https://apps.apple.com/mz/app/c-com/id6478920906) und mit portugiesischer Website.
- **Banken, Telekomfirmen, Streitkräfte, Gerichte:** in der geprüften Liste kein Discovery-Treffer.
- **Peru, Ecuador, Paraguay, Venezuela:** kein Fund.

## Grenzen

- Ein fehlender Treffer beweist nichts: Nicht föderierte Server brauchen weder well-known noch SRV. MSG GOV selbst wäre so nicht aufgefallen.
- 267 von 726 Domains waren per HTTPS nicht erreichbar, teils wegen des Proxys dieser Umgebung, teils wegen Zertifikatsfehlern. Für sie zählt nur DNS. Die Liste stammt aus dem Gedächtnis, einzelne Domains können falsch oder veraltet sein.
- Die App-Store-Suche ist wegen der Ablehnungen kaum aussagekräftig. Google Play wurde nicht durchsucht, nur einzelne Seiten wurden abgerufen.
- Ausschreibungsportale (compras.gov.br, SECOP, ChileCompra, comprar.gob.ar) wurden nicht direkt durchsucht, nur über die Websuche.
- Vorträge, Presse, Portaria und msgX-Artikel wurden über ein Werkzeug gelesen, das Seiten zusammenfasst. Vor dem Zitieren am Original prüfen. Der direkte Abruf des msgX-PDFs per Skript brach ab, Tecnoblog lehnte mit 403 ab.
- Ein laufender Server sagt nichts über Nutzerzahl oder offiziellen Status.

## Nächste Schritte

1. `co.com.holo.nexxo` prüfen: eigene Event-Typen, Verbindung zu IRIS und zum KI-Assistenten.
2. Über `br.gov.comunicacaosegura` entscheiden; dort nach vodozemac, geänderten Algorithmusnamen und Serveradressen suchen.
3. Folien und Video der beiden MSG-GOV-Vorträge und das msgX-PDF im Original lesen.
