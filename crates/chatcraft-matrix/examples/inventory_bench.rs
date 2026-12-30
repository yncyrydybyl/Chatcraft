//! Times an inventory kept in an encrypted room shared by two users.
//!
//! ```sh
//! inventory_bench <crates.json> <media dir> <alice homeserver url> <bob homeserver url>
//! ```
//! `docs/inventory/benchmark/README.md` describes the data and the servers.

use std::{collections::BTreeMap, path::Path, time::{Duration, Instant}};

use anyhow::{Context, Result, ensure};
use chatcraft_core::inventory::{Inventory, Op};
use chatcraft_matrix::inventory as inv;
use futures_util::{StreamExt, TryStreamExt, stream};
use matrix_sdk::{
    Client, Room, config::SyncSettings,
    ruma::{RoomId, api::client::room::create_room::v3::{Request as Create, RoomPreset}, events::room::EncryptedFile},
};
use serde_json::{Value, json};

const QUERIES: [&str; 8] = ["hdmi", "Lötkolben", "Kamera schwarz", "Sommerfest", "transport", "kabel", "00FF", "gibtesnicht"];

async fn login(url: &str, user: &str, dir: &Path) -> Result<Client> {
    let client = Client::builder().homeserver_url(url).sqlite_store(dir, None).build().await?;
    client.matrix_auth().login_username(user, &format!("test-{user}")).initial_device_display_name("bench").await?;
    client.sync_once(SyncSettings::new()).await?;
    Ok(client)
}

async fn sync(c: &Client) -> Result<()> {
    c.sync_once(SyncSettings::new().timeout(Duration::from_millis(100))).await?;
    Ok(())
}

fn ms(t: Instant) -> f64 {
    (t.elapsed().as_secs_f64() * 1e5).round() / 100.
}

fn set(pairs: &[(&str, String)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(k, v)| ((*k).to_owned(), v.clone())).collect()
}

