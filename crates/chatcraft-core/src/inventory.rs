//! An inventory that lives only in a Matrix room.
//!
//! Every change is a small [`Op`]; the whole inventory is a snapshot of this
//! [`Inventory`]. Each field remembers when it was last changed and the later
//! change wins, so ops may arrive late, twice or in any order.
//! See `docs/inventory/matrix-store/README.md`.

use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    sync::Arc,
};

use serde::{Deserialize, Serialize};

/// Power level needed to change a field. Readers enforce this, because the
/// server cannot look inside encrypted events. Unknown fields are refused.
fn needed_level(field: &str) -> Option<i64> {
    match field {
        "place" | "holder" => Some(0),
        "name" | "note" | "qty" | "crate" | "tags" | "deleted" | "photo" | "thumb" => Some(50),
        _ => None,
    }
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

/// Decides which of two changes to a field wins: time, then author, then number.
type Stamp = (u64, String, u64);

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inventory {
    records: BTreeMap<String, BTreeMap<String, (String, Stamp)>>,
    seen: BTreeMap<String, Seen>,
}

impl Inventory {
    /// Apply a change sent by `sender`, who has power `level`. Returns `false`
    /// if it was already known.
    pub fn apply(&mut self, sender: &str, level: i64, op: &Op) -> bool {
        // The author comes from the event, never from what the op claims.
        let author = format!("{sender}/{}", op.dev);
        let seen = self.seen.entry(author.clone()).or_default();
        if op.seq <= seen.upto || !seen.later.insert(op.seq) {
            return false;
        }
        seen.tidy();
        for (field, value) in &op.set {
            if needed_level(field).is_none_or(|need| level < need) {
                continue;
            }
            let stamp = (op.at, author.clone(), op.seq);
            let record = self.records.entry(op.id.clone()).or_default();
            if record.get(field).is_none_or(|(_, old)| stamp > *old) {
                record.insert(field.clone(), (value.clone(), stamp));
            }
        }
        true
    }

    /// Take over everything another copy knows. Both copies end up equal if
    /// each merges the other.
    pub fn merge(&mut self, other: &Inventory) {
        for (id, fields) in &other.records {
            let record = self.records.entry(id.clone()).or_default();
            for (field, new) in fields {
                if record.get(field).is_none_or(|(_, old)| new.1 > *old) {
                    record.insert(field.clone(), new.clone());
                }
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
        self.seen.get(&format!("{sender}/{dev}")).map_or(0, |s| s.later.last().copied().unwrap_or(s.upto))
    }

    /// Who set a field last, and when (milliseconds).
    pub fn changed(&self, id: &str, field: &str) -> Option<(&str, u64)> {
        let (_, (at, author, _)) = self.records.get(id)?.get(field)?;
        Some((author.rsplit_once('/').map_or(author.as_str(), |(user, _)| user), *at))
    }

    /// Time to give a change made now. Later than what it replaces, even if
    /// the clock of whoever wrote that was ahead.
    pub fn time_for(&self, change: &Change, now: u64) -> u64 {
        let old = change.set.keys().filter_map(|f| self.changed(&change.id, f)).map(|(_, at)| at + 1);
        old.fold(now, u64::max)
    }

    /// Whether a record was ever used, even if deleted since.
    pub fn knows(&self, id: &str) -> bool {
        self.records.contains_key(id)
    }

    /// Authors with a change still missing.
    pub fn gaps(&self) -> Vec<&str> {
        self.seen.iter().filter(|(_, s)| !s.later.is_empty()).map(|(a, _)| a.as_str()).collect()
    }

    pub fn get(&self, id: &str, field: &str) -> Option<&str> {
        self.records.get(id)?.get(field).map(|(v, _)| v.as_str())
    }

    fn live(&self, id: &str) -> bool {
        self.records.contains_key(id) && self.get(id, "deleted").is_none_or(str::is_empty)
    }

    pub fn len(&self) -> usize {
        self.records.keys().filter(|id| self.live(id)).count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Build the full-text index. Items count as text of their crate.
    pub fn index(&self) -> Index {
        let mut parts: HashMap<&str, Vec<&str>> = HashMap::new();
        let mut boxes = Vec::new();
        for id in self.records.keys().filter(|id| self.live(id)) {
            match self.get(id, "crate") {
                Some(owner) => parts.entry(owner).or_default().push(id),
                // Members can only move crates, so an entry without a name is
                // a move of a crate that does not exist.
                None if self.get(id, "name").is_some() => boxes.push(id.as_str()),
                None => {}
            }
        }
        let crates = boxes
            .into_iter()
            .map(|id| {
                let parts = parts.remove(id).unwrap_or_default();
                let (photos, items) = parts.into_iter().partition::<Vec<_>, _>(|p| self.get(p, "photo").is_some());
                let mut text = id.to_lowercase();
                for id in std::iter::once(&id).chain(&items) {
                    for value in ["name", "note", "tags", "place", "holder"].iter().filter_map(|f| self.get(id, f)) {
                        text.push('\n');
                        text.push_str(&value.to_lowercase());
                    }
                }
                let own = |ids: Vec<&str>| ids.into_iter().map(str::to_owned).collect();
                Entry { id: id.to_owned(), items: own(items), photos: own(photos), text }
            })
            .collect();
        Index { crates }
    }
}

/// A crate with the ids of what belongs to it.
pub struct Entry {
    pub id: String,
    pub items: Vec<String>,
    pub photos: Vec<String>,
    text: String,
}

/// Searchable text per crate, kept in memory only.
#[derive(Default)]
pub struct Index {
    crates: Vec<Entry>,
}

impl Index {
    /// All crates, ordered by id.
    pub fn crates(&self) -> &[Entry] {
        &self.crates
    }

    pub fn crate_by_id(&self, id: &str) -> Option<&Entry> {
        self.crates.binary_search_by(|e| e.id.as_str().cmp(id)).ok().map(|n| &self.crates[n])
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
        let mut inv = all(&[op("a", 1, 1, "0001", &[("name", "Video")]), op("a", 2, 2, "0001.1", &[("name", "HDMI-Kabel"), ("crate", "0001")])]);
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
            op("a", 2, 2, "0001.1", &[("name", "HDMI cable"), ("crate", "0001")]),
            op("a", 3, 3, "0001.p", &[("photo", "x"), ("crate", "0001")]),
        ]);
        let ix = inv.index();
        assert_eq!(ix.search_words("hall hdmi"), [0]);
        assert!(ix.search_words("hall vga").is_empty());
        assert_eq!((ix.crates()[0].items.len(), ix.crates()[0].photos.len()), (1, 1));
        assert_eq!(inv.changed("0001", "place"), Some(("@a:x", 1)));
    }
}
