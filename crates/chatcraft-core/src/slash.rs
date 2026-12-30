//! Slash commands typed into the composer.

use crate::model::{ChannelKind, MessageKind, Presence};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Slash {
    /// Send a message (possibly transformed, e.g. `/shrug`).
    Say { body: String, kind: MessageKind },
    Join(String),
    Leave,
    Nick(String),
    Topic(String),
    Invite(String),
    Kick { user: String, reason: Option<String> },
    Ban { user: String, reason: Option<String> },
    Dm(String),
    CreateChannel { name: String, kind: ChannelKind },
    Status(Presence),
    /// Open the inventory, optionally with a search.
    Inventory(String),
    /// Move a crate to another place.
    Move { id: String, place: String },
    Help,
    Unknown(String),
}

pub struct SlashSpec {
    pub name: &'static str,
    pub args: &'static str,
    pub help: &'static str,
}

pub const COMMANDS: &[SlashSpec] = &[
    SlashSpec { name: "me", args: "<action>", help: "Send an emote" },
    SlashSpec { name: "shrug", args: "[text]", help: "Append ¯\\_(ツ)_/¯" },
    SlashSpec { name: "tableflip", args: "[text]", help: "Append (╯°□°)╯︵ ┻━┻" },
    SlashSpec { name: "spoiler", args: "<text>", help: "Send text hidden behind a spoiler" },
    SlashSpec { name: "join", args: "<#alias:server>", help: "Join a channel or server" },
    SlashSpec { name: "leave", args: "", help: "Leave the current channel" },
    SlashSpec { name: "nick", args: "<name>", help: "Change your display name" },
    SlashSpec { name: "topic", args: "<topic>", help: "Set the channel topic" },
    SlashSpec { name: "invite", args: "<@user:server>", help: "Invite someone here" },
    SlashSpec { name: "kick", args: "<@user:server> [reason]", help: "Remove someone from the channel" },
    SlashSpec { name: "ban", args: "<@user:server> [reason]", help: "Ban someone from the channel" },
    SlashSpec { name: "dm", args: "<@user:server>", help: "Open a direct message" },
    SlashSpec { name: "create", args: "<name>", help: "Create a text channel in this server" },
    SlashSpec { name: "voice", args: "<name>", help: "Create a voice channel in this server" },
    SlashSpec { name: "status", args: "online|idle|dnd|invisible", help: "Set your presence" },
    SlashSpec { name: "inventory", args: "[search]", help: "Open this channel's crates" },
    SlashSpec { name: "move", args: "<crate> <place>", help: "Record where a crate is now" },
    SlashSpec { name: "help", args: "", help: "List commands" },
];

/// Commands whose name starts with the typed prefix (for autocomplete).
pub fn suggestions(input: &str) -> Vec<&'static SlashSpec> {
    let Some(prefix) = input.strip_prefix('/') else { return Vec::new() };
    if prefix.contains(' ') {
        return Vec::new();
    }
    COMMANDS.iter().filter(|c| c.name.starts_with(prefix)).collect()
}

