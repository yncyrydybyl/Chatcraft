//! An inventory that lives only in a Matrix room.
//!
//! ```text
//! Inventory   crate number  -> Crate          "0001"
//! Crate       part          -> Record         "" is the crate, "07" an item or photo
//! Record      a few fields  -> value, time, author
//! ```
//!
//! Every change is a small [`Op`] on one record, named "0001" or "0001.07".
//! Each field remembers when it was last changed and the later change wins, so
//! ops may arrive late, twice or in any order. Crates are shared between
//! copies ([`Arc`]), so a change copies and indexes one crate, not all.
//! See `docs/inventory/matrix-store/README.md`.

use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _};

/// All fields, and the power level needed to change them. Readers enforce
/// this, because the server cannot look inside encrypted events. Snapshots
/// store the position in this list: only ever add at the end.
const FIELDS: [(&str, i64); 9] =
    [("place", 0), ("holder", 0), ("name", 50), ("note", 50), ("qty", 50), ("tags", 50), ("deleted", 50), ("photo", 50), ("thumb", 50)];

fn field_number(name: &str) -> Option<u8> {
    FIELDS.iter().position(|(n, _)| *n == name).map(|n| n as u8)
}

/// Types of the Matrix events that carry an inventory. Changes and snapshots
/// also relate to the room's `m.room.create` event, with their own type as the
/// kind of relation: a widget can list relations, but not the history.
pub mod events {
    pub const OP: &str = "org.chatcraft.inventory.op";
    pub const SNAPSHOT: &str = "org.chatcraft.inventory.snapshot";
    /// State event with the id of the newest snapshot.
    pub const LATEST: &str = "org.chatcraft.inventory.latest";
    /// Sent by a device without the key: "please write a snapshot I can read".
    pub const NEED: &str = "org.chatcraft.inventory.need";
    /// Prefix of the address of an encrypted file; its `file` JSON follows.
    pub const ENCRYPTED_FILE: &str = "mxc-encrypted:";
    /// Write a new snapshot after this many events, so opening stays quick.
    pub const SNAPSHOT_AFTER: usize = 300;
}

/// Level from which someone may change everything and write snapshots.
pub const KEEPER: i64 = 50;

/// New values for some fields of one record, before it becomes an [`Op`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
    pub id: String,
    pub set: BTreeMap<String, String>,
}

impl Change {
    pub fn new(id: impl Into<String>, set: &[(&str, &str)]) -> Self {
        Change { id: id.into(), set: set.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect() }
    }
}

/// What a backend knows about the inventory of a channel.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InventoryState {
    /// This channel has no inventory yet.
    Missing { can_create: bool },
    Ready {
        inventory: Arc<Inventory>,
        /// May this user change everything, or only move crates?
        keeper: bool,
        /// Something the user should know, such as unreadable changes.
        warning: Option<String>,
    },
    Failed(String),
}

/// One change to one record: a crate, or an item or photo in a crate.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Op {
    /// Device that made the change.
    pub dev: String,
    /// Running number per device, starting at 1. Reveals missing changes.
    pub seq: u64,
    /// Time of the change in milliseconds.
    pub at: u64,
    pub id: String,
    pub set: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Cell {
    field: u8,
    value: String,
    at: u64,
    /// User and device: "@alice:example.org/DEVICE".
    author: Arc<str>,
}

impl Cell {
    /// The later change wins. The rest only makes everyone agree on a tie.
    fn beats(&self, old: &Cell) -> bool {
        (self.at, &self.author, &self.value) > (old.at, &old.author, &old.value)
    }
}

/// Seldom more than five fields, so a list is quicker than a map. Sorted.
type Record = Vec<Cell>;

/// A crate and everything in it.
type Crate = BTreeMap<String, Record>;

fn put(record: &mut Record, new: Cell) {
    match record.binary_search_by_key(&new.field, |c| c.field) {
        Ok(n) if new.beats(&record[n]) => record[n] = new,
        Ok(_) => {}
        Err(n) => record.insert(n, new),
    }
}

