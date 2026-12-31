//! Keeps the inventory of a Matrix room and a crates (c-logistics) site the
//! same, in both directions. Also keeps the room's snapshot readable for new
//! members, because it is always online.
//!
//! See `integrations/django-crates/README.md`.

mod plan;

use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, anyhow, bail, ensure};
use chatcraft_core::{
    BackendHandle, Command, Event, Outgoing, Picture,
    inventory::{Change, Inventory, InventoryState},
    model::MessageKind,
    protocol::LoginRequest,
};
use plan::{Records, Step, crate_of, part};
use serde_json::{Value, json};

/// How often to ask crates for news.
const EVERY: Duration = Duration::from_secs(5);
/// How often to compare everything, even if crates reports nothing new.
const FULL_EVERY: Duration = Duration::from_secs(60);
/// More new crates than this travel as one snapshot, not one by one.
const MANY: usize = 10;

fn setting(name: &str) -> Result<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty()).with_context(|| format!("{name} is not set"))
}

fn say(text: impl std::fmt::Display) {
    eprintln!("{text}");
}

// ------------------------------------------------------------------- crates

struct Crates {
    http: ureq::Agent,
    /// Address of the add-on, such as `https://crates.example.org/matrix`.
    url: String,
    token: String,
    /// What crates said last, and when everything was read last.
    version: String,
    read: Option<Instant>,
}

impl Crates {
    fn new() -> Result<Self> {
        let config = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(60))).build();
        let url = setting("CRATES_URL")?.trim_end_matches('/').to_owned() + "/matrix";
        Ok(Self { http: config.into(), url, token: format!("Bearer {}", setting("CRATES_TOKEN")?), version: String::new(), read: None })
    }

    /// Everything, or `None` if nothing changed since the last time.
    fn news(&mut self, needed: bool) -> Result<Option<Records>> {
        let known = if needed || self.read.is_none_or(|at| at.elapsed() > FULL_EVERY) { "" } else { &self.version };
        let mut answer = self.http.get(format!("{}/crates", self.url)).query("known", known).header("Authorization", &self.token).call()?;
        if answer.status() == 204 {
            return Ok(None);
        }
        let mut all: Value = answer.body_mut().with_config().limit(1 << 30).read_json()?;
        self.version = all["version"].as_str().unwrap_or_default().to_owned();
        self.read = Some(Instant::now());
        Ok(Some(serde_json::from_value(all["records"].take())?))
    }

    fn photo(&self, id: &str) -> Result<Vec<u8>> {
        let number: u64 = part(id).trim_start_matches("djp").parse()?;
        let mut answer = self.http.get(format!("{}/photo/{number}", self.url)).header("Authorization", &self.token).call()?;
        Ok(answer.body_mut().with_config().limit(64 << 20).read_to_vec()?)
    }

    fn add_photo(&self, crate_id: &str, by: &str, data: &[u8]) -> Result<Answer> {
        let request = self.http.post(format!("{}/photo/for/{crate_id}", self.url)).query("by", by).header("Authorization", &self.token);
        let answer: Value = request.content_type("image/jpeg").send(data)?.body_mut().read_json()?;
        Ok(answer.into())
    }

    fn change(&self, changes: Vec<Value>) -> Result<Vec<Answer>> {
        let request = self.http.post(format!("{}/changes", self.url)).header("Authorization", &self.token);
        let answer: Value = request.send_json(json!({ "changes": changes }))?.body_mut().read_json()?;
        let answers = answer["answers"].as_array().context("no answers")?;
        Ok(answers.iter().cloned().map(Answer::from).collect())
    }
}

enum Answer {
    /// The id the record has now.
    Done(String),
    Refused(String),
}

impl From<Value> for Answer {
    fn from(v: Value) -> Self {
        match v["id"].as_str() {
            Some(id) => Answer::Done(id.to_owned()),
            None => Answer::Refused(v["error"].as_str().unwrap_or("unknown reason").to_owned()),
        }
    }
}

// ------------------------------------------------------------------- Matrix

struct Room {
    backend: BackendHandle,
    id: String,
    /// The bridge's own Matrix id.
    me: String,
    inventory: Option<Arc<Inventory>>,
    keeper: bool,
    /// Often gone a moment later, so only said if it lasts.
    warning: Option<String>,
    warned: Option<String>,
    /// Something changed since the last comparison.
    news: bool,
    created: bool,
}

