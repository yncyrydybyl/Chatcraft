# crates in Matrix and Element

Keeps a [crates](https://github.com/c-base/c-logistics) site and an encrypted Matrix room the same, in both directions. Members use the crates in Element, in ChatCraft or on the crates site.

```text
Element (widget) ─┐
                  ├─ encrypted Matrix room ── chatcraft-bridge ── crates_matrix (Django app) ── crates
ChatCraft ────────┘
```

crates itself is not changed. `crates_matrix` is an extra Django app without tables of its own; it needs two lines in the settings and one in the URLs. Tested with c-logistics commit `1d92344`.

## Only the widget, without crates

```sh
scripts/build-widget.sh        # creates target/widget, about 7 MB of static files
```

Put the folder on any web server with HTTPS, under its own name if possible. The server must not send `X-Frame-Options` for it. Then, in an **encrypted** room, as a moderator:

1. Send `/addwidget https://boxes.example.org/index.html#/?user=$matrix_user_id&theme=$org.matrix.msc2873.client_theme`
2. Room info → Extensions → pin it, then "Set layout for everyone".
3. Every member confirms the permissions once.

## With crates

1. In the crates site, add `integrations/django-crates` to the Python path and:

   ```python
   # settings
   INSTALLED_APPS += ['crates_matrix']
   CRATES_MATRIX_TOKEN = os.environ['CRATES_MATRIX_TOKEN']   # long and random
   CRATES_MATRIX_DOMAIN = 'c-base.org'     # @smile:c-base.org is the member smile
   CRATES_MATRIX_NEW_LOCATIONS = True      # False: only managers add places

   # urls, before those of crates
   path('matrix/', include('crates_matrix.urls')),
   ```

   Set `CRATES_MATRIX_DOMAIN` only if nicks on that Matrix server belong to the same people as in crates. Without it, changes carry the Matrix name but no member.

   crates can serve the widget too: copy `target/widget` to `crates_matrix/static/crates_matrix/widget` before `collectstatic`. Its address is then `/static/crates_matrix/widget/index.html`.

2. Create a Matrix account for the bridge, invite it to the encrypted room and make it a moderator.

3. Run the bridge, on any machine that reaches both:

   ```sh
   CRATES_URL=https://crates.example.org CRATES_TOKEN=... \
   MATRIX_HOMESERVER=https://matrix.example.org MATRIX_USER=crates MATRIX_PASSWORD=... \
   MATRIX_ROOM='!id:example.org' BRIDGE_FOLDER=/var/lib/chatcraft-bridge \
   cargo run --release -p chatcraft-bridge
   ```

   Keep `BRIDGE_FOLDER`: it holds the Matrix keys and what both sides agreed on last. The bridge needs an empty inventory in the room, or one it made itself: numbers already used on both sides would be taken for the same crate.

## What goes where

| | crates → Matrix | Matrix → crates |
|---|---|---|
| Name, note, tags, place | yes | yes, with a note in the crate's history |
| Items | yes | yes |
| Photos | yes | yes; deleting too |
| New crate | yes | yes, with the next free number |
| Deleted crate | yes | no, it comes back |
| "I have it" | no such field | only as a note in the history |
| Type, responsible members, "needs attention", reminders | no | no |

If both sides change the same field, crates wins. What crates refuses, such as an unknown tag, is taken back in Matrix and the reason is written into the room. If more than ten and over half of the crates disappear from crates at once, the bridge deletes nothing and says so.

## What to know first

- **Everyone in the room can read all crates and move them.** Moderators can change everything, whatever their rights in crates.
- **The bridge reads everything in the room,** and crates is not encrypted. End-to-end encryption protects against the Matrix servers, not against the machine with the bridge.
- **Whoever serves the widget could change its code** and read the inventory. Serve it from a machine you trust.
- **Element does not tell a widget whether an event was encrypted.** A dishonest Matrix server could therefore insert changes in Element. ChatCraft refuses those.
- **Element Web and Desktop only.** Element X has no widgets. Tested in Element Web 1.12.38 with Chromium.
- New members see the inventory only if the room lets them read its history.

## Tested

On this repository's test machine: a copy of crates with 500 crates, 10,000 items and 1,000 photos, two federated Synapse servers, Element Web with two members. The first transfer took about a minute. After that, a move in Element was in crates about a second later; changes in crates reach Matrix after 5 seconds at most.

Checked in this set-up: moving, taking, new crate, new photo, refused tag, refused deletion, renaming and deleting on the crates site, and changes while crates and the bridge were both off.

```sh
python manage.py test crates_matrix     # in crates, with the settings above
cargo test -p chatcraft-bridge
```
