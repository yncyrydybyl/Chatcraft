//! An inventory that lives only in a Matrix room.
//!
//! Every change is a small [`Op`]; the whole inventory is a snapshot of this
//! [`Inventory`]. Each field remembers when it was last changed and the later
//! change wins, so ops may arrive late, twice or in any order.
//! See `docs/inventory/matrix-store/README.md`.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::{Deserialize, Serialize};

/// Power level needed to change a field. Readers enforce this, because the
/// server cannot look inside encrypted events. Unknown fields are refused.
fn needed_level(field: &str) -> Option<i64> {
    match field {
        "place" | "holder" => Some(0),
        "name" | "note" | "qty" | "crate" | "tags" | "deleted" | "photos" => Some(50),
        _ => None,
    }
}

/// One change to one record (a crate or an item).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Seen {
    upto: u64,
    later: BTreeSet<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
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
        while seen.later.remove(&(seen.upto + 1)) {
            seen.upto += 1;
        }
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
        let mut crates: HashMap<&str, Vec<String>> = HashMap::new();
        for id in self.records.keys().filter(|id| self.live(id)) {
            let owner = self.get(id, "crate").unwrap_or(id);
            if !self.live(owner) {
                continue;
            }
            let texts = crates.entry(owner).or_default();
            texts.extend(["name", "note", "tags", "place", "holder"].iter().filter_map(|f| self.get(id, f)).map(str::to_lowercase));
            if owner == id {
                texts.push(id.to_lowercase());
            }
        }
        let mut docs: Vec<_> = crates.into_iter().map(|(id, t)| (id.to_owned(), t.join("\n"))).collect();
        docs.sort();
        Index { docs }
    }
}

/// Searchable text per crate, kept in memory only.
pub struct Index {
    docs: Vec<(String, String)>,
}

impl Index {
    /// Size of the searchable text.
    pub fn text_bytes(&self) -> usize {
        self.docs.iter().map(|(_, t)| t.len()).sum()
    }

    /// Crates that contain the phrase in one of their texts, ordered by id.
    pub fn search(&self, phrase: &str) -> Vec<&str> {
        let phrase = phrase.trim().to_lowercase();
        self.docs.iter().filter(|(_, text)| text.contains(&phrase)).map(|(id, _)| id.as_str()).collect()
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
}
