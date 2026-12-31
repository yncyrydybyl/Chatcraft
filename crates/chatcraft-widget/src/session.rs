//! The inventory of the room this widget is in. The counterpart for the native
//! app is `chatcraft-matrix::inventory`.

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    io::{Read, Write},
    rc::Rc,
    sync::Arc,
};

use chatcraft_core::{
    BackendHandle, Command, Emitter, Event, Picture, SyncStatus,
    inventory::{
        Change, Inventory, InventoryState, KEEPER, Op,
        events::{ENCRYPTED_FILE, LATEST, NEED, OP, SNAPSHOT, SNAPSHOT_AFTER},
    },
    model::{Channel, User},
    picture::shrink,
    protocol::{self, Waker},
};
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use futures_util::{lock::Mutex, try_join};
use gloo_timers::future::TimeoutFuture;
use serde_json::{Value, json};
use wasm_bindgen_futures::spawn_local;

use crate::{
    file,
    host::{FORBIDDEN, Host},
};

/// Name of the only channel. A widget is not told the id of its room.
pub const ROOM: &str = "!room";
/// Refuse to unpack more than this, whatever the file claims.
const MAX_UNPACKED: u64 = 512 * 1024 * 1024;
const PAGE: usize = 100;

type Result<T, E = String> = std::result::Result<T, E>;

struct Session {
    host: Rc<Host>,
    emit: Emitter,
    me: String,
    /// Names this open page. Every page counts its own changes, so two open
    /// tabs never use the same number.
    dev: String,
    /// Current state events by type and key.
    state: RefCell<HashMap<(String, String), Value>>,
    live: Mutex<Option<Live>>,
    dirty: Cell<bool>,
    reload: Cell<bool>,
    asked: Cell<bool>,
}

struct Live {
    inventory: Arc<Inventory>,
    seq: u64,
    /// Own changes the client has not confirmed. Also kept in the browser.
    outbox: Vec<(String, Op)>,
    unreadable: usize,
    keeper: bool,
}

/// `None` if this page was not opened as a widget.
pub fn connect(waker: Waker) -> Option<BackendHandle> {
    let setup = crate::setup()?;
    let (handle, port) = protocol::channel("widget", waker);
    let emit = port.emitter();
    if !setup.user_id.starts_with('@') {
        emit.emit(Event::LoginFailed("The address of this widget lacks “#/?user=$matrix_user_id”.".into()));
        return Some(handle);
    }
    let receive = |kind: &str| format!("org.matrix.msc2762.receive.event:{kind}");
    let send = |kind: &str| format!("org.matrix.msc2762.send.event:{kind}");
    let state = |kind: &str| format!("org.matrix.msc2762.receive.state_event:{kind}");
    let wishes = [OP, SNAPSHOT, NEED]
        .iter()
        .flat_map(|kind| [receive(kind), send(kind)])
        .chain([LATEST, "m.room.create", "m.room.power_levels", "m.room.encryption", "m.room.name", "m.room.member"].map(state))
        .chain([
            format!("org.matrix.msc2762.send.state_event:{LATEST}#"),
            "org.matrix.msc4039.upload_file".into(),
            "org.matrix.msc4039.download_file".into(),
        ])
        .collect();

    let slot: Rc<RefCell<Option<Rc<Session>>>> = Rc::default();
    let heard = slot.clone();
    let host = Host::connect(wishes, move |action, data| {
        if let Some(session) = heard.borrow().as_ref() {
            session.heard(action, data);
        }
    })?;
    let session = Rc::new(Session {
        host,
        emit: emit.clone(),
        me: setup.user_id,
        dev: format!("widget-{:x}", (js_sys::Math::random() * 1e15) as u64),
        state: RefCell::default(),
        live: Mutex::default(),
        dirty: Cell::new(false),
        reload: Cell::new(false),
        asked: Cell::new(false),
    });
    *slot.borrow_mut() = Some(session.clone());
    emit.emit(Event::Sync(SyncStatus::Connecting));
    let commands = port.commands;
    Some(handle.with_pump(move || {
        while let Ok(command) = commands.try_recv() {
            let session = session.clone();
            spawn_local(async move {
                if let Err(e) = session.handle(command).await {
                    session.emit.emit(Event::Error(e));
                }
            });
        }
        None
    }))
}

