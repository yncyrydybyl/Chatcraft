//! Carries a [`chatcraft_core::inventory::Inventory`] through an encrypted room.
//!
//! Changes are encrypted events. A snapshot is an encrypted file whose key is
//! in an encrypted event. A state event, readable by the server, holds nothing
//! but the id of the newest snapshot event.

use std::{
    collections::HashMap,
    io::{Cursor, Read, Write},
    path::{Component, Path},
    sync::{
        Arc, Weak,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, bail, ensure};
use chatcraft_core::{
    inventory::{Change, Inventory, InventoryState, KEEPER, Op},
    protocol::{Emitter, Event},
};
use fast_image_resize::{FilterType, ResizeAlg, ResizeOptions, Resizer};
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use futures_util::{StreamExt, TryStreamExt, future::BoxFuture, stream};
use image::{DynamicImage, ImageDecoder, ImageReader, codecs::jpeg::JpegEncoder};
use matrix_sdk::{
    Room,
    media::{MediaFormat, MediaRequestParameters},
    room::MessagesOptions,
    ruma::{
        EventId, OwnedEventId, OwnedTransactionId, UInt, UserId,
        api::{client::state::get_state_event_for_key::v3::Request as GetState, error::ErrorKind},
        events::room::{EncryptedFile, MediaSource, power_levels::UserPowerLevel},
    },
};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::Mutex;

use crate::ENCRYPTED_MEDIA_PREFIX;

const OP: &str = "org.chatcraft.inventory.op";
const SNAPSHOT: &str = "org.chatcraft.inventory.snapshot";
const LATEST: &str = "org.chatcraft.inventory.latest";
/// Sent by a device without the key: "please write a snapshot I can read".
const NEED: &str = "org.chatcraft.inventory.need";
/// Refuse to unpack more than this, whatever the file claims.
const MAX_UNPACKED: u64 = 512 * 1024 * 1024;
/// Write a new snapshot after this many events, so opening stays quick.
const SNAPSHOT_AFTER: usize = 300;

/// Send one change. Sending it again has no further effect.
pub async fn send_op(room: &Room, op: &Op) -> Result<()> {
    ensure_encrypted(room).await?;
    let txn = OwnedTransactionId::from(format!("inventory-{}-{}", op.dev, op.seq));
    room.send_raw(OP, serde_json::to_value(op)?).with_transaction_id(&txn).await?;
    Ok(())
}

/// Encrypt and upload a file such as a photo. The returned value contains the
/// key, so it may only be stored in encrypted places.
pub async fn upload(room: &Room, data: &[u8]) -> Result<EncryptedFile> {
    Ok(room.client().upload_encrypted_file(&mut Cursor::new(data)).await?)
}

pub async fn download(room: &Room, file: EncryptedFile) -> Result<Vec<u8>> {
    let request = MediaRequestParameters { source: MediaSource::Encrypted(Box::new(file)), format: MediaFormat::File };
    Ok(room.client().media().get_media_content(&request, true).await?)
}

/// Upload the whole inventory and point the room to it. Returns the file size.
///
/// `since` is the newest event already contained in `inventory`. Readers go
/// back that far, so a change sent while this runs is not lost.
pub async fn publish(room: &Room, inventory: &Inventory, since: Option<&EventId>) -> Result<usize> {
    ensure_encrypted(room).await?;
    let mut gz = GzEncoder::new(Vec::new(), Compression::fast());
    gz.write_all(&serde_json::to_vec(inventory)?)?;
    let bytes = gz.finish()?;
    let file = upload(room, &bytes).await?;
    let sent = room.send_raw(SNAPSHOT, json!({ "file": file, "since": since })).await?;
    room.send_state_event_raw(LATEST, "", json!({ "event_id": sent.response.event_id })).await?;
    Ok(bytes.len())
}

/// The inventory as found in a room.
pub struct Opened {
    pub inventory: Inventory,
    /// To pass to [`publish`].
    pub since: OwnedEventId,
    /// Events that could not be decrypted. Some may have been changes.
    pub unreadable: usize,
    /// Someone joined or asked for one since the snapshot, or a lot happened.
    pub stale: bool,
}

/// The snapshot is encrypted for other devices only.
#[derive(Debug)]
pub struct NoKey;

impl std::fmt::Display for NoKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("This device cannot read the inventory yet. It opens by itself once someone who manages the crates is online.")
    }
}

impl std::error::Error for NoKey {}

