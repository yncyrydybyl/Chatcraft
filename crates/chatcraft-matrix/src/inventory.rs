//! Carries a [`chatcraft_core::inventory::Inventory`] through an encrypted room.
//!
//! Changes are encrypted events. A snapshot is an encrypted file whose key is
//! in an encrypted event. A state event, readable by the server, holds nothing
//! but the id of the newest snapshot event.

use std::io::{Cursor, Read, Write};

use anyhow::{Context, Result, bail, ensure};
use chatcraft_core::inventory::{Inventory, Op};
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use matrix_sdk::{
    Room,
    media::{MediaFormat, MediaRequestParameters},
    room::MessagesOptions,
    ruma::{
        OwnedEventId, UInt,
        api::client::state::get_state_event_for_key::v3::Request as GetState,
        events::room::{EncryptedFile, MediaSource, power_levels::UserPowerLevel},
    },
};
use serde_json::{Value, json};

const OP: &str = "org.chatcraft.inventory.op";
const SNAPSHOT: &str = "org.chatcraft.inventory.snapshot";
const LATEST: &str = "org.chatcraft.inventory.latest";
/// Writing a snapshot needs the level of a keeper.
const KEEPER: i64 = 50;
/// Refuse to unpack more than this, whatever the file claims.
const MAX_UNPACKED: u64 = 512 * 1024 * 1024;

pub async fn send_op(room: &Room, op: &Op) -> Result<()> {
    ensure_encrypted(room).await?;
    room.send_raw(OP, serde_json::to_value(op)?).await?;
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
pub async fn publish(room: &Room, inventory: &Inventory) -> Result<usize> {
    ensure_encrypted(room).await?;
    let mut gz = GzEncoder::new(Vec::new(), Compression::fast());
    gz.write_all(&serde_json::to_vec(inventory)?)?;
    let bytes = gz.finish()?;
    let file = upload(room, &bytes).await?;
    let sent = room.send_raw(SNAPSHOT, json!({ "file": file })).await?;
    room.send_state_event_raw(LATEST, "", json!({ "event_id": sent.response.event_id })).await?;
    Ok(bytes.len())
}

/// Load the newest snapshot and every change after it.
pub async fn open(room: &Room) -> Result<Inventory> {
    let request = GetState::new(room.room_id().to_owned(), LATEST.into(), String::new());
    let pointer: Value = serde_json::from_str(room.client().send(request).await?.into_content().json().get())?;
    let snapshot: OwnedEventId = pointer["event_id"].as_str().context("bad snapshot pointer")?.try_into()?;

    let event = room.event(&snapshot, None).await?;
    // The server could insert unencrypted events under anyone's name.
    ensure!(event.encryption_info().is_some(), "cannot read the snapshot: not encrypted, or no key for it on this device");
    let event: Value = event.raw().deserialize_as_unchecked()?;
    if event["type"] != SNAPSHOT {
        bail!("the snapshot pointer leads to something else");
    }
    let sender = event["sender"].as_str().unwrap_or_default();
    ensure!(level(room, sender).await? >= KEEPER, "snapshot by {sender}, who is not a keeper");
    let packed = download(room, serde_json::from_value(event["content"]["file"].clone())?).await?;
    let mut plain = Vec::new();
    GzDecoder::new(&packed[..]).take(MAX_UNPACKED).read_to_end(&mut plain)?;
    let mut inventory: Inventory = serde_json::from_slice(&plain)?;

    let mut from = None;
    loop {
        let mut options = MessagesOptions::backward();
        options.from = from;
        options.limit = UInt::from(100u32);
        let page = room.messages(options).await?;
        for event in &page.chunk {
            if event.event_id() == Some(&*snapshot) {
                return Ok(inventory);
            }
            if event.encryption_info().is_none() {
                continue;
            }
            let event: Value = event.raw().deserialize_as_unchecked()?;
            if event["type"] != OP {
                continue;
            }
            // A broken change must not make the inventory unreadable.
            let Ok(op) = serde_json::from_value::<Op>(event["content"].clone()) else { continue };
            let sender = event["sender"].as_str().unwrap_or_default();
            inventory.apply(sender, level(room, sender).await?, &op);
        }
        from = page.end;
        ensure!(from.is_some(), "the snapshot is not in the room history");
    }
}

async fn level(room: &Room, user: &str) -> Result<i64> {
    let user = matrix_sdk::ruma::UserId::parse(user)?;
    Ok(match room.get_user_power_level(&user).await? {
        UserPowerLevel::Int(n) => n.into(),
        _ => i64::MAX,
    })
}

async fn ensure_encrypted(room: &Room) -> Result<()> {
    ensure!(room.latest_encryption_state().await?.is_encrypted(), "refusing to write inventory to an unencrypted room");
    Ok(())
}