fn now_ms() -> u64 {
    js_sys::Date::now() as u64
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

impl Session {
    fn heard(self: &Rc<Self>, action: &str, data: Value) {
        match action {
            "notify_capabilities" => {
                let approved = data["approved"].as_array().map_or(0, Vec::len);
                let asked = data["requested"].as_array().map_or(0, Vec::len);
                if approved < asked {
                    self.fail("The inventory needs all the permissions it asked for. Reload the widget and allow them.");
                }
            }
            "update_state" => {
                let first = self.state.borrow().is_empty();
                let mut reload = first;
                for event in data["state"].as_array().into_iter().flatten() {
                    reload |= self.learn(event);
                }
                if first {
                    self.introduce();
                }
                if reload {
                    self.reload_soon(if first { 0 } else { 100 });
                }
            }
            "send_event" => match data["type"].as_str().unwrap_or_default() {
                OP => {
                    let this = self.clone();
                    spawn_local(async move {
                        let mut live = this.live.lock().await;
                        if let Some(live) = live.as_mut()
                            && this.apply(Arc::make_mut(&mut live.inventory), &data)
                            && !this.dirty.replace(true)
                        {
                            this.clone().show_soon();
                        }
                    });
                }
                NEED => self.reload_as_one_of_many(),
                _ => {}
            },
            _ => {}
        }
    }

    /// Remember a state event. Returns whether the inventory must be read again.
    fn learn(self: &Rc<Self>, event: &Value) -> bool {
        let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
        let (kind, key) = (text(&event["type"]), text(&event["state_key"]));
        let old = self.state.borrow_mut().insert((kind.clone(), key.clone()), event.clone());
        match kind.as_str() {
            LATEST | "m.room.power_levels" | "m.room.encryption" => old.as_ref() != Some(event),
            "m.room.member" => {
                let name = event["content"]["displayname"].as_str().unwrap_or_default();
                if !name.is_empty() {
                    self.emit.emit(Event::UserUpsert(User::new(key, name)));
                }
                let joined = |e: &Value| e["content"]["membership"] == "join";
                if !self.state_is_new() && joined(event) && !old.as_ref().is_some_and(joined) {
                    self.reload_as_one_of_many();
                }
                false
            }
            _ => false,
        }
    }

    /// Before the first loading, everything is news.
    fn state_is_new(&self) -> bool {
        self.live.try_lock().is_none_or(|l| l.is_none())
    }

    fn introduce(&self) {
        let name = self.content("m.room.member", &self.me)["displayname"].as_str().map(str::to_owned);
        let me = User::new(self.me.clone(), name.unwrap_or_else(|| self.me.clone()));
        self.emit.emit(Event::LoggedIn { me, device_id: self.dev.clone(), homeserver: String::new() });
        let name = self.content("m.room.name", "")["name"].as_str().unwrap_or("Inventory").to_owned();
        let mut room = Channel::new(ROOM, name);
        room.encrypted = self.encrypted();
        self.emit.emit(Event::ChannelUpsert(room));
        self.emit.emit(Event::Sync(SyncStatus::Live));
    }

    fn content(&self, kind: &str, key: &str) -> Value {
        self.state.borrow().get(&(kind.to_owned(), key.to_owned())).map_or(Value::Null, |e| e["content"].clone())
    }

    fn encrypted(&self) -> bool {
        self.content("m.room.encryption", "")["algorithm"].is_string()
    }

    fn level(&self, user: &str) -> i64 {
        let create = self.state.borrow().get(&("m.room.create".to_owned(), String::new())).cloned().unwrap_or(Value::Null);
        let made_it = create["sender"] == user;
        // Since room version 12, those who made a room stand above all levels.
        let version: u32 = create["content"]["room_version"].as_str().and_then(|v| v.parse().ok()).unwrap_or(1);
        let also = create["content"]["additional_creators"].as_array().is_some_and(|a| a.iter().any(|u| u == user));
        if version >= 12 && (made_it || also) {
            return i64::MAX;
        }
        let levels = self.content("m.room.power_levels", "");
        if levels.is_null() {
            return if made_it { 100 } else { 0 };
        }
        let number = |v: &Value| v.as_i64().or_else(|| v.as_str()?.parse().ok());
        number(&levels["users"][user]).or_else(|| number(&levels["users_default"])).unwrap_or(0)
    }

    fn fail(&self, why: impl Into<String>) {
        self.introduce();
        self.emit.emit(Event::Inventory { channel: ROOM.into(), state: InventoryState::Failed(why.into()) });
    }

    async fn handle(self: &Rc<Self>, command: Command) -> Result<()> {
        match command {
            // Also happens by itself once the client has sent the room's state.
            Command::InventoryOpen { .. } if !self.state.borrow().is_empty() => self.load().await,
            Command::InventoryCreate { .. } => {
                if self.level(&self.me) < KEEPER {
                    return Err("Only moderators can start an inventory".into());
                }
                self.publish(&Inventory::default()).await
                // The new state event makes this page load it.
            }
            Command::InventoryChange { changes, .. } => {
                let result = self.change(changes).await;
                if result.is_err() {
                    // Also tries to send again what is left.
                    self.reload_soon(10_000);
                }
                result
            }
            Command::InventoryPhoto { id, picture, .. } => {
                self.busy(Some("Adding the photo…".into()));
                let result = self.add_photo(id, picture).await;
                self.busy(None);
                result
            }
            Command::FetchMedia { url } => {
                let data = self.fetch(&url).await.map(Arc::new);
                self.emit.emit(Event::Media { url, data });
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn busy(&self, what: Option<String>) {
        self.emit.emit(Event::InventoryBusy { channel: ROOM.into(), what });
    }

    fn show(&self, live: &Live) {
        let warning = match (live.outbox.len(), live.unreadable) {
            (0, 0) => None,
            (0, _) => Some("Some changes could not be read on this device.".into()),
            (n, _) => Some(format!("{n} of your changes are not sent yet. They are kept in this browser.")),
        };
        let state = InventoryState::Ready { inventory: live.inventory.clone(), keeper: live.keeper, warning };
        self.emit.emit(Event::Inventory { channel: ROOM.into(), state });
    }

    /// Show a burst of changes in one go.
    fn show_soon(self: Rc<Self>) {
        spawn_local(async move {
            TimeoutFuture::new(40).await;
            self.dirty.set(false);
            if let Some(live) = self.live.lock().await.as_ref() {
                self.show(live);
            }
        });
    }

    fn reload_soon(self: &Rc<Self>, wait_ms: u32) {
        if self.reload.replace(true) {
            return;
        }
        let this = self.clone();
        spawn_local(async move {
            TimeoutFuture::new(wait_ms).await;
            this.reload.set(false);
            if let Err(e) = this.load().await {
                this.emit.emit(Event::Error(format!("Reading the inventory: {e}")));
            }
        });
    }

    /// Somebody needs a snapshot they can read. Everyone waits a different
    /// time, so that one of them writes it.
    fn reload_as_one_of_many(self: &Rc<Self>) {
        self.reload_soon(1000 + (js_sys::Math::random() * 3000.0) as u32);
    }

    // -------------------------------------------------------------- reading

    /// Related events of one type, newest first, one page at a time. The
    /// client leaves out what it cannot decrypt.
    async fn page(&self, kind: &str, from: Option<String>) -> Result<(Vec<Value>, Option<String>)> {
        let start = self.state.borrow().get(&("m.room.create".to_owned(), String::new())).and_then(|e| e["event_id"].as_str().map(str::to_owned));
        let mut data = json!({
            "event_id": start.ok_or("the start of this room is not known")?,
            "rel_type": kind, "event_type": kind, "limit": PAGE, "direction": "b",
        });
        if let Some(from) = from {
            data["from"] = from.into();
        }
        let mut answer = self.host.request("org.matrix.msc3869.read_relations", data).await?;
        let next = answer["next_batch"].as_str().map(str::to_owned);
        let Value::Array(events) = answer["chunk"].take() else {
            return Err("the Matrix client gave no events".into());
        };
        Ok((events, next))
    }

    fn apply(&self, inventory: &mut Inventory, event: &Value) -> bool {
        let Ok(op) = serde_json::from_value::<Op>(event["content"].clone()) else {
            return false;
        };
        let sender = event["sender"].as_str().unwrap_or_default();
        inventory.apply(sender, self.level(sender), &op)
    }

    /// Read the room, keeping what only this page knows.
    async fn load(self: &Rc<Self>) -> Result<()> {
        let mut slot = self.live.lock().await;
        let keeper = self.level(&self.me) >= KEEPER;
        let latest = self.content(LATEST, "")["event_id"].as_str().map(str::to_owned);
        let state = |state| self.emit.emit(Event::Inventory { channel: ROOM.into(), state });
        if !self.encrypted() {
            state(InventoryState::Failed("This room is not encrypted. Turn on encryption in the room settings, then come back.".into()));
            return Ok(());
        }
        let Some(latest) = latest else {
            state(InventoryState::Missing { can_create: keeper });
            return Ok(());
        };
        let found = self.read(&latest).await;
        let (mut inventory, unreadable, many) = match found {
            Ok(Some(found)) => found,
            Ok(None) if slot.is_none() => {
                state(InventoryState::Failed(
                    "This device cannot read the inventory yet. It opens by itself once someone who manages the crates is online.".into(),
                ));
                if !self.asked.replace(true) {
                    self.host.send(NEED, None, json!({})).await?;
                }
                return Ok(());
            }
            // Keep showing what is there.
            Ok(None) => return Ok(()),
            Err(e) if slot.is_none() => {
                state(InventoryState::Failed(e));
                return Ok(());
            }
            Err(e) => return Err(e),
        };
        let mut lost = false;
        let (seq, outbox) = match slot.as_ref() {
            Some(old) => {
                // Two people may have written a snapshot at the same moment.
                let read = inventory.clone();
                inventory.merge(&old.inventory);
                lost = old.outbox.is_empty() && inventory != read;
                (old.seq, old.outbox.clone())
            }
            None => (0, saved_outbox(&self.me)),
        };
        for (_, op) in &outbox {
            inventory.apply(&self.me, self.level(&self.me), op);
        }
        let live = slot.insert(Live { inventory: Arc::new(inventory), seq, outbox, unreadable, keeper });
        self.show(live);
        if !live.outbox.is_empty() {
            self.flush(live).await?;
        } else if keeper && (lost || many || self.somebody_waits(&latest).await?) {
            self.publish(&live.inventory).await?;
        }
        Ok(())
    }

    /// The snapshot and everything after it. `None` if this device lacks the
    /// key. Also tells how much is unreadable, and whether a lot has happened.
    async fn read(&self, latest: &str) -> Result<Option<(Inventory, usize, bool)>> {
        let ((snapshots, _), mut ops) = try_join!(self.page(SNAPSHOT, None), self.page(OP, None))?;
        let Some(snapshot) = snapshots.iter().find(|e| e["event_id"] == latest) else {
            return Ok(None);
        };
        let sender = snapshot["sender"].as_str().unwrap_or_default();
        if self.level(sender) < KEEPER {
            return Err(format!("the snapshot is by {sender}, who may not manage the crates"));
        }
        let mut packed = self.fetch_file(&snapshot["content"]["file"]).await?;
        let mut plain = Vec::new();
        GzDecoder::new(&packed[..]).take(MAX_UNPACKED).read_to_end(&mut plain).map_err(|e| e.to_string())?;
        packed.clear();
        let mut inventory: Inventory = serde_json::from_slice(&plain).map_err(|e| e.to_string())?;
        let mut new = 0;
        loop {
            let fresh = ops.0.iter().filter(|e| self.apply(&mut inventory, e)).count();
            new += fresh;
            // A page without news: the snapshot contains everything older.
            let Some(from) = ops.1.take().filter(|_| fresh > 0 || !inventory.gaps().is_empty()) else {
                break;
            };
            ops = self.page(OP, Some(from)).await?;
        }
        // The client leaves out what it cannot decrypt, but the numbers of the
        // changes show that something is missing.
        let unreadable = inventory.gaps().len();
        Ok(Some((inventory, unreadable, new > SNAPSHOT_AFTER)))
    }

    /// Whether someone joined or asked for a snapshot since the last one.
    async fn somebody_waits(&self, latest: &str) -> Result<bool> {
        let read = |kind: &'static str| self.host.request("org.matrix.msc2876.read_events", json!({ "type": kind, "limit": 1 }));
        let (snapshot, mut needs) = try_join!(self.page(SNAPSHOT, None), read(NEED))?;
        let time = |e: &Value| e["origin_server_ts"].as_u64().unwrap_or(0);
        let Some(written) = snapshot.0.iter().find(|e| e["event_id"] == latest).map(time) else {
            return Ok(false);
        };
        let asked = needs["events"].as_array_mut().into_iter().flatten().any(|e| time(e) > written);
        let state = self.state.borrow();
        let joined = state.iter().any(|((kind, who), e)| {
            let was_in = e["unsigned"]["prev_content"]["membership"] == "join";
            kind == "m.room.member" && *who != self.me && e["content"]["membership"] == "join" && !was_in && time(e) > written
        });
        Ok(asked || joined)
    }

    // -------------------------------------------------------------- writing

    /// Mark an event as related to the start of the room; see `page`.
    fn related(&self, kind: &str, mut content: Value) -> Value {
        if let Some(start) = self.state.borrow().get(&("m.room.create".to_owned(), String::new())) {
            content["m.relates_to"] = json!({ "rel_type": kind, "event_id": start["event_id"] });
        }
        content
    }

    async fn publish(&self, inventory: &Inventory) -> Result<()> {
        if !self.encrypted() {
            return Err("Refusing to write the inventory to a room without encryption".into());
        }
        // Where the native app reads back to. Older than needed does no harm.
        let since = self.page(OP, None).await?.0.first().map(|e| e["event_id"].clone());
        let mut gz = GzEncoder::new(Vec::new(), Compression::fast());
        gz.write_all(&serde_json::to_vec(inventory).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        let file = self.store_file(gz.finish().map_err(|e| e.to_string())?).await?;
        let id = self.host.send(SNAPSHOT, None, self.related(SNAPSHOT, json!({ "file": file, "since": since }))).await?;
        self.host.send(LATEST, Some(""), json!({ "event_id": id })).await?;
        Ok(())
    }

    async fn change(&self, changes: Vec<Change>) -> Result<()> {
        let mut slot = self.live.lock().await;
        let live = slot.as_mut().ok_or("the inventory is not open yet")?;
        let level = if live.keeper { KEEPER } else { 0 };
        for change in changes {
            live.seq += 1;
            let at = live.inventory.time_for(&change, now_ms());
            let op = Op { dev: self.dev.clone(), seq: live.seq, at, id: change.id, set: change.set };
            Arc::make_mut(&mut live.inventory).apply(&self.me, level, &op);
            let key = outbox_key(&self.me, &op);
            if let (Some(store), Ok(text)) = (storage(), serde_json::to_string(&op)) {
                let _ = store.set_item(&key, &text);
            }
            live.outbox.push((key, op));
        }
        self.show(live);
        self.flush(live).await
    }

    /// Send own changes in order. What fails stays queued. Sending one twice
    /// does no harm.
    async fn flush(&self, live: &mut Live) -> Result<()> {
        if !self.encrypted() {
            return Err("Refusing to write the inventory to a room without encryption".into());
        }
        while let Some((key, op)) = live.outbox.first() {
            let content = self.related(OP, serde_json::to_value(op).map_err(|e| e.to_string())?);
            if let Err(e) = self.host.send(OP, None, content).await {
                if e == FORBIDDEN {
                    // Trying again cannot help.
                    for (key, _) in live.outbox.drain(..) {
                        storage().and_then(|s| s.remove_item(&key).ok());
                    }
                    return Err(e);
                }
                self.show(live);
                return Err(format!("{e}. The change is kept and sent later."));
            }
            if let Some(store) = storage() {
                let _ = store.remove_item(key);
            }
            live.outbox.remove(0);
        }
        self.show(live);
        Ok(())
    }

    async fn add_photo(&self, id: String, picture: Picture) -> Result<()> {
        let Picture::Bytes(data) = picture else {
            return Err("a widget cannot read files by name".into());
        };
        let (full, thumb) = shrink(&data).map_err(|_| "This is not a picture I can read")?;
        let (full, thumb) = try_join!(self.store_file(full), self.store_file(thumb))?;
        let id = if id.contains('.') { id } else { format!("{id}.p{:x}", now_ms()) };
        let (full, thumb) = (format!("{ENCRYPTED_FILE}{full}"), format!("{ENCRYPTED_FILE}{thumb}"));
        self.change(vec![Change::new(id, &[("photo", &full), ("thumb", &thumb)])]).await
    }

    // ---------------------------------------------------------------- files

    async fn store_file(&self, mut data: Vec<u8>) -> Result<Value> {
        let mut file = file::encrypt(&mut data)?;
        file["url"] = self.host.upload(&data).await?.into();
        Ok(file)
    }

    async fn fetch_file(&self, file: &Value) -> Result<Vec<u8>> {
        let mut data = self.host.download(file["url"].as_str().ok_or("a file without address")?).await?;
        file::decrypt(file, &mut data)?;
        Ok(data)
    }

    async fn fetch(&self, url: &str) -> Result<Vec<u8>> {
        let json = url.strip_prefix(ENCRYPTED_FILE).ok_or("not an encrypted file")?;
        self.fetch_file(&serde_json::from_str(json).map_err(|e| e.to_string())?).await
    }
}

// Changes wait in the browser one by one, so that open tabs do not overwrite
// each other's. The id of the widget tells rooms apart.
fn outbox_prefix(me: &str) -> String {
    let widget =
        web_sys::window().and_then(|w| w.location().search().ok()).and_then(|s| web_sys::UrlSearchParams::new_with_str(&s).ok()?.get("widgetId"));
    format!("chatcraft-inventory/{}/{me}/", widget.unwrap_or_default())
}

fn outbox_key(me: &str, op: &Op) -> String {
    format!("{}{}/{:08}", outbox_prefix(me), op.dev, op.seq)
}

/// Changes an earlier page could not send.
fn saved_outbox(me: &str) -> Vec<(String, Op)> {
    let Some(store) = storage() else {
        return Vec::new();
    };
    let prefix = outbox_prefix(me);
    let keys = (0..store.length().unwrap_or(0)).filter_map(|n| store.key(n).ok()?).filter(|k| k.starts_with(&prefix));
    let mut found: Vec<_> = keys
        .filter_map(|k| {
            let op = serde_json::from_str(&store.get_item(&k).ok()??).ok()?;
            Some((k, op))
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}
