//! Pure conversion from Matrix event JSON to ChatCraft events.
//!
//! Working on the raw JSON (rather than typed ruma events) keeps this layer
//! tolerant of unknown fields and easy to unit test.

use serde_json::Value;

use chatcraft_core::model::{Attachment, Message, MessageKind};
use chatcraft_core::protocol::Event;

/// What a timeline event turned into.
#[derive(Debug, PartialEq)]
pub enum Converted {
    Events(Vec<Event>),
    /// A reaction; remembered so a later redaction can remove it.
    Reaction { reaction_id: String, target: String, key: String, sender: String },
    /// A redaction of `redacts`; the caller decides if it was a reaction.
    Redaction { redacts: String },
    Ignored,
}

fn s<'a>(v: &'a Value, path: &[&str]) -> Option<&'a str> {
    let mut cur = v;
    for p in path {
        cur = cur.get(p)?;
    }
    cur.as_str()
}

/// Remove the legacy rich-reply fallback (`> <@a:b> quoted` lines) from a body.
pub fn strip_reply_fallback(body: &str) -> &str {
    if !body.starts_with("> ") {
        return body;
    }
    let mut rest = body;
    while let Some(line_end) = rest.find('\n') {
        if rest.starts_with("> ") || rest.starts_with(">\n") {
            rest = &rest[line_end + 1..];
        } else {
            break;
        }
    }
    rest.trim_start_matches('\n')
}

fn attachment(content: &Value, msgtype: &str) -> Option<Attachment> {
    let name = s(content, &["filename"]).or(s(content, &["body"])).unwrap_or("file").to_owned();
    // Unencrypted media carries `url`; encrypted media carries a `file` object.
    let url = match (s(content, &["url"]), content.get("file")) {
        (Some(u), _) => u.to_owned(),
        (None, Some(file)) => format!("{}{}", crate::ENCRYPTED_MEDIA_PREFIX, file),
        _ => return None,
    };
    let info = content.get("info");
    let num = |k: &str| info.and_then(|i| i.get(k)).and_then(Value::as_u64);
    Some(match msgtype {
        "m.image" | "m.sticker" => Attachment::Image {
            name,
            url,
            width: num("w").map(|w| w as u32),
            height: num("h").map(|h| h as u32),
        },
        "m.video" => Attachment::Video { name, url },
        "m.audio" => Attachment::Audio { name, url },
        _ => Attachment::File { name, url, size: num("size") },
    })
}