fn value<'a>(record: &'a Record, field: &str) -> Option<&'a Cell> {
    let field = field_number(field)?;
    record.iter().find(|c| c.field == field)
}

fn text<'a>(record: &'a Record, field: &str) -> &'a str {
    value(record, field).map_or("", |c| &c.value)
}

/// "0001.07" is part "07" of crate "0001"; "0001" is the crate itself.
fn split(id: &str) -> (&str, &str) {
    id.split_once('.').unwrap_or((id, ""))
}

/// Which changes of one device are known: all up to a number, and some later.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Seen {
    upto: u64,
    later: BTreeSet<u64>,
}

impl Seen {
    fn tidy(&mut self) {
        let upto = &mut self.upto;
        self.later.retain(|n| *n > *upto);
        while self.later.remove(&(*upto + 1)) {
            *upto += 1;
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Inventory {
    crates: BTreeMap<String, Arc<Crate>>,
    seen: BTreeMap<Arc<str>, Seen>,
}

impl Inventory {
    /// Apply a change sent by `sender`, who has power `level`. Returns `false`
    /// if it was already known.
    pub fn apply(&mut self, sender: &str, level: i64, op: &Op) -> bool {
        // The author comes from the event, never from what the op claims.
        let author = format!("{sender}/{}", op.dev);
        let author = self.seen.get_key_value(author.as_str()).map_or_else(|| author.into(), |(a, _)| a.clone());
        let seen = self.seen.entry(author.clone()).or_default();
        if op.seq <= seen.upto || !seen.later.insert(op.seq) {
            return false;
        }
        seen.tidy();
        let mut allowed = op.set.iter().filter_map(|(name, value)| {
            let field = field_number(name).filter(|f| level >= FIELDS[*f as usize].1)?;
            Some(Cell { field, value: value.clone(), at: op.at, author: author.clone() })
        });
        if let Some(first) = allowed.next() {
            let (id, part) = split(&op.id);
            let parts = Arc::make_mut(self.crates.entry(id.to_owned()).or_default());
            let record = parts.entry(part.to_owned()).or_default();
            put(record, first);
            allowed.for_each(|cell| put(record, cell));
        }
        true
    }

    /// Take over everything another copy knows. Both copies end up equal if
    /// each merges the other.
    pub fn merge(&mut self, other: &Inventory) {
        for (id, theirs) in &other.crates {
            let Some(ours) = self.crates.get_mut(id) else {
                self.crates.insert(id.clone(), theirs.clone());
                continue;
            };
            if ours == theirs {
                continue;
            }
            let ours = Arc::make_mut(ours);
            for (part, cells) in theirs.iter() {
                let record = ours.entry(part.clone()).or_default();
                cells.iter().for_each(|c| put(record, c.clone()));
            }
        }
        for (author, theirs) in &other.seen {
            let ours = self.seen.entry(author.clone()).or_default();
            ours.upto = ours.upto.max(theirs.upto);
            ours.later.extend(&theirs.later);
            ours.tidy();
        }
    }

    /// Highest change number known from this device.
    pub fn last_seq(&self, sender: &str, dev: &str) -> u64 {
        self.seen.get(format!("{sender}/{dev}").as_str()).map_or(0, |s| s.later.last().copied().unwrap_or(s.upto))
    }

    fn cell(&self, id: &str, field: &str) -> Option<&Cell> {
        let (id, part) = split(id);
        value(self.crates.get(id)?.get(part)?, field)
    }

    pub fn get(&self, id: &str, field: &str) -> Option<&str> {
        self.cell(id, field).map(|c| c.value.as_str())
    }

    /// Who set a field last, and when (milliseconds).
    pub fn changed(&self, id: &str, field: &str) -> Option<(&str, u64)> {
        let cell = self.cell(id, field)?;
        Some((cell.author.rsplit_once('/').map_or(&*cell.author, |(user, _)| user), cell.at))
    }

    /// Time to give a change made now. Later than what it replaces, even if
    /// the clock of whoever wrote that was ahead.
    pub fn time_for(&self, change: &Change, now: u64) -> u64 {
        let old = change.set.keys().filter_map(|f| self.changed(&change.id, f)).map(|(_, at)| at + 1);
        old.fold(now, u64::max)
    }

    /// Whether a crate number was ever used, even if deleted since.
    pub fn knows(&self, id: &str) -> bool {
        self.crates.contains_key(id)
    }

    /// The next crate number: four hexadecimal digits, counting up as on the
    /// labels at c-base. Free lower numbers are used once the end is reached.
    pub fn next_number(&self) -> Option<String> {
        let used = |id: &String| (id.len() == 4).then(|| u16::from_str_radix(id, 16).ok()).flatten();
        let last = self.crates.keys().filter_map(used).max().unwrap_or(0);
        let mut free = (last..=u16::MAX).chain(1..last).map(|n| format!("{n:04X}"));
        free.find(|id| id != "0000" && !self.knows(id))
    }

    /// Everything known of all crates: record, field and value. Deleted
    /// records are included, with the field `deleted` set.
    pub fn fields(&self) -> impl Iterator<Item = (String, &'static str, &str)> {
        self.crates.iter().flat_map(|(id, parts)| {
            parts.iter().flat_map(move |(part, record)| {
                let id = if part.is_empty() { id.clone() } else { format!("{id}.{part}") };
                record.iter().map(move |c| (id.clone(), FIELDS[usize::from(c.field)].0, c.value.as_str()))
            })
        })
    }

    /// Authors with a change still missing.
    pub fn gaps(&self) -> Vec<&str> {
        self.seen.iter().filter(|(_, s)| !s.later.is_empty()).map(|(a, _)| &**a).collect()
    }

    /// Crate numbers in use or used before.
    pub fn len(&self) -> usize {
        self.crates.len()
    }

    pub fn is_empty(&self) -> bool {
        self.crates.is_empty()
    }

    /// The full-text index. To follow later changes, use [`Index::update`].
    pub fn index(&self) -> Index {
        let mut index = Index::default();
        index.update(self);
        index
    }
}

/// How a snapshot is written: authors once, fields as numbers.
#[derive(Serialize, Deserialize)]
struct Saved<'a> {
    version: u8,
    authors: Vec<(Cow<'a, str>, u64, BTreeSet<u64>)>,
    #[allow(clippy::type_complexity)]
    crates: Vec<(Cow<'a, str>, Vec<(Cow<'a, str>, Vec<SavedCell<'a>>)>)>,
}

/// Field, value, time, position in `authors`.
type SavedCell<'a> = (u8, Cow<'a, str>, u64, usize);

const VERSION: u8 = 2;

impl Serialize for Inventory {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let position: BTreeMap<&str, usize> = self.seen.keys().enumerate().map(|(n, a)| (&**a, n)).collect();
        Saved {
            version: VERSION,
            authors: self.seen.iter().map(|(a, s)| (Cow::Borrowed(&**a), s.upto, s.later.clone())).collect(),
            crates: self
                .crates
                .iter()
                .map(|(id, parts)| {
                    let parts = parts.iter().map(|(part, cells)| {
                        let cells = cells.iter().map(|c| (c.field, Cow::Borrowed(c.value.as_str()), c.at, position[&*c.author]));
                        (Cow::Borrowed(part.as_str()), cells.collect())
                    });
                    (Cow::Borrowed(id.as_str()), parts.collect())
                })
                .collect(),
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Inventory {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let saved = Saved::deserialize(deserializer)?;
        if saved.version != VERSION {
            return Err(D::Error::custom("this inventory was written by another version of ChatCraft"));
        }
        let authors: Vec<Arc<str>> = saved.authors.iter().map(|(a, ..)| Arc::from(&**a)).collect();
        let mut inventory = Inventory::default();
        for (author, (_, upto, later)) in authors.iter().zip(saved.authors) {
            inventory.seen.insert(author.clone(), Seen { upto, later });
        }
        for (id, saved_parts) in saved.crates {
            let mut parts = Crate::new();
            for (part, cells) in saved_parts {
                let mut record = Record::with_capacity(cells.len());
                for (field, value, at, author) in cells {
                    let author = authors.get(author).ok_or_else(|| D::Error::custom("unknown author"))?.clone();
                    if usize::from(field) >= FIELDS.len() {
                        return Err(D::Error::custom("unknown field"));
                    }
                    put(&mut record, Cell { field, value: value.into_owned(), at, author });
                }
                parts.insert(part.into_owned(), record);
            }
            inventory.crates.insert(id.into_owned(), Arc::new(parts));
        }
        Ok(inventory)
    }
}

/// A crate with the ids of what belongs to it.
pub struct Entry {
    pub id: String,
    pub items: Vec<String>,
    pub photos: Vec<String>,
    text: String,
}

impl Entry {
    /// `None` for a deleted crate. Members can only move crates, so a crate
    /// without a name is a move of one that does not exist.
    fn new(id: &str, parts: &Crate) -> Option<Self> {
        let exists = |r: &Record| !text(r, "name").is_empty() && text(r, "deleted").is_empty();
        parts.get("").filter(|r| exists(r))?;
        let mut entry = Entry { id: id.to_owned(), items: Vec::new(), photos: Vec::new(), text: id.to_owned() };
        for (part, record) in parts {
            if exists(record) {
                for field in ["name", "note", "tags", "place", "holder"] {
                    entry.text.push('\n');
                    entry.text.push_str(text(record, field));
                }
                if !part.is_empty() {
                    entry.items.push(format!("{id}.{part}"));
                }
            } else if value(record, "photo").is_some() && text(record, "deleted").is_empty() {
                entry.photos.push(format!("{id}.{part}"));
            }
        }
        entry.text = entry.text.to_lowercase();
        Some(entry)
    }
}

/// Searchable text per crate, kept in memory only. Searching reads all of it,
/// which for thousands of crates still takes well under a millisecond.
#[derive(Default)]
pub struct Index {
    crates: Vec<Arc<Entry>>,
    /// What each entry was made from, including crates that have none.
    from: BTreeMap<String, (Arc<Crate>, Option<Arc<Entry>>)>,
}

impl Index {
    /// Follow the inventory. Only crates that changed are read again.
    pub fn update(&mut self, inventory: &Inventory) {
        let mut old = std::mem::take(&mut self.from).into_iter().peekable();
        self.crates.clear();
        self.from = inventory
            .crates
            .iter()
            .map(|(id, parts)| {
                while old.next_if(|(o, _)| o < id).is_some() {}
                let same = old.next_if(|(o, _)| o == id).filter(|(_, (was, _))| Arc::ptr_eq(was, parts));
                let (id, source) = same.unwrap_or_else(|| (id.clone(), (parts.clone(), Entry::new(id, parts).map(Arc::new))));
                self.crates.extend(source.1.clone());
                (id, source)
            })
            .collect();
    }

    /// All crates, ordered by id.
    pub fn crates(&self) -> &[Arc<Entry>] {
        &self.crates
    }

    pub fn crate_by_id(&self, id: &str) -> Option<&Entry> {
        self.from.get(id)?.1.as_deref()
    }

    /// Size of the searchable text.
    pub fn text_bytes(&self) -> usize {
        self.crates.iter().map(|e| e.text.len()).sum()
    }

    /// Crates that contain the phrase in one of their texts, ordered by id.
    pub fn search(&self, phrase: &str) -> Vec<&str> {
        let phrase = phrase.trim().to_lowercase();
        self.crates.iter().filter(|e| e.text.contains(&phrase)).map(|e| e.id.as_str()).collect()
    }

    /// Positions of crates that contain every word, ordered by id.
    pub fn search_words(&self, query: &str) -> Vec<usize> {
        let query = query.to_lowercase();
        let words: Vec<&str> = query.split_whitespace().collect();
        self.crates.iter().enumerate().filter(|(_, e)| words.iter().all(|w| e.text.contains(w))).map(|(n, _)| n).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn op(dev: &str, seq: u64, at: u64, id: &str, set: &[(&str, &str)]) -> Op {
        Op { dev: dev.into(), seq, at, id: id.into(), set: set.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect() }
    }

    fn all<'a>(ops: impl IntoIterator<Item = &'a Op>) -> Inventory {
        let mut inv = Inventory::default();
        for o in ops {
            inv.apply("@a:x", 50, o);
        }
        inv
    }

    #[test]
    fn order_and_duplicates_do_not_matter() {
        // Small deterministic generator, so a failure can be repeated.
        let mut n = 7u64;
        let mut rnd = |m: u64| {
            n = n.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (n >> 33) % m
        };
        for _ in 0..200 {
            let mut seq = [0u64; 4];
            let ops: Vec<Op> = (0..60)
                .map(|_| {
                    let d = rnd(4) as usize;
                    seq[d] += 1;
                    let field = ["place", "name", "deleted"][rnd(3) as usize];
                    op(&format!("d{d}"), seq[d], rnd(30), &format!("c{}", rnd(6)), &[(field, &rnd(50).to_string())])
                })
                .collect();
            let mut shuffled: Vec<&Op> = ops.iter().chain(&ops[..20]).collect();
            for i in (1..shuffled.len()).rev() {
                shuffled.swap(i, rnd(i as u64 + 1) as usize);
            }
            assert_eq!(all(shuffled), all(&ops));
        }
    }

    #[test]
    fn later_scan_wins() {
        let inv = all(&[op("b", 1, 20, "c", &[("place", "Truck")]), op("a", 1, 10, "c", &[("place", "Shelf")])]);
        assert_eq!(inv.get("c", "place"), Some("Truck"));
    }

    #[test]
    fn members_move_but_do_not_rename() {
        let mut inv = all(&[op("a", 1, 1, "c", &[("name", "Sound")])]);
        inv.apply("@m:y", 0, &op("p", 1, 2, "c", &[("name", "x"), ("deleted", "1"), ("place", "Hall")]));
        assert_eq!((inv.get("c", "name"), inv.get("c", "place"), inv.len()), (Some("Sound"), Some("Hall"), 1));
    }

    #[test]
    fn missing_changes_are_noticed() {
        let mut inv = all(&[op("a", 1, 1, "c", &[]), op("a", 3, 3, "c", &[])]);
        assert_eq!(inv.gaps(), ["@a:x/a"]);
        inv.apply("@a:x", 50, &op("a", 2, 2, "c", &[]));
        assert!(inv.gaps().is_empty());
    }

    #[test]
    fn search_covers_items_and_skips_deleted_crates() {
        let mut inv = all(&[op("a", 1, 1, "0001", &[("name", "Video")]), op("a", 2, 2, "0001.1", &[("name", "HDMI-Kabel")])]);
        assert_eq!(inv.index().search("hdmi"), ["0001"]);
        inv.apply("@a:x", 50, &op("a", 3, 3, "0001", &[("deleted", "1")]));
        assert!(inv.index().search("hdmi").is_empty());
    }

    #[test]
    fn two_copies_merge_to_the_same() {
        let mut a = all(&[op("a", 1, 1, "c", &[("name", "Sound")]), op("a", 3, 9, "c", &[("place", "Hall")])]);
        let mut b = all(&[op("a", 1, 1, "c", &[("name", "Sound")]), op("a", 2, 5, "c", &[("place", "Shelf"), ("note", "n")])]);
        let old = a.clone();
        a.merge(&b);
        b.merge(&old);
        assert_eq!(a, b);
        assert_eq!((a.get("c", "place"), a.get("c", "note")), (Some("Hall"), Some("n")));
        assert!(a.gaps().is_empty());
        assert_eq!(a.last_seq("@a:x", "a"), 3);
    }

    #[test]
    fn a_fast_clock_does_not_block_later_changes() {
        let mut inv = all(&[op("fast", 1, 9_000, "c", &[("place", "Hall")])]);
        let change = Change::new("c", &[("place", "Shelf")]);
        let at = inv.time_for(&change, 100);
        inv.apply("@b:x", 0, &Op { dev: "b".into(), seq: 1, at, id: change.id, set: change.set });
        assert_eq!(inv.get("c", "place"), Some("Shelf"));
    }

    #[test]
    fn moving_an_unknown_crate_creates_none() {
        let mut inv = Inventory::default();
        inv.apply("@m:y", 0, &op("p", 1, 1, "FFFF", &[("place", "Hall")]));
        assert!(inv.index().crates().is_empty());
    }

    #[test]
    fn every_word_must_match_somewhere() {
        let inv = all(&[
            op("a", 1, 1, "0001", &[("name", "Video"), ("place", "Hall 3")]),
            op("a", 2, 2, "0001.1", &[("name", "HDMI cable")]),
            op("a", 3, 3, "0001.p", &[("photo", "x")]),
        ]);
        let ix = inv.index();
        assert_eq!(ix.search_words("hall hdmi"), [0]);
        assert!(ix.search_words("hall vga").is_empty());
        assert_eq!((ix.crates()[0].items.len(), ix.crates()[0].photos.len()), (1, 1));
        assert_eq!(inv.changed("0001", "place"), Some(("@a:x", 1)));
    }

    #[test]
    fn numbers_count_up_and_then_fill_gaps() {
        let named = |id: &str, seq| op("a", seq, seq, id, &[("name", "x")]);
        assert_eq!(all(&[]).next_number().as_deref(), Some("0001"));
        assert_eq!(all(&[named("00FF", 1), named("cable", 2)]).next_number().as_deref(), Some("0100"));
        assert_eq!(all(&[named("FFFF", 1), named("0001", 2)]).next_number().as_deref(), Some("0002"));
    }

    #[test]
    fn a_saved_inventory_loads_equal() {
        let mut inv = all(&[op("a", 1, 1, "0001", &[("name", "Übung")]), op("a", 3, 2, "0001.7", &[("name", "Kabel"), ("qty", "3")])]);
        inv.apply("@b:y", 0, &op("b", 1, 5, "0001", &[("place", "Hall")]));
        let json = serde_json::to_string(&inv).unwrap();
        let loaded: Inventory = serde_json::from_str(&json).unwrap();
        assert_eq!(loaded, inv);
        assert_eq!((loaded.changed("0001", "place"), loaded.gaps()), (Some(("@b:y", 5)), vec!["@a:x/a"]));
        assert!(serde_json::from_str::<Inventory>(&json.replace("\"version\":2", "\"version\":9")).is_err());
    }

    #[test]
    fn an_updated_index_equals_a_new_one() {
        let mut inv = Inventory::default();
        let mut index = Index::default();
        let steps: [(&str, &[(&str, &str)]); 8] = [
            ("0002", &[("name", "Sound")]),
            ("0001", &[("name", "Video")]),
            ("0001.1", &[("name", "HDMI")]),
            ("0003.1", &[("name", "came before its crate")]),
            ("0003", &[("name", "Light")]),
            ("0002", &[("deleted", "1")]),
            ("0001.1", &[("deleted", "1")]),
            ("0002", &[("deleted", ""), ("place", "Hall")]),
        ];
        for (n, (id, set)) in steps.into_iter().enumerate() {
            let shown = inv.clone();
            inv.apply("@a:x", 50, &op("a", n as u64 + 1, n as u64, id, set));
            assert_ne!(shown, inv, "a shared copy must not change");
            index.update(&inv);
            let list = |i: &Index| i.crates().iter().map(|e| (e.id.clone(), e.items.clone(), e.text.clone())).collect::<Vec<_>>();
            assert_eq!(list(&index), list(&inv.index()));
        }
        assert_eq!(index.search("hall"), ["0002"]);
        assert_eq!(index.crates().len(), 3);
    }
}