impl Room {
    fn connect(folder: &Path) -> Result<Self> {
        let login =
            LoginRequest { homeserver: setting("MATRIX_HOMESERVER")?, username: setting("MATRIX_USER")?, password: setting("MATRIX_PASSWORD")? };
        let backend = chatcraft_matrix::connect(Arc::new(|| {}), folder.to_owned());
        let mut room = Room {
            backend,
            id: setting("MATRIX_ROOM")?,
            me: String::new(),
            inventory: None,
            keeper: false,
            warning: None,
            warned: None,
            news: false,
            created: false,
        };
        room.backend.send(Command::Restore);
        let mut tried = false;
        room.wait(120, "the login", |room, event| {
            match event {
                Event::LoggedIn { me, .. } => {
                    room.me = me.id.clone();
                    return Ok(Some(()));
                }
                Event::LoggedOut if !tried => {
                    tried = true;
                    room.backend.send(Command::Login(login.clone()));
                }
                Event::LoginFailed(e) => bail!("login failed: {e}"),
                _ => {}
            }
            Ok(None)
        })?;
        Ok(room)
    }

    /// Take in what has arrived.
    fn listen(&mut self) -> Vec<Event> {
        let events = self.backend.poll();
        for event in &events {
            match event {
                Event::ChannelUpsert(c) if c.id == self.id => {
                    if c.invited {
                        self.backend.send(Command::AcceptInvite { channel: self.id.clone() });
                    } else if self.inventory.is_none() {
                        self.backend.send(Command::InventoryOpen { channel: self.id.clone() });
                    }
                }
                Event::Inventory { channel, state } if *channel == self.id => match state {
                    InventoryState::Ready { inventory, keeper, warning } => {
                        self.warning = warning.clone();
                        self.inventory = Some(inventory.clone());
                        self.keeper = *keeper;
                        self.news = true;
                    }
                    InventoryState::Missing { can_create: true } if !self.created => {
                        self.created = true;
                        self.backend.send(Command::InventoryCreate { channel: self.id.clone() });
                    }
                    InventoryState::Missing { .. } => say("Waiting: make me a moderator of the room, then I start the inventory."),
                    InventoryState::Failed(e) => say(format!("Matrix: {e}")),
                },
                Event::Error(e) => say(format!("Matrix: {e}")),
                _ => {}
            }
        }
        events
    }

