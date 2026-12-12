//! A compact emoji table for the picker and `:shortcode:` expansion.

pub struct Category {
    pub name: &'static str,
    pub icon: &'static str,
    pub emoji: &'static [(&'static str, &'static str)],
}

pub const CATEGORIES: &[Category] = &[
    Category {
        name: "People",
        icon: "😀",
        emoji: &[
            ("😀", "grinning"), ("😃", "smiley"), ("😄", "smile"), ("😁", "grin"), ("😆", "laughing"),
            ("😅", "sweat_smile"), ("😂", "joy"), ("🤣", "rofl"), ("🙂", "slight_smile"), ("🙃", "upside_down"),
            ("😉", "wink"), ("😊", "blush"), ("😇", "innocent"), ("🥰", "smiling_hearts"), ("😍", "heart_eyes"),
            ("🤩", "star_struck"), ("😘", "kiss"), ("😋", "yum"), ("😛", "tongue"), ("😜", "winking_tongue"),
            ("🤪", "zany"), ("🤔", "thinking"), ("🤨", "raised_eyebrow"), ("😐", "neutral"), ("😑", "expressionless"),
            ("😶", "no_mouth"), ("🙄", "eyeroll"), ("😏", "smirk"), ("😬", "grimace"), ("😌", "relieved"),
            ("😴", "sleeping"), ("🤯", "mind_blown"), ("🥳", "partying"), ("😎", "sunglasses"), ("🤓", "nerd"),
            ("😕", "confused"), ("😟", "worried"), ("😮", "open_mouth"), ("😲", "astonished"), ("🥺", "pleading"),
            ("😢", "cry"), ("😭", "sob"), ("😱", "scream"), ("😤", "triumph"), ("😡", "rage"),
            ("🤬", "cursing"), ("😈", "smiling_imp"), ("💀", "skull"), ("🤡", "clown"), ("👻", "ghost"),
            ("👽", "alien"), ("🤖", "robot"), ("👋", "wave"), ("🤚", "raised_hand"), ("👌", "ok_hand"),
            ("✌️", "v"), ("🤞", "crossed_fingers"), ("🤙", "call_me"), ("👈", "point_left"), ("👉", "point_right"),
            ("👆", "point_up"), ("👇", "point_down"), ("👍", "thumbsup"), ("👎", "thumbsdown"), ("✊", "fist"),
            ("👏", "clap"), ("🙌", "raised_hands"), ("🙏", "pray"), ("💪", "muscle"), ("🫡", "salute"),
            ("👀", "eyes"), ("🧠", "brain"),
        ],
    },
    Category {
        name: "Nature",
        icon: "🐸",
        emoji: &[
            ("🐶", "dog"), ("🐱", "cat"), ("🦊", "fox"), ("🐻", "bear"), ("🐼", "panda"), ("🐸", "frog"),
            ("🐙", "octopus"), ("🦀", "crab"), ("🐢", "turtle"), ("🦉", "owl"), ("🐝", "bee"), ("🦋", "butterfly"),
            ("🌵", "cactus"), ("🌲", "evergreen"), ("🌸", "cherry_blossom"), ("🌻", "sunflower"), ("🍄", "mushroom"),
            ("🌙", "moon"), ("⭐", "star"), ("🌟", "star2"), ("☀️", "sunny"), ("🌈", "rainbow"), ("❄️", "snowflake"),
            ("🔥", "fire"), ("💧", "droplet"), ("🌊", "ocean"),
        ],
    },
    Category {
        name: "Food",
        icon: "🍕",
        emoji: &[
            ("🍎", "apple"), ("🍋", "lemon"), ("🍌", "banana"), ("🍉", "watermelon"), ("🍓", "strawberry"),
            ("🥑", "avocado"), ("🌶️", "hot_pepper"), ("🍞", "bread"), ("🧀", "cheese"), ("🍕", "pizza"),
            ("🍔", "hamburger"), ("🌮", "taco"), ("🍜", "ramen"), ("🍣", "sushi"), ("🍩", "doughnut"),
            ("🍪", "cookie"), ("🎂", "birthday"), ("☕", "coffee"), ("🍵", "tea"), ("🍺", "beer"), ("🧃", "juice"),
        ],
    },
    Category {
        name: "Activity",
        icon: "🎮",
        emoji: &[
            ("⚽", "soccer"), ("🏀", "basketball"), ("🎾", "tennis"), ("🎯", "dart"), ("🎮", "video_game"),
            ("🎲", "game_die"), ("🧩", "jigsaw"), ("🎨", "art"), ("🎬", "clapper"), ("🎧", "headphones"),
            ("🎸", "guitar"), ("🎹", "piano"), ("🏆", "trophy"), ("🥇", "first_place"), ("🎉", "tada"),
            ("🎊", "confetti"), ("🎁", "gift"), ("🎈", "balloon"),
        ],
    },
    Category {
        name: "Objects",
        icon: "💡",
        emoji: &[
            ("💻", "computer"), ("⌨️", "keyboard"), ("🖥️", "desktop"), ("📱", "phone"), ("💾", "floppy"),
            ("📷", "camera"), ("💡", "bulb"), ("🔧", "wrench"), ("🔨", "hammer"), ("⚙️", "gear"), ("🧲", "magnet"),
            ("🔒", "lock"), ("🔑", "key"), ("📌", "pushpin"), ("📎", "paperclip"), ("✏️", "pencil"), ("📝", "memo"),
            ("📚", "books"), ("📦", "package"), ("🚀", "rocket"), ("⏰", "alarm"), ("🧪", "test_tube"), ("🐛", "bug"),
        ],
    },
    Category {
        name: "Symbols",
        icon: "❤️",
        emoji: &[
            ("❤️", "heart"), ("🧡", "orange_heart"), ("💛", "yellow_heart"), ("💚", "green_heart"),
            ("💙", "blue_heart"), ("💜", "purple_heart"), ("🖤", "black_heart"), ("💔", "broken_heart"),
            ("💯", "100"), ("✅", "white_check_mark"), ("✔️", "heavy_check_mark"), ("❌", "x"), ("⚠️", "warning"),
            ("❓", "question"), ("❗", "exclamation"), ("➕", "plus"), ("➖", "minus"), ("✨", "sparkles"),
            ("💤", "zzz"), ("💬", "speech_balloon"), ("🆗", "ok"), ("🆕", "new"), ("🔴", "red_circle"),
            ("🟢", "green_circle"), ("⬆️", "arrow_up"), ("⬇️", "arrow_down"),
        ],
    },
];