/// Load the newest snapshot and every change after it. `None` if the room has
/// no inventory.
pub async fn open(room: &Room) -> Result<Option<Opened>> {
    let request = GetState::new(room.room_id().to_owned(), LATEST.into(), String::new());
    let pointer = match room.client().send(request).await {
        Err(e) if matches!(e.client_api_error_kind(), Some(ErrorKind::NotFound)) => return Ok(None),
        r => r?,
    };
    let pointer: Value = serde_json::from_str(pointer.into_content().json().get())?;
    let snapshot: OwnedEventId = pointer["event_id"].as_str().context("bad snapshot pointer")?.try_into()?;

    let page = |from| {
        let mut options = MessagesOptions::backward();
        options.from = from;
        options.limit = UInt::from(100u32);
        room.messages(options)
    };
    // Both are always needed, so ask for them at the same time.
    let (event, mut page_now) = tokio::try_join!(room.event(&snapshot, None), page(None))?;
    // The server could insert unencrypted events under anyone's name.
    ensure!(event.encryption_info().is_some(), NoKey);
    let event: Value = event.raw().deserialize_as_unchecked()?;
    if event["type"] != SNAPSHOT {
        bail!("the snapshot pointer leads to something else");
    }
    let sender = event["sender"].as_str().unwrap_or_default();
    ensure!(level(room, sender).await? >= KEEPER, "snapshot by {sender}, who may not manage the crates");
    let back_to: OwnedEventId = match event["content"]["since"].as_str() {
        Some(since) => since.try_into()?,
        None => snapshot.clone(),
    };
    let packed = download(room, serde_json::from_value(event["content"]["file"].clone())?).await?;
    let mut plain = Vec::new();
    GzDecoder::new(&packed[..]).take(MAX_UNPACKED).read_to_end(&mut plain)?;
    let mut inventory: Inventory = serde_json::from_slice(&plain)?;

    let me = room.own_user_id().as_str();
    let mut newest = None;
    let (mut events, mut unreadable, mut joined, mut before_snapshot) = (0, 0, false, false);
    'pages: loop {
        for event in &page_now.chunk {
            let id = event.event_id();
            if newest.is_none() {
                newest = id.map(ToOwned::to_owned);
            }
            before_snapshot |= id == Some(&*snapshot);
            if id == Some(&*back_to) {
                break 'pages;
            }
            let encrypted = event.encryption_info().is_some();
            let event: Value = event.raw().deserialize_as_unchecked()?;
            if !before_snapshot {
                events += 1;
                joined |= event["type"] == NEED || is_join(&event) && event["sender"] != me;
            }
            if event["type"] == "m.room.encrypted" && event["unsigned"]["redacted_because"].is_null() {
                unreadable += 1;
            }
            if event["type"] == OP && encrypted {
                apply(room, &mut inventory, &event).await?;
            }
        }
        let Some(from) = page_now.end else {
            // The rest of the history is not visible to this user.
            unreadable += 1;
            break;
        };
        page_now = page(Some(from)).await?;
    }
    // A reader of the next snapshot must still see what was unreadable here.
    let since = newest.filter(|_| unreadable == 0).unwrap_or(back_to);
    Ok(Some(Opened { inventory, since, unreadable, stale: joined || events > SNAPSHOT_AFTER }))
}

fn is_join(event: &Value) -> bool {
    event["type"] == "m.room.member"
        && event["content"]["membership"] == "join"
        && event["unsigned"]["prev_content"]["membership"] != "join"
}

async fn apply(room: &Room, inventory: &mut Inventory, event: &Value) -> Result<bool> {
    // A broken change must not make the inventory unreadable.
    let Ok(op) = serde_json::from_value::<Op>(event["content"].clone()) else { return Ok(false) };
    let sender = event["sender"].as_str().unwrap_or_default();
    Ok(inventory.apply(sender, level(room, sender).await?, &op))
}

async fn level(room: &Room, user: &str) -> Result<i64> {
    Ok(match room.get_user_power_level(&UserId::parse(user)?).await? {
        UserPowerLevel::Int(n) => n.into(),
        _ => i64::MAX,
    })
}