async fn upload_photos(room: &Room, dir: &Path) -> Result<(Vec<Value>, u64)> {
    let mut files = Vec::new();
    let mut bytes = 0;
    let mut paths: Vec<_> = std::fs::read_dir(dir)?.map(|e| e.map(|e| e.path())).collect::<Result<_, _>>()?;
    paths.sort();
    for path in paths {
        let data = std::fs::read(&path)?;
        bytes += data.len() as u64;
        files.push(json!({ "thumb": path.to_string_lossy().contains("-klein"), "file": inv::upload(room, &data).await? }));
    }
    Ok((files, bytes))
}

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let [_, data, media, url_a, url_b] = &args[..] else { anyhow::bail!("see the top of this file") };
    let crates: Vec<Value> = serde_json::from_slice(&std::fs::read(data)?)?;
    let dir = std::env::temp_dir().join(format!("inventory-bench-{}", std::process::id()));
    let mut out = json!({});

    let alice = login(url_a, "alice", &dir.join("a")).await?;
    let bob = login(url_b, "bob", &dir.join("b")).await?;
    let mut create = Create::new();
    create.preset = Some(RoomPreset::PrivateChat);
    create.invite = vec![bob.user_id().context("bob")?.to_owned()];
    let room = alice.create_room(create).await?;
    room.enable_encryption().await?;
    let id: &RoomId = room.room_id();
    bob.join_room_by_id(id).await?;
    for _ in 0..5 {
        sync(&alice).await?;
        sync(&bob).await?;
    }

    // Import: all photos, then one snapshot. Eight crates at a time.
    let t = Instant::now();
    let photos: Vec<(String, (Vec<Value>, u64))> = stream::iter(&crates)
        .map(|c| {
            let (room, code) = (&room, c["code"].as_str().unwrap_or_default());
            let dir = Path::new(media).join("crates").join(code);
            async move { anyhow::Ok((code.to_owned(), upload_photos(room, &dir).await?)) }
        })
        .buffer_unordered(8)
        .try_collect()
        .await?;
    out["upload_photos_ms"] = json!(ms(t));
    out["photo_mb"] = json!(photos.iter().map(|(_, (_, b))| b).sum::<u64>() / 1_000_000);
    let photos: BTreeMap<_, _> = photos.into_iter().collect();

    let mut inventory = Inventory::default();
    let (mut seq, now) = (0, 1_798_600_000_000);
    let mut put = |inventory: &mut Inventory, id: &str, set| {
        seq += 1;
        inventory.apply(alice.user_id().map(|u| u.as_str()).unwrap_or_default(), 100, &Op { dev: "import".into(), seq, at: now + seq, id: id.into(), set });
    };
    let s = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    for c in &crates {
        let code = s(&c["code"]);
        let tags: Vec<String> = c["tags"].as_array().context("tags")?.iter().map(s).collect();
        put(&mut inventory, &code, set(&[("name", s(&c["name"])), ("note", s(&c["description"])), ("place", s(&c["place"])), ("tags", tags.join("\n"))]));
        for (n, p) in photos[&code].0.iter().enumerate() {
            let field = if p["thumb"] == true { "thumb" } else { "photo" };
            put(&mut inventory, &format!("{code}.p{n}"), set(&[("crate", code.clone()), (field, p["file"].to_string())]));
        }
        for (n, i) in c["items"].as_array().context("items")?.iter().enumerate() {
            put(&mut inventory, &format!("{code}.{n}"), set(&[("crate", code.clone()), ("name", s(&i["name"])), ("note", s(&i["note"])), ("qty", i["quantity"].to_string())]));
        }
    }
    let t = Instant::now();
    out["snapshot_kb"] = json!(inv::publish(&room, &inventory, None).await? / 1000);
    out["publish_ms"] = json!(ms(t));

    // 50 later changes, as after a day of work.
    let t = Instant::now();
    for n in 1..=50u64 {
        let op = Op { dev: "phone".into(), seq: n, at: now + 1_000_000 + n, id: format!("{n:04X}"), set: set(&[("place", "Lkw 9".into())]) };
        inv::send_op(&room, &op).await?;
    }
    out["send_change_ms"] = json!(ms(t) / 50.);

    // Bob, on the other server, opens the inventory for the first time.
    let room_b = bob.get_room(id).context("bob's room")?;
    let mut tries = 0;
    let t = Instant::now();
    let seen = loop {
        sync(&bob).await?;
        let t = Instant::now();
        match inv::open(&room_b).await {
            Ok(Some(inv::Opened { inventory: i, .. })) if i.index().search("Lkw 9").len() == 50 => {
                out["first_open_ms"] = json!(ms(t));
                break i;
            }
            r if tries == 50 => ensure!(false, "never complete: {:?}", r.err()),
            _ => tries += 1,
        }
    };
    out["bob_caught_up_ms"] = json!(ms(t));
    ensure!(seen.len() == crates.len() * 25, "bob has {} records", seen.len());
    let t = Instant::now();
    inv::open(&room_b).await?;
    out["open_again_ms"] = json!(ms(t));
    let mut times: Vec<f64> = (0..15).map(|_| { let t = Instant::now(); std::hint::black_box(seen.index()); ms(t) }).collect();
    times.sort_by(f64::total_cmp);
    out["build_index_ms"] = json!(times[7]);

    let index = seen.index();
    out["index_text_kb"] = json!(index.text_bytes() / 1000);
    for q in QUERIES {
        let mut times: Vec<f64> = (0..201).map(|_| { let t = Instant::now(); std::hint::black_box(std::hint::black_box(&index).search(std::hint::black_box(q))); t.elapsed().as_secs_f64() * 1e3 }).collect();
        times.sort_by(f64::total_cmp);
        out["search"][q] = json!({ "ms": times[100], "p95": times[190], "crates": index.search(q) });
    }

    // Pictures: the previews of a result page with 50 crates, then one full photo.
    let files = |code: &str, thumb: bool| -> Result<Vec<EncryptedFile>> {
        let field = if thumb { "thumb" } else { "photo" };
        (0..4).filter_map(|n| seen.get(&format!("{code}.p{n}"), field)).map(|f| Ok(serde_json::from_str(f)?)).collect()
    };
    let mut thumbs = Vec::new();
    for c in &crates[..50] {
        thumbs.extend(files(c["code"].as_str().unwrap_or_default(), true)?);
    }
    out["previews"] = json!(thumbs.len());
    for name in ["previews_first_ms", "previews_again_ms"] {
        let t = Instant::now();
        let n: Vec<usize> = stream::iter(thumbs.clone()).map(|f| async { anyhow::Ok(inv::download(&room_b, f).await?.len()) }).buffer_unordered(6).try_collect().await?;
        ensure!(n.iter().all(|n| *n > 1000));
        out[name] = json!(ms(t));
    }
    let mut times = Vec::new();
    for c in &crates[100..120] {
        let code = c["code"].as_str().unwrap_or_default();
        let t = Instant::now();
        let got = inv::download(&room_b, files(code, false)?.remove(0)).await?;
        times.push(ms(t));
        let same = std::fs::read_dir(Path::new(media).join("crates").join(code))?.any(|e| e.is_ok_and(|e| std::fs::read(e.path()).is_ok_and(|d| d == got)));
        ensure!(same, "photo of {code} differs from the original");
    }
    times.sort_by(f64::total_cmp);
    out["photo_first_ms"] = json!(times[10]);

    // Bob moves a crate; how long until Alice has it?
    let mut times = Vec::new();
    for n in 1..=15u64 {
        let t = Instant::now();
        let place = format!("Halle {n}");
        inv::send_op(&room_b, &Op { dev: "bob".into(), seq: n, at: now + 2_000_000 + n, id: "0100".into(), set: set(&[("place", place.clone())]) }).await?;
        loop {
            sync(&alice).await?;
            if inv::open(&room).await?.context("gone")?.inventory.get("0100", "place") == Some(place.as_str()) {
                break;
            }
            ensure!(t.elapsed().as_secs() < 30, "change {n} never arrived");
        }
        times.push(ms(t));
    }
    times.sort_by(f64::total_cmp);
    out["change_to_other_server_ms"] = json!(times[7]);
    println!("{}", serde_json::to_string_pretty(&out)?);
    std::fs::remove_dir_all(&dir)?;
    Ok(())
}
