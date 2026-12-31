# Bring!-Bridge für Matrix

Verbindet Matrix-Räume mit Einkaufslisten aus [Bring!](https://www.getbring.com). Du loggst dich mit
deinem eigenen Bring!-Konto ein, trittst einer Liste bei (auch per Einladung) und bedienst sie im Raum
mit Befehlen oder über ein Widget. Änderungen aus der Bring!-App erscheinen im Raum.

Fast alles kommt aus fertigen Projekten:

| Aufgabe | Projekt |
|---|---|
| Matrix-Bot, Befehle, E2EE, Datenbank, Webserver | [maubot](https://github.com/maubot/maubot) / mautrix-python |
| Bring!-API, Artikelübersetzung, MQTT-Push | [bring-api](https://github.com/miaucl/bring-api) (auch in Home Assistant) |
| Widget ↔ Matrix-Client, Login per OpenID | [matrix-widget-api](https://github.com/matrix-org/matrix-widget-api) 1.20.0 (`web/`, Apache-2.0) |

Neu sind nur das Plugin `bring_bridge/` und die Widget-Seite in `web/`.

## Einrichten

1. Matrix-Konto für den Bot anlegen und einmal einloggen. Aus der Antwort brauchst du `access_token` und
   `device_id`. Das Gerät danach nicht in einem anderen Client benutzen.

   ```sh
   curl -X POST https://matrix.example.org/_matrix/client/v3/login -d '{"type": "m.login.password",
     "identifier": {"type": "m.id.user", "user": "bring"}, "password": "…"}'
   ```

2. Konfigurieren und starten. Der Container läuft als UID 1000 und muss in `data/` schreiben dürfen.

   ```sh
   mkdir data && cp config.example.yaml data/config.yaml   # ausfüllen
   docker compose up -d --build
   ```

   Ohne Docker (Python 3.11 oder 3.12): `pip install -r requirements.txt`, dann
   `python -m maubot.standalone -c config.yaml`. Dabei `database` auf einen eigenen Pfad ändern.

3. `public_url` per Reverse-Proxy mit HTTPS auf Port 8080 legen. Das brauchen Widget und Login-Seite; die
   Befehle gehen auch ohne.

Wer schon einen maubot-Server hat: `mbc build` und das Plugin hochladen. `bring-api==1.2.0` muss dort
installiert sein.

## Benutzen

1. Bot in einen **Direktchat** einladen und `!bring login` schreiben. Du bekommst einen Link zur Login-Seite.
   Ohne öffentliche URL geht auch `!bring login <E-Mail> <Passwort>`; lösch die Nachricht danach.
   Wer sich bei Bring! mit Google oder Apple anmeldet, muss dort zuerst ein Passwort setzen.
2. Bot in den gewünschten Raum einladen und die Liste verknüpfen: `!bring join <Name|Nummer|Einladungslink>`.
   `!bring lists` zeigt deine Listen und offene Einladungen.
3. Loslegen:

| Befehl | Wirkung |
|---|---|
| `!bring` | Liste anzeigen |
| `!bring add Milch (2 l), Brot` | hinzufügen, Menge in Klammern |
| `!bring done Milch` / `!bring rm Milch` | abhaken / löschen |
| `!bring notify los\|fertig\|dringend [Artikel]` | Push an die anderen Mitglieder der Liste |
| `!bring widget` | Widget in den Raum legen (Bot braucht Moderationsrechte) |
| `!bring leave` / `!bring logout` | Raum lösen / Konto trennen |

`!einkauf` funktioniert genauso. Clients ohne Widgets, auch ChatCraft, nutzen die Befehle.

## Wer darf was

- **Alle im Raum** können die verknüpfte Liste sehen und ändern. Wer selbst Mitglied der Liste und
  eingeloggt ist, handelt mit dem eigenen Konto, alle anderen mit dem Konto der Person, die verknüpft hat.
- Lösen oder umhängen dürfen nur diese Person und die Moderation. Verlässt sie den Raum, endet die Verknüpfung.
- Das Passwort wird nicht gespeichert, aber ein Refresh-Token, unverschlüsselt in der Datenbank. `data/` ist
  also so vertraulich wie das Konto.
- Das Widget prüft Nutzer per Matrix-OpenID und Raummitgliedschaft. Fremde Homeserver müssen unter
  `openid_servers` eingetragen sein.

## Bring!-API: Beitritt per Einladung

Bring! hat keine offizielle API, sie kann sich also jederzeit ändern. `bring-api` deckt alles ab bis auf
Einladungen. Die stehen in `bring_bridge/client.py` und stammen aus der Web-App (`main.bundle.js`,
Dezember 2026) und der Android-App (`RetrofitBringInvitationService`, APK 3.18.5 von 2018, mit jadx dekompiliert;
eine neuere war nicht automatisch ladbar). Basis ist `https://api.getbring.com/rest/`:

| Aufruf | Zweck |
|---|---|
| `GET v2/bringusers/{userUuid}/invitations?status=pending` | offene Einladungen: `{invitations: [{uuid, bringListUuid, listName, userName, fromEmail, toEmail, state}]}` |
| `GET v2/bringinvitations/{uuid}` | eine Einladung |
| `PUT v2/bringinvitations/{uuid}` | Formular `state=ACCEPTED\|DECLINED`, `email=<eigene Adresse>` |

Einladungslinks enthalten die UUID: `https://web.getbring.com/invitations/{uuid}`. Kurzlinks ohne UUID
erst im Browser öffnen und die Zieladresse kopieren.

## Tests

```sh
pip install -r requirements-dev.txt && python -m pytest tests
```

Sie laufen gegen einen nachgebauten Bring!-Server (`tests/fake_bring.py`), nicht gegen den echten.

Lizenz: AGPL-3.0-or-later, wie maubot.