/// Convert a sync/timeline event for `room_id`.
pub fn convert(room_id: &str, ev: &Value) -> Converted {
    let Some(ty) = s(ev, &["type"]) else { return Converted::Ignored };
    let Some(id) = s(ev, &["event_id"]) else { return Converted::Ignored };
    let sender = s(ev, &["sender"]).unwrap_or_default().to_owned();
    let ts = ev.get("origin_server_ts").and_then(Value::as_u64).unwrap_or(0);
    let content = ev.get("content").cloned().unwrap_or(Value::Null);
    let txn_id = s(ev, &["unsigned", "transaction_id"]).map(str::to_owned);
    let redacted = ev.get("unsigned").and_then(|u| u.get("redacted_because")).is_some();

    let mut msg = Message::text(id, room_id, &sender, ts, "");
    msg.txn_id = txn_id;

    match ty {
        "m.room.message" | "m.sticker" => {
            if redacted || content.as_object().is_none_or(|o| o.is_empty()) {
                msg.redacted = true;
                return Converted::Events(vec![Event::MessageUpsert(msg)]);
            }
            let rel = content.get("m.relates_to");
            let rel_type = rel.and_then(|r| s(r, &["rel_type"]));
            if rel_type == Some("m.replace") {
                let target = rel.and_then(|r| s(r, &["event_id"])).unwrap_or_default();
                let body = s(&content, &["m.new_content", "body"])
                    .or(s(&content, &["body"]).map(|b| b.strip_prefix("* ").unwrap_or(b)))
                    .unwrap_or_default();
                return Converted::Events(vec![Event::Edited {
                    channel: room_id.to_owned(),
                    message: target.to_owned(),
                    body: body.to_owned(),
                }]);
            }
            let msgtype = if ty == "m.sticker" { "m.sticker" } else { s(&content, &["msgtype"]).unwrap_or("m.text") };
            msg.kind = match msgtype {
                "m.emote" => MessageKind::Emote,
                "m.notice" | "m.server_notice" => MessageKind::Notice,
                _ => MessageKind::Text,
            };
            let reply_to = rel.and_then(|r| s(r, &["m.in_reply_to", "event_id"]));
            let falling_back = rel.and_then(|r| r.get("is_falling_back")).and_then(Value::as_bool).unwrap_or(false);
            if rel_type == Some("m.thread") {
                msg.thread_root = rel.and_then(|r| s(r, &["event_id"])).map(str::to_owned);
                if !falling_back {
                    msg.reply_to = reply_to.map(str::to_owned);
                }
            } else {
                msg.reply_to = reply_to.map(str::to_owned);
            }
            let body = s(&content, &["body"]).unwrap_or_default();
            msg.body = if msg.reply_to.is_some() { strip_reply_fallback(body) } else { body }.to_owned();
            if matches!(msgtype, "m.image" | "m.file" | "m.video" | "m.audio" | "m.sticker") {
                msg.attachment = attachment(&content, msgtype);
                // The body of a media message is usually just its file name.
                if msg.attachment.as_ref().is_some_and(|a| a.name() == msg.body) {
                    msg.body.clear();
                }
            }
            Converted::Events(vec![Event::MessageUpsert(msg)])
        }
        "m.room.encrypted" => {
            msg.kind = MessageKind::Notice;
            msg.body = "🔒 Unable to decrypt this message yet. Verify this device to read history.".into();
            Converted::Events(vec![Event::MessageUpsert(msg)])
        }
        "m.reaction" => {
            let rel = content.get("m.relates_to");
            match (rel.and_then(|r| s(r, &["event_id"])), rel.and_then(|r| s(r, &["key"]))) {
                (Some(target), Some(key)) if !redacted => Converted::Reaction {
                    reaction_id: id.to_owned(),
                    target: target.to_owned(),
                    key: key.to_owned(),
                    sender,
                },
                _ => Converted::Ignored,
            }
        }
        "m.room.redaction" => {
            let redacts = s(ev, &["redacts"]).or(s(&content, &["redacts"]));
            match redacts {
                Some(r) => Converted::Redaction { redacts: r.to_owned() },
                None => Converted::Ignored,
            }
        }
        "m.room.member" => {
            let target = s(ev, &["state_key"]).unwrap_or(&sender);
            let name = s(&content, &["displayname"]).unwrap_or(target);
            let prev = s(ev, &["unsigned", "prev_content", "membership"]);
            let prev_name = s(ev, &["unsigned", "prev_content", "displayname"]);
            // Texts never name the actor: the UI puts the sender's display name in
            // front, so a raw user id never shows and names aren't repeated.
            let text = match (s(&content, &["membership"]), prev) {
                (Some("join"), Some("join")) => match prev_name {
                    Some(p) if p != name => format!("changed their name from {p}"),
                    _ => return Converted::Ignored, // avatar change etc.
                },
                (Some("join"), _) => "joined".to_owned(),
                (Some("invite"), _) => format!("invited {name}"),
                (Some("leave"), Some("invite")) if target == sender => "declined the invite".to_owned(),
                (Some("leave"), _) if target == sender => "left".to_owned(),
                (Some("leave"), _) => format!("removed {}", prev_name.unwrap_or(name)),
                (Some("ban"), _) => format!("banned {}", prev_name.unwrap_or(name)),
                (Some("knock"), _) => "asked to join".to_owned(),
                _ => return Converted::Ignored,
            };
            msg.kind = MessageKind::System;
            msg.body = text;
            Converted::Events(vec![Event::MessageUpsert(msg)])
        }
        "m.room.topic" => system(msg, format!("changed the topic to \"{}\"", s(&content, &["topic"]).unwrap_or(""))),
        "m.room.name" => system(msg, format!("renamed the channel to \"{}\"", s(&content, &["name"]).unwrap_or(""))),
        "m.room.create" => system(msg, "created this channel".into()),
        "m.room.encryption" => system(msg, "enabled end-to-end encryption".into()),
        "m.room.pinned_events" => system(msg, "updated the pinned messages".into()),
        _ => Converted::Ignored,
    }
}