    fn wait<T>(&mut self, seconds: u64, what: &str, mut done: impl FnMut(&mut Self, &Event) -> Result<Option<T>>) -> Result<T> {
        let until = Instant::now() + Duration::from_secs(seconds);
        while Instant::now() < until {
            for event in self.listen() {
                if let Some(value) = done(self, &event)? {
                    return Ok(value);
                }
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        Err(anyhow!("{what} took too long"))
    }

    /// Change the inventory and wait until the copy here shows it. Otherwise
    /// the next comparison would take the old values for somebody's change.
    fn change(&mut self, changes: Vec<Change>) -> Result<()> {
        if changes.is_empty() {
            return Ok(());
        }
        self.backend.send(Command::InventoryChange { channel: self.id.clone(), changes: changes.clone() });
        let me = self.me.clone();
        self.wait(120, "a change in Matrix", |room, event| {
            let Event::Inventory { .. } = event else {
                return Ok(None);
            };
            let Some(inventory) = &room.inventory else {
                return Ok(None);
            };
            let there = |c: &Change| {
                c.set.iter().all(|(field, value)| {
                    inventory.get(&c.id, field) == Some(value) || inventory.changed(&c.id, field).is_some_and(|(who, _)| who != me)
                })
            };
            Ok(changes.iter().all(there).then_some(()))
        })
    }

    fn write(&self, text: &str) {
        say(text);
        self.backend.send(Command::Send(Outgoing {
            channel: self.id.clone(),
            body: text.to_owned(),
            kind: MessageKind::Notice,
            reply_to: None,
            thread_root: None,
            txn_id: format!("bridge-{:?}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()),
        }));
    }
}

// -------------------------------------------------------------------- bridge

struct Bridge {
    crates: Crates,
    room: Room,
    /// On what both sides agreed last. Kept on disk.
    base: Records,
    base_file: PathBuf,
    folder: PathBuf,
}

fn main() -> Result<()> {
    let folder = PathBuf::from(std::env::var("BRIDGE_FOLDER").unwrap_or_else(|_| "bridge-data".into()));
    std::fs::create_dir_all(&folder)?;
    let base_file = folder.join("agreed.json");
    let base = match std::fs::read(&base_file) {
        Ok(data) => serde_json::from_slice(&data).with_context(|| format!("{} is damaged", base_file.display()))?,
        Err(_) => Records::new(),
    };
    let crates = Crates::new()?;
    let room = Room::connect(&folder.join("matrix"))?;
    say("Logged in.");
    let mut bridge = Bridge { crates, room, base, base_file, folder };
    let mut next = Instant::now();
    let mut failed = false;
    loop {
        bridge.room.listen();
        if bridge.room.inventory.is_some() && bridge.room.keeper && (Instant::now() >= next || bridge.room.news && !failed) {
            let room = &mut bridge.room;
            if !room.news && room.warning != room.warned {
                if let Some(warning) = &room.warning {
                    say(format!("Matrix: {warning}"));
                }
                room.warned = room.warning.clone();
            }
            let result = bridge.compare();
            failed = result.is_err();
            if let Err(e) = result {
                say(format!("Will try again: {e:#}"));
            }
            next = Instant::now() + EVERY;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

impl Bridge {
    fn compare(&mut self) -> Result<()> {
        let Some(ours) = self.crates.news(self.room.news || !self.base_file.exists())? else {
            return Ok(());
        };
        self.room.news = false;
        let result = self.make_equal(&ours);
        if result.is_err() {
            // Do not believe that nothing is left to do.
            self.room.news = true;
        }
        std::fs::write(self.base_file.with_extension("new"), serde_json::to_vec(&self.base)?)?;
        std::fs::rename(self.base_file.with_extension("new"), &self.base_file)?;
        result
    }

    fn make_equal(&mut self, ours: &Records) -> Result<()> {
        let inventory = self.room.inventory.clone().context("no inventory")?;
        let theirs = plan::from_matrix(&inventory);
        let plan = plan::plan(ours, &theirs, &mut self.base);

        let count = |r: &Records| r.keys().filter(|id| part(id).is_empty()).count();
        ensure!(
            plan.vanished <= MANY || plan.vanished * 2 <= count(&theirs),
            "crates lacks {} of the {} crates in Matrix. That looks like a mistake, so I delete nothing.",
            plan.vanished,
            count(&theirs)
        );
        self.tell_crates(&inventory, &theirs, plan.to_crates)?;

        let new = plan.to_matrix.iter().filter(|c| part(&c.id).is_empty() && !inventory.knows(&c.id)).count();
        if new > MANY {
            self.import(ours, &inventory)?;
            // Compare again for what is left.
            self.room.news = true;
            return Ok(());
        }
        let (n, photos) = (plan.to_matrix.len(), plan.photos_to_matrix.len());
        self.room.change(plan.to_matrix.clone())?;
        for change in &plan.to_matrix {
            let back = part(&change.id).is_empty() && self.base.contains_key(&change.id) && !theirs.contains_key(&change.id);
            if back {
                let name = change.set.get("name").cloned().unwrap_or_default();
                self.room.write(&format!("{} {name}: Crates werden nur in crates selbst gelöscht. Sie ist wieder da.", change.id));
            }
        }
        for change in plan.to_matrix {
            if change.set.get("deleted").is_some_and(|v| v == "1") {
                self.base.remove(&change.id);
            } else {
                self.base.entry(change.id).or_default().extend(change.set.into_iter().filter(|(k, _)| k != "deleted"));
            }
        }
        for id in &plan.photos_to_matrix {
            let picture = Picture::Bytes(Arc::new(self.crates.photo(id)?));
            self.room.backend.send(Command::InventoryPhoto { channel: self.room.id.clone(), id: id.clone(), picture });
            self.room.wait(120, "a photo", |room, event| match event {
                Event::Inventory { .. } => Ok(room.inventory.as_ref().and_then(|i| i.get(id, "photo")).map(|_| ())),
                Event::Error(e) => bail!("{e}"),
                _ => Ok(None),
            })?;
            self.base.entry(id.clone()).or_default().insert("photo".into(), "1".into());
        }
        if n + photos > 0 {
            say(format!("crates → Matrix: {n} changes, {photos} photos"));
        }
        Ok(())
    }

    /// Carry changes made in Matrix over to crates.
    fn tell_crates(&mut self, inventory: &Inventory, theirs: &Records, steps: Vec<(String, Step)>) -> Result<()> {
        // Who did it last, for the history in crates.
        let author = |id: &str, set: &Step| {
            let fields: Vec<&str> = match set {
                Step::Set(set) => set.keys().map(String::as_str).collect(),
                Step::Create => vec!["name", "photo"],
                Step::Delete => vec!["deleted"],
            };
            let last = fields.iter().filter_map(|f| inventory.changed(id, f)).max_by_key(|(_, at)| *at);
            last.map(|(who, _)| who.to_owned()).unwrap_or_default()
        };
        let is_new_photo = |id: &str, step: &Step| *step == Step::Create && theirs[id].contains_key("photo");
        let (photos, steps): (Vec<_>, Vec<_>) = steps.into_iter().partition(|(id, step)| is_new_photo(id, step));
        let mut results = Vec::new();
        for chunk in steps.chunks(100) {
            let changes = chunk.iter().map(|(id, step)| {
                let by = author(id, step);
                match step {
                    Step::Create => {
                        json!({ "do": "create", "id": id, "by": by, "set": theirs[id] })
                    }
                    Step::Set(set) => json!({ "do": "set", "id": id, "by": by, "set": set }),
                    Step::Delete => json!({ "do": "delete", "id": id, "by": by }),
                }
            });
            let answers = self.crates.change(changes.collect())?;
            ensure!(answers.len() == chunk.len(), "crates answered only in part");
            results.extend(chunk.iter().cloned().zip(answers));
        }
        for (id, step) in photos {
            let url = inventory.get(&id, "photo").unwrap_or_default().to_owned();
            self.room.backend.send(Command::FetchMedia { url: url.clone() });
            let data = self.room.wait(120, "a photo", |_, event| match event {
                Event::Media { url: u, data } if *u == url => data.clone().map(Some).map_err(|e| anyhow!(e)),
                _ => Ok(None),
            })?;
            let answer = self.crates.add_photo(crate_of(&id), &author(&id, &step), &data)?;
            results.push(((id, step), answer));
        }
        let mut in_matrix = Vec::new();
        for ((id, step), answer) in results {
            let name = theirs.get(&id).or_else(|| theirs.get(crate_of(&id))).and_then(|r| r.get("name")).cloned().unwrap_or_default();
            match (&step, answer) {
                // Either way this is what crates was told. If it did not
                // accept it, the next comparison brings its own value back.
                (Step::Set(set), answer) => {
                    self.base.entry(id.clone()).or_default().extend(set.clone());
                    if let Answer::Refused(why) = answer {
                        self.room.write(&format!("{} {name}: {why}", crate_of(&id)));
                    }
                }
                (Step::Create, Answer::Done(new)) => {
                    self.base.insert(new.clone(), theirs[&id].clone());
                    if new != id {
                        // Give the record the name crates knows it by.
                        let fields = inventory.fields().filter(|(i, _, _)| *i == id).map(|(_, k, v)| (k.to_owned(), v.to_owned()));
                        in_matrix.push(Change { id: new, set: fields.collect() });
                        in_matrix.push(Change::new(id.clone(), &[("deleted", "1")]));
                    }
                }
                (Step::Create, Answer::Refused(why)) => {
                    self.room.write(&format!("{} {name}: {why}", crate_of(&id)));
                    in_matrix.push(Change::new(id.clone(), &[("deleted", "1")]));
                }
                (Step::Delete, Answer::Done(_)) => {
                    self.base.remove(&id);
                }
                (Step::Delete, Answer::Refused(why)) => self.room.write(&format!("{} {name}: {why}", crate_of(&id))),
            }
            say(format!(
                "Matrix → crates: {id} {}",
                match step {
                    Step::Create => "created",
                    Step::Set(_) => "changed",
                    Step::Delete => "deleted",
                }
            ));
        }
        if !in_matrix.is_empty() {
            self.room.change(in_matrix)?;
        }
        // Read crates again: it may have changed what it was told.
        self.crates.version.clear();
        Ok(())
    }

    /// Hand many new crates over at once, with their photos.
    fn import(&mut self, ours: &Records, inventory: &Inventory) -> Result<()> {
        let folder = self.folder.join("import");
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder)?;
        let get = |id: &str, field: &str| ours[id].get(field).cloned().unwrap_or_default();
        let mut list = Vec::new();
        for id in ours.keys().filter(|id| part(id).is_empty() && !inventory.knows(id)) {
            let parts = ours.range(format!("{id}.")..format!("{id}/")).map(|(p, _)| p);
            let (photos, items): (Vec<_>, Vec<_>) = parts.partition(|p| ours[*p].contains_key("photo"));
            for photo in &photos {
                std::fs::write(folder.join(format!("{photo}.jpg")), self.crates.photo(photo)?)?;
            }
            list.push(json!({
                "code": id, "name": get(id, "name"), "description": get(id, "note"), "place": get(id, "place"),
                "tags": get(id, "tags").lines().collect::<Vec<_>>(),
                "items": items.iter().map(|i| json!({
                    "id": part(i), "name": get(i, "name"), "note": get(i, "note"), "quantity": get(i, "qty").parse::<u64>().unwrap_or(1),
                })).collect::<Vec<_>>(),
                "photos": photos.iter().map(|p| format!("{p}.jpg")).collect::<Vec<_>>(),
                "photo_ids": photos.iter().map(|p| part(p)).collect::<Vec<_>>(),
            }));
        }
        say(format!("crates → Matrix: importing {} crates", list.len()));
        let file = folder.join("crates.json");
        std::fs::write(&file, serde_json::to_vec(&list)?)?;
        self.room.backend.send(Command::InventoryImport { channel: self.room.id.clone(), path: file.display().to_string() });
        let done = self.room.wait(3600, "the import", |_, event| match event {
            Event::Notice(text) if text.starts_with("Imported") => Ok(Some(text.clone())),
            Event::Error(e) => bail!("{e}"),
            _ => Ok(None),
        })?;
        let _ = std::fs::remove_dir_all(&folder);
        say(done);
        Ok(())
    }
}
