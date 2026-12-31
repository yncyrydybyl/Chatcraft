//! Decides what to change where. Knows nothing of networks.
//!
//! Three versions are compared: what crates says, what Matrix says, and the
//! `base`, on which both agreed last. Whoever differs from the base has
//! changed something. If both did, crates wins.

use std::collections::{BTreeMap, BTreeSet};

use chatcraft_core::inventory::{Change, Inventory};

/// Record -> field -> value. Records are named as in Matrix: "00A3" is a
/// crate, "00A3.dj12" its item number 12 in crates, "00A3.djp7" photo 7.
/// Other names after the dot were made in Matrix.
pub type Records = BTreeMap<String, BTreeMap<String, String>>;

const FIELDS: [&str; 5] = ["name", "note", "qty", "place", "tags"];

/// A step for crates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Create,
    Set(BTreeMap<String, String>),
    Delete,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Plan {
    pub to_crates: Vec<(String, Step)>,
    pub to_matrix: Vec<Change>,
    /// Photos that Matrix lacks.
    pub photos_to_matrix: Vec<String>,
    /// Crates that crates no longer has.
    pub vanished: usize,
}

pub fn part(id: &str) -> &str {
    id.split_once('.').map_or("", |(_, part)| part)
}

pub fn crate_of(id: &str) -> &str {
    id.split('.').next().unwrap_or(id)
}

fn is_photo(record: &BTreeMap<String, String>) -> bool {
    record.contains_key("photo")
}

/// What Matrix says, without what is deleted and without what crates has no
/// place for. `holder` is kept: crates writes it into the history.
pub fn from_matrix(inventory: &Inventory) -> Records {
    let mut all = Records::new();
    for (id, field, value) in inventory.fields().filter(|(_, _, v)| !v.is_empty()) {
        let value = match field {
            "thumb" => continue,
            // The address and key of the picture stay in Matrix.
            "photo" => "1".to_owned(),
            "tags" => sorted(value),
            _ => value.to_owned(),
        };
        all.entry(id).or_default().insert(field.to_owned(), value);
    }
    let exists = |r: &BTreeMap<String, String>| !r.contains_key("deleted") && (r.contains_key("name") || is_photo(r));
    let crates: BTreeSet<String> = all.iter().filter(|(id, r)| part(id).is_empty() && exists(r)).map(|(id, _)| id.clone()).collect();
    all.retain(|id, r| exists(r) && crates.contains(crate_of(id)));
    all
}

fn sorted(tags: &str) -> String {
    let mut tags: Vec<&str> = tags.lines().collect();
    tags.sort_unstable();
    tags.join("\n")
}

fn value<'a>(record: Option<&'a BTreeMap<String, String>>, field: &str) -> &'a str {
    record.and_then(|r| r.get(field)).map_or("", String::as_str)
}

fn change(id: &str, set: impl IntoIterator<Item = (String, String)>) -> Change {
    Change { id: id.to_owned(), set: set.into_iter().collect() }
}