fn system(mut msg: Message, body: String) -> Converted {
    msg.kind = MessageKind::System;
    msg.body = body;
    Converted::Events(vec![Event::MessageUpsert(msg)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn one(v: Value) -> Message {
        match convert("!r:x", &v) {
            Converted::Events(mut e) => match e.remove(0) {
                Event::MessageUpsert(m) => m,
                other => panic!("{other:?}"),
            },
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn text_reply_thread() {
        let m = one(json!({
            "type": "m.room.message", "event_id": "$2", "sender": "@a:x", "origin_server_ts": 5,
            "content": {"msgtype": "m.text", "body": "> <@b:x> hi\n\nhello back",
                        "m.relates_to": {"m.in_reply_to": {"event_id": "$1"}}},
            "unsigned": {"transaction_id": "t1"}
        }));
        assert_eq!(m.body, "hello back");
        assert_eq!(m.reply_to.as_deref(), Some("$1"));
        assert_eq!(m.txn_id.as_deref(), Some("t1"));

        let t = one(json!({
            "type": "m.room.message", "event_id": "$3", "sender": "@a:x", "origin_server_ts": 6,
            "content": {"msgtype": "m.emote", "body": "waves",
                        "m.relates_to": {"rel_type": "m.thread", "event_id": "$1", "is_falling_back": true,
                                         "m.in_reply_to": {"event_id": "$2"}}}
        }));
        assert_eq!(t.thread_root.as_deref(), Some("$1"));
        assert_eq!(t.reply_to, None);
        assert_eq!(t.kind, MessageKind::Emote);
    }

    #[test]
    fn edit_reaction_redaction() {
        let e = convert("!r:x", &json!({
            "type": "m.room.message", "event_id": "$9", "sender": "@a:x", "origin_server_ts": 1,
            "content": {"msgtype": "m.text", "body": "* fixed",
                        "m.new_content": {"msgtype": "m.text", "body": "fixed"},
                        "m.relates_to": {"rel_type": "m.replace", "event_id": "$1"}}
        }));
        assert_eq!(e, Converted::Events(vec![Event::Edited { channel: "!r:x".into(), message: "$1".into(), body: "fixed".into() }]));

        let r = convert("!r:x", &json!({
            "type": "m.reaction", "event_id": "$r", "sender": "@a:x", "origin_server_ts": 1,
            "content": {"m.relates_to": {"rel_type": "m.annotation", "event_id": "$1", "key": "👍"}}
        }));
        assert!(matches!(r, Converted::Reaction { ref key, .. } if key == "👍"));

        let d = convert("!r:x", &json!({
            "type": "m.room.redaction", "event_id": "$d", "sender": "@a:x", "origin_server_ts": 1,
            "content": {"redacts": "$r"}
        }));
        assert_eq!(d, Converted::Redaction { redacts: "$r".into() });
    }

    #[test]
    fn media_and_members() {
        let m = one(json!({
            "type": "m.room.message", "event_id": "$i", "sender": "@a:x", "origin_server_ts": 1,
            "content": {"msgtype": "m.image", "body": "cat.png", "url": "mxc://x/abc", "info": {"w": 10, "h": 20}}
        }));
        assert_eq!(m.body, "");
        assert!(matches!(m.attachment, Some(Attachment::Image { width: Some(10), .. })));

        let j = one(json!({
            "type": "m.room.member", "event_id": "$m", "sender": "@a:x", "state_key": "@a:x",
            "origin_server_ts": 1, "content": {"membership": "join", "displayname": "Alice"}
        }));
        assert_eq!(j.body, "joined");
        assert_eq!(j.kind, MessageKind::System);
    }

    #[test]
    fn fallback_stripping() {
        assert_eq!(strip_reply_fallback("plain"), "plain");
        assert_eq!(strip_reply_fallback("> <@a:b> q\n> more\n\nanswer"), "answer");
    }
}