/// Parse composer input. Returns `None` for ordinary messages.
pub fn parse(input: &str) -> Option<Slash> {
    let input = input.trim();
    let rest = input.strip_prefix('/')?;
    // `//text` escapes a leading slash.
    if rest.starts_with('/') {
        return Some(Slash::Say { body: rest.to_owned(), kind: MessageKind::Text });
    }
    let (cmd, arg) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
    let arg = arg.trim();
    let user_and_reason = |arg: &str| {
        let (u, r) = arg.split_once(char::is_whitespace).unwrap_or((arg, ""));
        (u.to_owned(), (!r.trim().is_empty()).then(|| r.trim().to_owned()))
    };
    let say = |body: String| Slash::Say { body, kind: MessageKind::Text };
    Some(match cmd {
        "me" if !arg.is_empty() => Slash::Say { body: arg.to_owned(), kind: MessageKind::Emote },
        "shrug" => say(join(arg, "¯\\\\\\_(ツ)\\_/¯")),
        "tableflip" => say(join(arg, "(╯°□°)╯︵ ┻━┻")),
        "spoiler" if !arg.is_empty() => say(format!("||{arg}||")),
        "join" if !arg.is_empty() => Slash::Join(arg.to_owned()),
        "leave" | "part" => Slash::Leave,
        "nick" if !arg.is_empty() => Slash::Nick(arg.to_owned()),
        "topic" => Slash::Topic(arg.to_owned()),
        "invite" if !arg.is_empty() => Slash::Invite(arg.to_owned()),
        "kick" if !arg.is_empty() => {
            let (user, reason) = user_and_reason(arg);
            Slash::Kick { user, reason }
        }
        "ban" if !arg.is_empty() => {
            let (user, reason) = user_and_reason(arg);
            Slash::Ban { user, reason }
        }
        "dm" | "msg" if !arg.is_empty() => Slash::Dm(arg.to_owned()),
        "create" if !arg.is_empty() => Slash::CreateChannel { name: arg.to_owned(), kind: ChannelKind::Text },
        "voice" if !arg.is_empty() => Slash::CreateChannel { name: arg.to_owned(), kind: ChannelKind::Voice },
        "status" => match arg {
            "online" => Slash::Status(Presence::Online),
            "idle" | "away" => Slash::Status(Presence::Idle),
            "dnd" => Slash::Status(Presence::DoNotDisturb),
            "invisible" | "offline" => Slash::Status(Presence::Offline),
            _ => Slash::Unknown(input.to_owned()),
        },
        "inventory" | "inv" => Slash::Inventory(arg.to_owned()),
        "move" if arg.contains(char::is_whitespace) => {
            let (id, place) = arg.split_once(char::is_whitespace).unwrap_or_default();
            Slash::Move { id: id.to_uppercase(), place: place.trim().to_owned() }
        }
        "help" | "?" => Slash::Help,
        _ => Slash::Unknown(input.to_owned()),
    })
}

fn join(arg: &str, suffix: &str) -> String {
    if arg.is_empty() { suffix.to_owned() } else { format!("{arg} {suffix}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        assert_eq!(parse("hello"), None);
        assert_eq!(parse("/me waves"), Some(Slash::Say { body: "waves".into(), kind: MessageKind::Emote }));
        assert_eq!(parse("/join #rust:matrix.org"), Some(Slash::Join("#rust:matrix.org".into())));
        assert_eq!(
            parse("/kick @a:x being rude"),
            Some(Slash::Kick { user: "@a:x".into(), reason: Some("being rude".into()) })
        );
        assert_eq!(parse("/ban @a:x"), Some(Slash::Ban { user: "@a:x".into(), reason: None }));
        assert_eq!(parse("//not a command"), Some(Slash::Say { body: "/not a command".into(), kind: MessageKind::Text }));
        assert_eq!(parse("/status dnd"), Some(Slash::Status(Presence::DoNotDisturb)));
        assert_eq!(parse("/inv hdmi"), Some(Slash::Inventory("hdmi".into())));
        assert_eq!(parse("/move 00a3 Hall 3"), Some(Slash::Move { id: "00A3".into(), place: "Hall 3".into() }));
        assert!(matches!(parse("/move 00a3"), Some(Slash::Unknown(_))));
        assert!(matches!(parse("/wat"), Some(Slash::Unknown(_))));
        assert!(matches!(parse("/me"), Some(Slash::Unknown(_))));
    }

    #[test]
    fn shrug_renders_literally() {
        let Some(Slash::Say { body, .. }) = parse("/shrug ok") else { panic!() };
        let plain = crate::markdown::plain(&body);
        assert_eq!(plain, "ok ¯\\_(ツ)_/¯");
    }

    #[test]
    fn autocomplete() {
        let s: Vec<_> = suggestions("/s").iter().map(|c| c.name).collect();
        assert_eq!(s, ["shrug", "spoiler", "status"]);
        assert!(suggestions("/me x").is_empty());
    }
}