/// Also brings `base` up to date where both already agree.
pub fn plan(crates: &Records, matrix: &Records, base: &mut Records) -> Plan {
    let mut plan = Plan::default();
    base.retain(|id, _| crates.contains_key(id) || matrix.contains_key(id));
    let ids: BTreeSet<&String> = crates.keys().chain(matrix.keys()).collect();
    for id in ids {
        let known = base.contains_key(id);
        let crate_id = crate_of(id);
        match (crates.get(id), matrix.get(id)) {
            (Some(ours), Some(theirs)) => {
                let (mut for_crates, mut for_matrix) = (BTreeMap::new(), BTreeMap::new());
                for field in FIELDS {
                    let (c, m) = (value(Some(ours), field), value(Some(theirs), field));
                    let last = base.get(id).map(|b| value(Some(b), field).to_owned());
                    if c == m {
                        base.entry(id.clone()).or_default().insert(field.into(), c.into());
                    } else if last.as_deref() == Some(c) {
                        for_crates.insert(field.to_owned(), m.to_owned());
                    } else {
                        for_matrix.insert(field.to_owned(), c.to_owned());
                    }
                }
                let holder = value(Some(theirs), "holder");
                if holder != value(base.get(id), "holder") {
                    if known && !holder.is_empty() {
                        for_crates.insert("holder".into(), holder.into());
                    } else {
                        base.entry(id.clone()).or_default().insert("holder".into(), holder.into());
                    }
                }
                if !for_crates.is_empty() {
                    plan.to_crates.push((id.clone(), Step::Set(for_crates)));
                }
                if !for_matrix.is_empty() {
                    plan.to_matrix.push(change(id, for_matrix));
                }
            }
            (Some(ours), None) => {
                // While a crate is missing in Matrix, so are its parts.
                let whole = matrix.contains_key(crate_id);
                if part(id).is_empty() && known || !known && !is_photo(ours) {
                    // New in crates, or deleted in Matrix, which crates does not accept.
                    let fields = ours.iter().map(|(k, v)| (k.clone(), v.clone()));
                    plan.to_matrix.push(change(id, fields.chain([("deleted".into(), String::new())])));
                } else if !known {
                    plan.photos_to_matrix.push(id.clone());
                } else if whole {
                    plan.to_crates.push((id.clone(), Step::Delete));
                }
            }
            (None, Some(_)) => {
                let from_crates = known || part(id).starts_with("dj");
                if from_crates {
                    // The parts of a deleted crate need no step of their own.
                    if part(id).is_empty() || crates.contains_key(crate_id) {
                        plan.to_matrix.push(change(id, [("deleted".into(), "1".into())]));
                    }
                    plan.vanished += usize::from(part(id).is_empty());
                } else {
                    plan.to_crates.push((id.clone(), Step::Create));
                }
            }
            (None, None) => {}
        }
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;

    fn records(all: &[(&str, &[(&str, &str)])]) -> Records {
        all.iter().map(|(id, r)| (id.to_string(), r.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect())).collect()
    }

    fn step(plan: &Plan) -> (Vec<(&str, &Step)>, Vec<&str>) {
        (plan.to_crates.iter().map(|(i, s)| (i.as_str(), s)).collect(), plan.to_matrix.iter().map(|c| c.id.as_str()).collect())
    }

    #[test]
    fn whoever_changed_something_is_followed() {
        let old = records(&[("0001", &[("name", "Sound"), ("place", "Hall")])]);
        let moved = records(&[("0001", &[("name", "Sound"), ("place", "Truck")])]);
        let mut base = Records::new();
        assert_eq!(plan(&old, &old, &mut base), Plan::default());

        let there = plan(&old, &moved, &mut base.clone());
        assert_eq!(there.to_crates, [("0001".into(), Step::Set([("place".into(), "Truck".into())].into()))]);
        assert!(there.to_matrix.is_empty());

        let back = plan(&moved, &old, &mut base.clone());
        assert_eq!(back.to_matrix, [Change::new("0001", &[("place", "Truck")])]);
        assert!(back.to_crates.is_empty());

        let other = records(&[("0001", &[("name", "Sound"), ("place", "Roof")])]);
        assert_eq!(plan(&moved, &other, &mut base).to_matrix, [Change::new("0001", &[("place", "Truck")])], "crates wins");
    }

    #[test]
    fn new_things_go_both_ways() {
        let ours = records(&[("0001", &[("name", "A")]), ("0001.dj5", &[("name", "Cable")]), ("0001.djp6", &[("photo", "1")])]);
        let theirs = records(&[("0001", &[("name", "A")]), ("0001.x", &[("name", "Drill")]), ("0002", &[("name", "B")])]);
        let plan = plan(&ours, &theirs, &mut Records::new());
        assert_eq!(step(&plan), (vec![("0001.x", &Step::Create), ("0002", &Step::Create)], vec!["0001.dj5"]));
        assert_eq!(plan.photos_to_matrix, ["0001.djp6"]);
    }

    #[test]
    fn deletions() {
        let full = records(&[("0001", &[("name", "A")]), ("0001.dj5", &[("name", "Cable")])]);
        let empty = records(&[("0001", &[("name", "A")])]);
        let none = Records::new();
        // An item: both ways.
        assert_eq!(step(&plan(&full, &empty, &mut full.clone())), (vec![("0001.dj5", &Step::Delete)], vec![]));
        assert_eq!(step(&plan(&empty, &full, &mut full.clone())), (vec![], vec!["0001.dj5"]));
        // A crate: only from crates to Matrix. The other way round it comes back.
        let gone = plan(&none, &full, &mut full.clone());
        assert_eq!((step(&gone), gone.vanished), ((vec![], vec!["0001"]), 1));
        let back = plan(&full, &none, &mut full.clone());
        assert_eq!(back.to_matrix, [Change::new("0001", &[("name", "A"), ("deleted", "")])]);
        assert!(back.to_crates.is_empty(), "its items must not be deleted");
    }

    #[test]
    fn without_a_base_nothing_is_created_twice() {
        let theirs = records(&[("0001", &[("name", "A")]), ("0001.dj5", &[("name", "Cable")])]);
        let ours = records(&[("0001", &[("name", "A")])]);
        assert_eq!(step(&plan(&ours, &theirs, &mut Records::new())), (vec![], vec!["0001.dj5"]));
    }

    #[test]
    fn deleted_and_nameless_records_do_not_count() {
        use chatcraft_core::inventory::Op;
        let mut inventory = Inventory::default();
        let sets: [(&str, &[(&str, &str)]); 5] = [
            ("0001", &[("name", "A"), ("tags", "b:2\na:1")]),
            ("0001.1", &[("name", "x"), ("deleted", "1")]),
            ("0001.p", &[("photo", "secret"), ("thumb", "secret")]),
            ("0002", &[("place", "moved, but does not exist")]),
            ("0003.1", &[("name", "without crate")]),
        ];
        for (n, (id, set)) in sets.into_iter().enumerate() {
            let c = Change::new(id, set);
            inventory.apply("@a:x", 50, &Op { dev: "d".into(), seq: n as u64 + 1, at: 1, id: c.id, set: c.set });
        }
        assert_eq!(from_matrix(&inventory), records(&[("0001", &[("name", "A"), ("tags", "a:1\nb:2")]), ("0001.p", &[("photo", "1")])]));
    }
}