async fn ensure_encrypted(room: &Room) -> Result<()> {
    ensure!(room.latest_encryption_state().await?.is_encrypted(), "refusing to write inventory to an unencrypted room");
    Ok(())
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

// ------------------------------------------------------------------ session

/// Inventories opened by the signed-in user, kept up to date.
pub(crate) struct Inventories {
    me: Weak<Self>,
    emit: Emitter,
    rooms: Mutex<HashMap<String, Arc<Entry>>>,
    closed: AtomicBool,
}

#[derive(Default)]
struct Entry {
    live: Mutex<Option<Live>>,
    /// An update to the UI is already planned.
    dirty: AtomicBool,
    /// A reload is already planned.
    reload: AtomicBool,
    /// This device already asked for a snapshot it can read.
    asked: AtomicBool,
}

struct Live {
    inventory: Arc<Inventory>,
    since: OwnedEventId,
    seq: u64,
    /// Own changes the server has not confirmed. Also kept on disk.
    outbox: Vec<Op>,
    unreadable: usize,
    keeper: bool,
}

impl Live {
    /// Apply own changes and queue them for sending.
    fn change(&mut self, room: &Room, changes: Vec<Change>) {
        let (user, dev) = me(room);
        let level = if self.keeper { KEEPER } else { 0 };
        for change in changes {
            self.seq += 1;
            let at = self.inventory.time_for(&change, now_ms());
            let op = Op { dev: dev.clone(), seq: self.seq, at, id: change.id, set: change.set };
            Arc::make_mut(&mut self.inventory).apply(&user, level, &op);
            self.outbox.push(op);
        }
    }
}

fn me(room: &Room) -> (String, String) {
    let device = room.client().device_id().map(|d| d.to_string()).unwrap_or_default();
    (room.own_user_id().to_string(), device)
}

fn outbox_key(room: &Room) -> Vec<u8> {
    format!("chatcraft.inventory.outbox.{}", room.room_id()).into_bytes()
}

async fn save_outbox(room: &Room, ops: &[Op]) -> Result<()> {
    room.client().state_store().set_custom_value(&outbox_key(room), serde_json::to_vec(ops)?).await?;
    Ok(())
}

async fn saved_outbox(room: &Room) -> Vec<Op> {
    let saved = room.client().state_store().get_custom_value(&outbox_key(room)).await.ok().flatten();
    saved.and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

impl Inventories {
    pub fn new(emit: Emitter) -> Arc<Self> {
        Arc::new_cyclic(|me| Self { me: me.clone(), emit, rooms: Mutex::default(), closed: AtomicBool::new(false) })
    }

    /// Say nothing more: another account is about to take over.
    pub fn close(&self) {
        self.closed.store(true, Ordering::Relaxed);
    }

    fn send(&self, event: Event) {
        if !self.closed.load(Ordering::Relaxed) {
            self.emit.emit(event);
        }
    }

    fn show(&self, room: &Room, live: &Live) {
        let warning = match (live.outbox.len(), live.unreadable) {
            (0, 0) => None,
            (0, n) => Some(format!("{n} events could not be read on this device. Some changes may be missing.")),
            (n, _) => Some(format!("{n} of your changes are not sent yet. They are kept on this device.")),
        };
        let state = InventoryState::Ready { inventory: live.inventory.clone(), keeper: live.keeper, warning };
        self.send(Event::Inventory { channel: room.room_id().to_string(), state });
    }

    fn busy(&self, room: &Room, what: Option<String>) {
        self.send(Event::InventoryBusy { channel: room.room_id().to_string(), what });
    }

    async fn entry(&self, room: &Room) -> Arc<Entry> {
        self.rooms.lock().await.entry(room.room_id().to_string()).or_default().clone()
    }

    // A plain future type, because loading can plan another loading.
    pub fn load<'a>(&'a self, room: &'a Room) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            let entry = self.entry(room).await;
            let mut live = entry.live.lock().await;
            let result = self.load_locked(room, &mut live).await;
            if let Err(e) = &result
                && live.is_none()
            {
                let state = InventoryState::Failed(format!("{e:#}"));
                self.send(Event::Inventory { channel: room.room_id().to_string(), state });
                if e.is::<NoKey>() && !entry.asked.swap(true, Ordering::Relaxed) {
                    room.send_raw(NEED, json!({})).await?;
                }
                return Ok(());
            }
            result
        })
    }

    /// Read the room again, keeping what only this device knows.
    async fn load_locked(&self, room: &Room, live: &mut Option<Live>) -> Result<()> {
        let (user, dev) = me(room);
        let my_level = level(room, &user).await?;
        let Some(opened) = open(room).await? else {
            let state = InventoryState::Missing { can_create: my_level >= KEEPER };
            self.send(Event::Inventory { channel: room.room_id().to_string(), state });
            return Ok(());
        };
        let Opened { mut inventory, since, unreadable, stale } = opened;
        let outbox = match live.as_ref() {
            Some(old) => old.outbox.clone(),
            None => saved_outbox(room).await,
        };
        let mut lost = false;
        if let Some(old) = live.as_ref() {
            // Two people may have written a snapshot at the same moment, each
            // without the other's import. Put them together again.
            let found = inventory.clone();
            inventory.merge(&old.inventory);
            // Changes still to be sent are no loss.
            lost = outbox.is_empty() && inventory != found;
        }
        for op in &outbox {
            inventory.apply(&user, my_level, op);
        }
        let known = inventory.last_seq(&user, &dev).max(live.as_ref().map_or(0, |l| l.seq));
        let new = live.insert(Live { inventory: Arc::new(inventory), since, seq: known, outbox, unreadable, keeper: my_level >= KEEPER });
        self.show(room, new);
        if !new.outbox.is_empty() {
            self.flush(room, live).await?;
        } else if new.keeper && (stale || lost) {
            publish(room, &new.inventory, Some(&new.since)).await?;
        }
        Ok(())
    }

    /// Send own changes in order. What fails stays queued.
    async fn flush(&self, room: &Room, slot: &mut Option<Live>) -> Result<()> {
        let Some(live) = slot else { return Ok(()) };
        save_outbox(room, &live.outbox).await?;
        while let Some(op) = live.outbox.first() {
            let sent = send_op(room, op).await;
            if let Err(e) = sent {
                let refused = e
                    .downcast_ref::<matrix_sdk::Error>()
                    .is_some_and(|e| matches!(e.client_api_error_kind(), Some(ErrorKind::Forbidden)));
                if refused {
                    // Trying again cannot help. Go back to what the room says.
                    save_outbox(room, &[]).await?;
                    *slot = None;
                    self.reload_soon(room, 0).await;
                    bail!("you may not change this inventory");
                }
                self.show(room, live);
                return Err(e.context("the change is kept and sent later"));
            }
            live.outbox.remove(0);
        }
        save_outbox(room, &live.outbox).await?;
        self.show(room, live);
        Ok(())
    }

    pub async fn change(&self, room: &Room, changes: Vec<Change>) -> Result<()> {
        let entry = self.entry(room).await;
        let mut slot = entry.live.lock().await;
        if slot.is_none() {
            self.load_locked(room, &mut slot).await?;
        }
        let live = slot.as_mut().context("this channel has no inventory yet")?;
        live.change(room, changes);
        self.show(room, live);
        self.flush(room, &mut slot).await
    }

    pub async fn create(&self, room: &Room) -> Result<()> {
        ensure!(level(room, room.own_user_id().as_str()).await? >= KEEPER, "only moderators can start an inventory");
        if !room.latest_encryption_state().await?.is_encrypted() {
            room.enable_encryption().await?;
            crate::learn_encryption(room).await;
        }
        if open(room).await?.is_none() {
            publish(room, &Inventory::default(), None).await?;
        }
        self.load(room).await
    }

    pub async fn add_photo(&self, room: &Room, crate_id: &str, path: &str) -> Result<()> {
        self.busy(room, Some("Adding the photo…".into()));
        let result = async {
            let (photo, thumb) = upload_picture(room, Path::new(path)).await?;
            let set: [(&str, &str); _] = [("photo", &photo), ("thumb", &thumb)];
            let id = format!("{crate_id}.p{:x}", now_ms());
            self.change(room, vec![Change::new(id, &set)]).await
        }
        .await;
        self.busy(room, None);
        result
    }

    pub async fn import(&self, room: &Room, path: &str) -> Result<()> {
        self.busy(room, Some("Reading the file…".into()));
        let result = self.import_inner(room, Path::new(path)).await;
        self.busy(room, None);
        self.send(Event::Notice(result?));
        Ok(())
    }

    async fn import_inner(&self, room: &Room, path: &Path) -> Result<String> {
        let crates: Vec<ImportCrate> = serde_json::from_slice(&tokio::fs::read(path).await.with_context(|| format!("reading {}", path.display()))?)
            .context("this is not a list of crates")?;
        let entry = self.entry(room).await;
        self.load(room).await?;
        let have = entry.live.lock().await.as_ref().context("this channel has no inventory yet")?.inventory.clone();
        let total = crates.len();
        let crates: Vec<_> = crates.into_iter().filter(|c| !c.code.is_empty() && !c.code.contains('.') && !have.knows(&c.code)).collect();

        let folder = path.parent().unwrap_or(Path::new("."));
        let mut done = 0;
        let mut photos = HashMap::new();
        let jobs: Vec<_> = crates
            .iter()
            .map(|c| (room.clone(), folder.to_owned(), c.code.clone(), c.photos.clone()))
            .collect();
        let mut uploads = stream::iter(jobs)
            .map(|(room, folder, code, names)| async move {
                let mut out = Vec::new();
                for name in names {
                    let inside = Path::new(&name).components().all(|p| matches!(p, Component::Normal(_)));
                    ensure!(inside, "photo {name} is outside the folder");
                    out.push(upload_picture(&room, &folder.join(name)).await?);
                }
                anyhow::Ok((code, out))
            })
            .buffer_unordered(4);
        while let Some((code, urls)) = uploads.try_next().await? {
            photos.insert(code, urls);
            done += 1;
            if done % 5 == 0 {
                self.busy(room, Some(format!("Importing: {done} of {} crates", crates.len())));
            }
        }
        drop(uploads);

        let mut changes = Vec::new();
        for c in &crates {
            let tags = c.tags.join("\n");
            changes.push(Change::new(&c.code, &[("name", &c.name), ("note", &c.description), ("place", &c.place), ("tags", &tags)]));
            for (n, i) in c.items.iter().enumerate() {
                let set: [(&str, &str); _] = [("name", &i.name), ("qty", &i.quantity.to_string()), ("note", &i.note)];
                changes.push(Change::new(format!("{}.{n:02}", c.code), &set));
            }
            for (n, (photo, thumb)) in photos.remove(&c.code).unwrap_or_default().iter().enumerate() {
                changes.push(Change::new(format!("{}.p{n}", c.code), &[("photo", photo), ("thumb", thumb)]));
            }
        }

        // Thousands of changes travel as one snapshot instead of one by one.
        let mut slot = entry.live.lock().await;
        self.load_locked(room, &mut slot).await?;
        let live = slot.as_mut().context("this channel has no inventory yet")?;
        ensure!(live.keeper, "only moderators can import crates");
        ensure!(live.outbox.is_empty(), "send your earlier changes first");
        let before = live.inventory.clone();
        live.change(room, changes);
        live.outbox.clear();
        if let Err(e) = publish(room, &live.inventory, Some(&live.since)).await {
            live.inventory = before;
            return Err(e);
        }
        self.show(room, live);
        Ok(format!("Imported {} crates, {} were already there", crates.len(), total - crates.len()))
    }

    /// Look at a live event. Cheap for rooms whose inventory is not open.
    pub async fn receive(self: &Arc<Self>, room: &Room, event: &Value, encrypted: bool) {
        let Some(entry) = self.rooms.lock().await.get(room.room_id().as_str()).cloned() else { return };
        match event["type"].as_str().unwrap_or_default() {
            OP if encrypted => {
                let (this, room, event) = (self.clone(), room.clone(), event.clone());
                // Not in the sync loop: loading may hold the lock for a while.
                tokio::spawn(async move {
                    if let Some(live) = entry.live.lock().await.as_mut()
                        && let Ok(true) = apply(&room, Arc::make_mut(&mut live.inventory), &event).await
                        && !entry.dirty.swap(true, Ordering::Relaxed)
                    {
                        this.show_soon(room, entry.clone());
                    }
                });
            }
            LATEST | "m.room.power_levels" => self.reload_soon(room, 100).await,
            // The key may arrive a little later.
            "m.room.encrypted" => self.reload_soon(room, 3000).await,
            kind if kind == NEED || is_join(event) => {
                // The new member or device needs a snapshot they can read. Wait a
                // different time on each device, so that one of them does it.
                let (user, dev) = me(room);
                let wait = user.bytes().chain(dev.bytes()).fold(7u64, |h, b| h.wrapping_mul(31).wrapping_add(b.into())) % 3000;
                self.reload_soon(room, 1000 + wait).await;
            }
            _ => {}
        }
    }

    /// Show a burst of changes in one go.
    fn show_soon(self: Arc<Self>, room: Room, entry: Arc<Entry>) {
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(40)).await;
            entry.dirty.store(false, Ordering::Relaxed);
            if let Some(live) = entry.live.lock().await.as_ref() {
                self.show(&room, live);
            }
        });
    }

    /// Read the room again in the background, once per burst of reasons.
    async fn reload_soon(&self, room: &Room, wait_ms: u64) {
        let entry = self.entry(room).await;
        if entry.reload.swap(true, Ordering::Relaxed) {
            return;
        }
        let (Some(this), room) = (self.me.upgrade(), room.clone()) else { return };
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(wait_ms)).await;
            entry.reload.store(false, Ordering::Relaxed);
            if !this.closed.load(Ordering::Relaxed)
                && let Err(e) = this.load(&room).await
            {
                tracing::warn!("reloading the inventory: {e:#}");
            }
        });
    }

    /// After a gap in the sync: changes may have been missed or not sent.
    pub async fn resume(&self, room: &Room) {
        if self.rooms.lock().await.contains_key(room.room_id().as_str()) {
            self.reload_soon(room, 0).await;
        }
    }
}