pub fn lookup(shortcode: &str) -> Option<&'static str> {
    CATEGORIES.iter().flat_map(|c| c.emoji.iter()).find(|(_, n)| *n == shortcode).map(|(e, _)| *e)
}

pub fn search(query: &str) -> Vec<(&'static str, &'static str)> {
    let q = query.trim().trim_matches(':').to_lowercase();
    CATEGORIES.iter().flat_map(|c| c.emoji.iter().copied()).filter(|(_, n)| n.contains(&q)).collect()
}

/// Replace `:shortcode:` occurrences outside code spans with emoji.
pub fn expand_shortcodes(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_code = false;
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if c == '`' {
            in_code = !in_code;
        }
        if c == ':' && !in_code
            && let Some(end) = rest[1..].find(':') {
                let code = &rest[1..1 + end];
                if !code.is_empty() && code.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                    && let Some(e) = lookup(code) {
                        out.push_str(e);
                        rest = &rest[end + 2..];
                        continue;
                    }
            }
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcodes() {
        assert_eq!(expand_shortcodes("ship it :rocket: :nope: `:fire:`"), "ship it 🚀 :nope: `:fire:`");
        assert_eq!(expand_shortcodes("time 10:30:00"), "time 10:30:00");
        assert_eq!(lookup("crab"), Some("🦀"));
        assert!(search("heart").len() >= 8);
    }
}
