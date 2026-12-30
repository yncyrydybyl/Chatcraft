//! End-to-end test of shared inventories against real homeservers.
//!
//! Alice keeps the crates, Bob (possibly on another server) joins later and
//! may only move them. Uses the same backend as the app.
//!
//! ```sh
//! CHATCRAFT_HS1=http://127.0.0.1:7701 CHATCRAFT_HS2=http://127.0.0.1:7702 \
//! CHATCRAFT_USER1=alice CHATCRAFT_PASS1=... CHATCRAFT_USER2=bob CHATCRAFT_PASS2=... CHATCRAFT_ID2=@bob:localhost:8102 \
//! cargo run -p chatcraft-matrix --example inventory_e2e [crates.json]
//! ```
//! Leaves the room behind, so it can be opened in the app afterwards.

use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail, ensure};
use chatcraft_core::{
    ChannelKind,
    inventory::{Change, Inventory, InventoryState},
    protocol::{BackendHandle, Command, Event, LoginRequest, SyncStatus},
};

struct Peer {
    handle: BackendHandle,
    inventory: Option<Arc<Inventory>>,
    keeper: bool,
    last: String,
}

impl Peer {
    fn new(dir: PathBuf) -> Self {
        Peer { handle: chatcraft_matrix::connect(Arc::new(|| {}), dir), inventory: None, keeper: false, last: String::new() }
    }

    fn login(dir: PathBuf, n: u8) -> Result<Self> {
        let env = |k: &str| std::env::var(format!("CHATCRAFT_{k}{n}")).with_context(|| format!("set CHATCRAFT_{k}{n}"));
        let mut peer = Self::new(dir);
        peer.handle.send(Command::Login(LoginRequest { homeserver: env("HS")?, username: env("USER")?, password: env("PASS")? }));
        peer.live()?;
        Ok(peer)
    }

    fn live(&mut self) -> Result<()> {
        self.event("sync", |e| matches!(e, Event::Sync(SyncStatus::Live)).then_some(()))
    }