// ------------------------------------------------------------------- import

#[derive(Deserialize)]
#[serde(default)]
struct ImportItem {
    name: String,
    quantity: u64,
    note: String,
}

impl Default for ImportItem {
    fn default() -> Self {
        Self { name: String::new(), quantity: 1, note: String::new() }
    }
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct ImportCrate {
    code: String,
    name: String,
    description: String,
    place: String,
    tags: Vec<String>,
    items: Vec<ImportItem>,
    /// File names next to the JSON file.
    photos: Vec<String>,
}

/// Shrink, encrypt and upload a picture. Returns its address and the preview's.
async fn upload_picture(room: &Room, path: &Path) -> Result<(String, String)> {
    let data = tokio::fs::read(path).await.with_context(|| format!("reading {}", path.display()))?;
    let (full, thumb) = tokio::task::spawn_blocking(move || shrink(&data)).await?.with_context(|| format!("{} is not a picture I can read", path.display()))?;
    let mut urls = Vec::new();
    for data in [full, thumb] {
        urls.push(format!("{ENCRYPTED_MEDIA_PREFIX}{}", serde_json::to_string(&upload(room, &data).await?)?));
    }
    let thumb = urls.pop().unwrap_or_default();
    Ok((urls.pop().unwrap_or_default(), thumb))
}

/// A photo of at most 1600 px and a preview of at most 320 px. Encoding again
/// also drops hidden data such as where the photo was taken.
fn shrink(data: &[u8]) -> Result<(Vec<u8>, Vec<u8>)> {
    let mut decoder = ImageReader::new(Cursor::new(data)).with_guessed_format()?.into_decoder()?;
    let turned = decoder.orientation()?;
    let mut picture = DynamicImage::from_decoder(decoder)?;
    picture.apply_orientation(turned);
    let jpeg = |picture: DynamicImage, quality| -> Result<Vec<u8>> {
        let mut out = Vec::new();
        picture.into_rgb8().write_with_encoder(JpegEncoder::new_with_quality(&mut out, quality))?;
        Ok(out)
    };
    let fit = |p: &DynamicImage, max: u32| -> Result<DynamicImage> {
        let scale = f64::from(max) / f64::from(p.width().max(p.height()));
        if scale >= 1.0 {
            return Ok(p.clone());
        }
        let size = |n: u32| ((f64::from(n) * scale).round() as u32).max(1);
        let mut small = DynamicImage::new(size(p.width()), size(p.height()), p.color());
        Resizer::new().resize(p, &mut small, &ResizeOptions::new().resize_alg(ResizeAlg::Convolution(FilterType::Bilinear)))?;
        Ok(small)
    };
    // JPEG has no transparency and eight bits per colour.
    let full = fit(&DynamicImage::ImageRgb8(picture.into_rgb8()), 1600)?;
    let thumb = fit(&full, 320)?;
    Ok((jpeg(full, 82)?, jpeg(thumb, 75)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_are_shrunk_and_small_ones_kept() {
        let big = DynamicImage::new_rgb8(2000, 1000);
        let mut png = Vec::new();
        big.write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        let (full, thumb) = shrink(&png).unwrap();
        let size = |b: &[u8]| { let i = image::load_from_memory(b).unwrap(); (i.width(), i.height()) };
        assert_eq!((size(&full), size(&thumb)), ((1600, 800), (320, 160)));
        assert!(shrink(b"not a picture").is_err());
    }

    #[test]
    fn only_real_joins_count() {
        let mut e = json!({"type": "m.room.member", "content": {"membership": "join"}});
        assert!(is_join(&e));
        e["unsigned"] = json!({"prev_content": {"membership": "join"}});
        assert!(!is_join(&e), "a new display name is not a join");
    }
}
