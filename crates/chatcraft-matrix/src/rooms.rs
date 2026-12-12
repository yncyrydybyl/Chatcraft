//! Map the client's rooms onto servers, categories and channels.

use std::collections::{HashMap, HashSet};

use matrix_sdk::{Client, Room, RoomState, ruma::events::StateEventType};
use serde_json::Value;

use chatcraft_core::model::*;

pub struct Snapshot {
    pub servers: Vec<Server>,
    pub channels: Vec<Channel>,
}

/// A space's children as (room id, order).
async fn space_children(room: &Room) -> Vec<(String, String)> {
    let Ok(events) = room.get_state_events(StateEventType::SpaceChild).await else { return Vec::new() };
    let mut out = Vec::new();
    for raw in events {
        let json = match &raw {
            matrix_sdk::deserialized_responses::RawAnySyncOrStrippedState::Sync(r) => r.json().get().to_owned(),
            matrix_sdk::deserialized_responses::RawAnySyncOrStrippedState::Stripped(r) => r.json().get().to_owned(),
        };
        let Ok(v) = serde_json::from_str::<Value>(&json) else { continue };
        let Some(child) = v.get("state_key").and_then(Value::as_str) else { continue };
        // An empty `via` means the child was removed.
        let live = v.pointer("/content/via").and_then(Value::as_array).is_some_and(|a| !a.is_empty());
        if live {
            let order = v.pointer("/content/order").and_then(Value::as_str).unwrap_or("").to_owned();
            out.push((child.to_owned(), order));
        }
    }
    out
}

fn room_name(room: &Room) -> String {
    room.cached_display_name()
        .map(|n| n.to_string())
        .or_else(|| room.name())
        .unwrap_or_else(|| room.room_id().to_string())
}

pub async fn snapshot(client: &Client) -> Snapshot {
    let rooms: Vec<Room> = client
        .rooms()
        .into_iter()
        .filter(|r| matches!(r.state(), RoomState::Joined | RoomState::Invited))
        .collect();

    let spaces: Vec<&Room> = rooms.iter().filter(|r| r.is_space()).collect();
    let mut children: HashMap<String, Vec<(String, String)>> = HashMap::new();
    for s in &spaces {
        children.insert(s.room_id().to_string(), space_children(s).await);
    }
    let space_ids: HashSet<String> = spaces.iter().map(|s| s.room_id().to_string()).collect();
    let child_of: HashMap<String, (String, String)> = children
        .iter()
        .flat_map(|(parent, kids)| kids.iter().map(move |(k, o)| (k.clone(), (parent.clone(), o.clone()))))
        .collect();

    // Top-level spaces are servers; spaces inside them are categories.
    let top_level = |id: &str| -> String {
        let mut cur = id.to_owned();
        let mut guard = 0;
        while let Some((p, _)) = child_of.get(&cur) {
            if !space_ids.contains(p) || guard > 8 {
                break;
            }
            cur = p.clone();
            guard += 1;
        }
        cur
    };

    let mut servers = Vec::new();
    for s in &spaces {
        let id = s.room_id().to_string();
        if top_level(&id) != id {
            continue;
        }
        let mut categories: Vec<(String, Category)> = children
            .get(&id)
            .into_iter()
            .flatten()
            .filter(|(c, _)| space_ids.contains(c))
            .map(|(c, order)| {
                let name = rooms.iter().find(|r| r.room_id().as_str() == c).map(room_name).unwrap_or_default();
                (order.clone(), Category { id: c.clone(), name })
            })
            .collect();
        categories.sort_by(|a, b| (&a.0, &a.1.name).cmp(&(&b.0, &b.1.name)));
        servers.push(Server {
            id,
            name: room_name(s),
            avatar_url: s.avatar_url().map(|u| u.to_string()),
            topic: s.topic(),
            categories: categories.into_iter().map(|(_, c)| c).collect(),
        });
    }

    let mut channels = Vec::new();
    for r in rooms.iter().filter(|r| !r.is_space()) {
        let id = r.room_id().to_string();
        let mut c = Channel::new(&id, room_name(r));
        c.topic = r.topic();
        // Unknown right after a join until the state syncs; the join commands
        // fetch it first (see `Backend::learn_encryption`). Never fetch it here:
        // this also runs inside the sync callback, where that would deadlock.
        c.encrypted = r.encryption_state().is_encrypted();
        c.invited = r.state() == RoomState::Invited;
        let counts = r.unread_notification_counts();
        c.unread = counts.notification_count as u32;
        c.mentions = counts.highlight_count as u32;
        c.pinned = r.pinned_event_ids().unwrap_or_default().into_iter().map(|e| e.to_string()).collect();
        c.last_activity = r.recency_stamp().map(u64::from).unwrap_or(0);
        if r.room_type().is_some_and(|t| t.to_string() == "org.matrix.msc3417.call") {
            c.kind = ChannelKind::Voice;
        }
        if let Some((parent, order)) = child_of.get(&id) {
            let server = top_level(parent);
            c.server = Some(server.clone());
            c.order = order.clone();
            if parent != &server {
                c.category = Some(parent.clone());
            }
        } else if r.is_direct().await.unwrap_or(false) {
            c.kind = ChannelKind::Direct;
            c.dm_user = r.direct_targets().into_iter().next().map(|t| t.to_string());
        }
        channels.push(c);
    }
    Snapshot { servers, channels }
}
