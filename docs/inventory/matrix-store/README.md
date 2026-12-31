# Inventory stored only in encrypted Matrix rooms

No Django and no separate database. The room holds the data, each client searches locally.

## How it works

1. **A change is a small encrypted event.** "Crate 0012, place = Truck 1", with device, running number and time.
2. **A snapshot is an encrypted file, not a set of events.** It is uploaded like any encrypted attachment, so the 64 KB event limit does not apply. The key travels inside an encrypted event.
3. **One state event points to the newest snapshot.** State is readable by the server, so it contains only an event ID.
4. **Opening the inventory:** follow the pointer, download and decrypt the snapshot, apply the changes since then, build the index in memory. ChatCraft can keep the result in an encrypted local database.
5. **Search never leaves the device.**

One room per storage area. Photos are separate encrypted attachments, loaded only when viewed.

## Rules that keep it correct

- Every field keeps the time of its last change; the later change wins. Order of arrival and duplicates do not matter, so any homeserver may deliver late and phones may work offline.
- Running numbers per device reveal missing changes. The client then asks the room again.
- A snapshot records which changes it contains, so late ones are still applied.
- A keeper's client writes a new snapshot after about 500 changes, after a member joins, and after a member leaves. New members need this because they cannot normally decrypt older events. (Matrix 1.19 adds history sharing on invite; client support was not verified.)

## QR labels

`https://<app>/#/<room>/<crate>`: the part after `#` is not sent to the web server. The page must be a Matrix client itself, so members log in once per device. Others see only "belongs to ...".

## Measured

`node --test store.test.mjs` and `node bench.mjs`. Synthetic data, Node on a cloud machine, median of 7 runs. Phones will be slower. Network and Megolm are not included.

| Crates | Items | Snapshot | Decrypt and load | Build index | Search |
|---|---|---|---|---|---|
| 500 | 5,000 | 121 KB | 6 ms | 5 ms | 0.3 ms |
| 5,000 | 50,000 | 1.2 MB | 70 ms | 62 ms | 1.4 ms |
| 20,000 | 200,000 | 4.9 MB | 859 ms | 305 ms | 5.7 ms |

## What it cannot do

- **The server cannot enforce roles.** It sees only "encrypted event". Clients must ignore changes the sender was not allowed to make. The test covers the rule itself; which power level counts when roles have since changed is still open.
- **A snapshot has to be trusted.** Accept it only from keepers. Members who hold the full log can recompute and compare.
- **Unencrypted events are ignored,** because the server could insert them under anyone's name.
- **No secrets inside a room.** Private boxes need their own room.
- **Removed members keep what they already downloaded.**
- **The server still sees** who is in the room, who writes and when.
- **Losing all keys loses the inventory.** Key backup is required, and a regular export is wise.
- **Someone's clock may be wrong.** A new change always gets a later time than the one it replaces, so it still wins.
- **Homeservers may delete old media,** so snapshots must be renewed even without changes.
- **A bot needs its own device and keys,** and then sees everything in the room. It is optional.

## Status

ChatCraft has it, with a screen: press 📦 in a channel, or type `/inventory hdmi` or `/move 00A3 Hall 3`. The code is in `chatcraft-core::inventory` (data and search), `chatcraft-matrix::inventory` (room, snapshots, photos) and `chatcraft-app::ui::inventory` (screen). `chatcraft --demo --inventory` shows 500 sample crates without a server.

`cargo run -p chatcraft-matrix --example inventory_e2e` tests it between two people on real homeservers. It passed on two federated Synapse servers with 500 crates and 1,000 photos: starting, import, someone joining later, a second device that was never verified, moving, 40 simultaneous moves of one crate, restart, and that members without rights cannot rename.

Where ChatCraft differs from the design above:

- A snapshot names the newest event it contains, and readers go back to that event. Changes sent while a snapshot is written are therefore not lost.
- A new snapshot is written after 300 events, after someone joins, or when a device asks because it has no key. This needs a keeper whose app has the inventory open, or who opens it later. Nothing is rewritten when a member leaves; they keep what they had.
- Unsent changes are kept on the device and sent when the inventory is next opened or the connection returns.
- Loading asks for the snapshot and the newest changes at the same time.
- The snapshot is not cached, so opening an inventory needs a connection.

- Changes and snapshots refer to the event that created the room. An Element widget cannot read a room's older history, but it can ask for everything that refers to an event.

The same screen runs in Element as a widget (`chatcraft-widget`), and `chatcraft-bridge` links a room to a crates site. Both use the format above, so all of them share one inventory. See [integrations/django-crates](../../../integrations/django-crates/README.md).

Not built: scanning and printing QR labels, sharing outside the channel, export, recovery when every device lost its keys.

## Data structure

```text
Inventory   crate number  -> Crate          "0001"
Crate       part          -> Record         "" is the crate, "07" an item or photo
Record      a few fields  -> value, time, author
```

An item or photo is named after its crate ("0001.07"), so no field links them. Crates are shared between copies and only the one that changes is copied and indexed again. A snapshot names each author once and writes fields as numbers.

`cargo run --release -p chatcraft-core --example inventory_speed [crates]` times this without network or encryption. Each crate has 20 items and 2 photos. "Before" is one flat map of records with the index rebuilt after each change.

| | 500 crates, before | now | 5,000 crates, before | now |
|---|---|---|---|---|
| Take in one change | 29.6 ms | 0.08 ms | 325 ms | 1.2 ms |
| Merge two copies | 17 ms | 0.06 ms | 255 ms | 0.8 ms |
| Load | 19 ms | 7 ms | 198 ms | 92 ms |
| Build the whole index | 12 ms | 3 ms | 163 ms | 40 ms |
| Search | 0.02 ms | 0.02 ms | 0.3 ms | 0.4 ms |

Search reads all text. A word index would not be noticeable at this size, and would have to be kept up to date. By extrapolation, 100,000 crates would take about 10 ms.

Not changed: snapshots of the first version (before this structure) are refused with a message; there is no conversion, because it was never released.