    /// Wait for an event, keeping the inventory up to date meanwhile.
    fn event<T>(&mut self, what: &str, mut f: impl FnMut(&Event) -> Option<T>) -> Result<T> {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(300) {
            let mut found = None;
            for e in self.handle.poll() {
                match &e {
                    Event::Inventory { state: InventoryState::Ready { inventory, keeper, .. }, .. } => {
                        (self.inventory, self.keeper) = (Some(inventory.clone()), *keeper);
                    }
                    Event::Inventory { state, .. } => self.last = format!("{state:?}"),
                    Event::Error(t) | Event::LoginFailed(t) => self.last = t.clone(),
                    _ => {}
                }
                if found.is_none() {
                    found = f(&e);
                }
            }
            if let Some(found) = found {
                return Ok(found);
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        bail!("timed out waiting for {what}; last message: {}", self.last)
    }

    fn until(&mut self, what: &str, f: impl Fn(&Inventory) -> bool) -> Result<f64> {
        let start = Instant::now();
        if !self.inventory.as_ref().is_some_and(|i| f(i)) {
            self.event(what, |e| match e {
                Event::Inventory { state: InventoryState::Ready { inventory, .. }, .. } => f(inventory).then_some(()),
                _ => None,
            })?;
        }
        Ok(start.elapsed().as_secs_f64() * 1000.0)
    }

    fn change(&self, room: &str, id: &str, set: &[(&str, &str)]) {
        self.handle.send(Command::InventoryChange { channel: room.into(), changes: vec![Change::new(id, set)] });
    }
}

/// Two crates and a picture, if no file is given.
fn small_import(dir: &Path) -> Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    image::DynamicImage::new_rgb8(900, 600).save_with_format(dir.join("a.png"), image::ImageFormat::Png)?;
    let item = r#"[{"name":"HDMI cable","quantity":3}]"#;
    let json = format!(r#"[{{"code":"0001","name":"Video","place":"Hall","photos":["a.png"],"items":{item}}},{{"code":"0002","name":"Sound","items":{item}}}]"#);
    std::fs::write(dir.join("crates.json"), json)?;
    Ok(dir.join("crates.json"))
}

fn main() -> Result<()> {
    let dir = std::env::temp_dir().join(format!("chatcraft-inventory-{}", std::process::id()));
    let file = match std::env::args().nth(1) {
        Some(file) => file.into(),
        None => small_import(&dir.join("import"))?,
    };
    let expected = std::fs::read_to_string(&file)?.matches("\"code\"").count();

    let mut alice = Peer::login(dir.join("alice"), 1)?;
    let mut bob = Peer::login(dir.join("bob"), 2)?;
    let name = format!("crates-{}", std::process::id());
    alice.handle.send(Command::CreateChannel { server: None, name: name.clone(), topic: None, kind: ChannelKind::Text });
    let room = alice.event("the channel", |e| match e {
        Event::ChannelUpsert(c) if c.name == name => Some(c.id.clone()),
        _ => None,
    })?;

    alice.handle.send(Command::InventoryOpen { channel: room.clone() });
    alice.event("no inventory yet", |e| matches!(e, Event::Inventory { state: InventoryState::Missing { can_create: true }, .. }).then_some(()))?;
    alice.handle.send(Command::InventoryCreate { channel: room.clone() });
    alice.until("an empty inventory", |i| i.is_empty())?;
    println!("ok  alice starts an inventory in a channel that was not encrypted");

    let t = Instant::now();
    alice.handle.send(Command::InventoryImport { channel: room.clone(), path: file.display().to_string() });
    alice.until("the import", |i| i.index().crates().len() == expected)?;
    println!("ok  import of {expected} crates with photos: {:.1} s", t.elapsed().as_secs_f64());
    let first = alice.inventory.as_ref().context("inventory")?.index().crates()[0].id.clone();

    // Bob comes later, when the snapshot is already encrypted without him.
    let uid = bob_id()?;
    alice.handle.send(Command::Invite { channel: room.clone(), user: uid });
    bob.event("the invitation", |e| matches!(e, Event::ChannelUpsert(c) if c.id == room && c.invited).then_some(()))?;
    bob.handle.send(Command::AcceptInvite { channel: room.clone() });
    bob.event("the channel", |e| matches!(e, Event::ChannelUpsert(c) if c.id == room && !c.invited).then_some(()))?;
    bob.handle.send(Command::InventoryOpen { channel: room.clone() });
    let ms = bob.until("all crates", |i| i.index().crates().len() == expected)?;
    ensure!(!bob.keeper, "bob must not be a keeper");
    println!("ok  bob joins later and reads everything after {ms:.0} ms");

    let thumb = bob.inventory.as_ref().context("inventory")?;
    let photo = thumb.index().crates()[0].photos.first().and_then(|p| thumb.get(p, "thumb")).context("no photo")?.to_owned();
    bob.handle.send(Command::FetchMedia { url: photo.clone() });
    let size = bob.event("the photo", |e| match e {
        Event::Media { url, data } if *url == photo => Some(data.clone().map(|d| d.len())),
        _ => None,
    })?;
    println!("ok  bob sees the photo preview: {} bytes", size.map_err(anyhow::Error::msg)?);

    let old_name = bob.inventory.as_ref().and_then(|i| i.get(&first, "name")).context("name")?.to_owned();
    bob.change(&room, &first, &[("name", "Hacked"), ("place", "Truck 9")]);
    let ms = alice.until("bob's move", |i| i.get(&first, "place") == Some("Truck 9"))?;
    ensure!(alice.inventory.as_ref().and_then(|i| i.get(&first, "name")) == Some(&old_name), "bob could rename");
    println!("ok  bob moves a crate, alice sees it after {ms:.0} ms; renaming it has no effect");

    for n in 0..20 {
        alice.change(&room, &first, &[("place", &format!("a{n}"))]);
        bob.change(&room, &first, &[("place", &format!("b{n}"))]);
    }
    alice.change(&room, &first, &[("note", "alice done")]);
    // Everything of both sides has arrived when neither has gaps and each has the last change.
    let start = Instant::now();
    loop {
        let _ = alice.handle.poll().into_iter().map(|e| keep(&mut alice.inventory, e)).count();
        let _ = bob.handle.poll().into_iter().map(|e| keep(&mut bob.inventory, e)).count();
        if let (Some(a), Some(b)) = (&alice.inventory, &bob.inventory)
            && a == b
            && a.get(&first, "note") == Some("alice done")
            && a.gaps().is_empty()
        {
            break;
        }
        ensure!(start.elapsed().as_secs() < 60, "the two copies never became equal");
        std::thread::sleep(Duration::from_millis(5));
    }
    println!("ok  40 moves of one crate at the same time: both copies equal after {:.0} ms", start.elapsed().as_secs_f64() * 1000.0);

    let before = bob.inventory.take().context("inventory")?;
    drop(bob);
    std::thread::sleep(Duration::from_millis(500));
    let mut bob = Peer::new(dir.join("bob"));
    bob.handle.send(Command::Restore);
    bob.live()?;
    bob.handle.send(Command::InventoryOpen { channel: room.clone() });
    let ms = bob.until("the same inventory", |i| *i == *before)?;
    println!("ok  bob restarts and has the same crates after {ms:.0} ms");
    bob.change(&room, &first, &[("place", "after restart")]);
    alice.until("a move after the restart", |i| i.get(&first, "place") == Some("after restart"))?;
    println!("ok  changes after the restart still arrive");

    let mut phone = Peer::login(dir.join("phone"), 1)?;
    phone.handle.send(Command::InventoryOpen { channel: room.clone() });
    // Her first device notices by itself and writes a snapshot for the new one.
    let ms = phone.until("alice's second device", |i| i.get(&first, "place") == Some("after restart"))?;
    println!("ok  alice's second device, never verified, reads everything after {ms:.0} ms");

    println!("all passed. Channel: {name}");
    Ok(())
}

fn keep(slot: &mut Option<Arc<Inventory>>, event: Event) {
    if let Event::Inventory { state: InventoryState::Ready { inventory, .. }, .. } = event {
        *slot = Some(inventory);
    }
}

/// Bob's full id, from CHATCRAFT_ID2.
fn bob_id() -> Result<String> {
    std::env::var("CHATCRAFT_ID2").context("set CHATCRAFT_ID2, such as @bob:example.org")
}
