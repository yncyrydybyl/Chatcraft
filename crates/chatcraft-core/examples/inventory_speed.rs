//! Times the inventory's own work: no network, no encryption.
//!
//! `cargo run --release -p chatcraft-core --example inventory_speed [crates]`

use std::{collections::BTreeMap, hint::black_box, sync::Arc, time::Instant};

use chatcraft_core::inventory::{Change, Inventory, Op};

fn median(mut f: impl FnMut()) -> f64 {
    let mut times: Vec<f64> = (0..15)
        .map(|_| {
            let t = Instant::now();
            f();
            t.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    times.sort_by(f64::total_cmp);
    times[7]
}

fn main() {
    let crates: usize = std::env::args().nth(1).and_then(|n| n.parse().ok()).unwrap_or(500);
    let words = ["HDMI-Kabel", "Lötkolben", "Netzteil", "Mikrofon", "Adapter", "Werkstatt", "groß", "geprüft", "Bühne", "Reserve"];
    let text = |n: usize| format!("{} {} {n}", words[n % 10], words[n / 10 % 10]);
    let mut inventory = Inventory::default();
    let mut seq = 0;
    let mut put = |inventory: &mut Inventory, id: String, set: &[(&str, &str)]| {
        seq += 1;
        let set: BTreeMap<String, String> = set.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect();
        inventory.apply("@alice:example.org", 100, &Op { dev: "ABCDEFGHIJ".into(), seq, at: 1_798_600_000_000 + seq, id, set });
    };
    // Every photo carries its address and key, as in a real room.
    let photo = format!("mxc-encrypted:{{\"url\":\"mxc://example.org/{}\",\"key\":\"{}\"}}", "x".repeat(24), "k".repeat(230));
    for c in 0..crates {
        let id = format!("{c:04X}");
        put(&mut inventory, id.clone(), &[("name", &text(c)), ("note", "Bitte nach dem Congress zurückbringen"), ("place", words[c % 7]), ("tags", "eva:40c3")]);
        for i in 0..20 {
            put(&mut inventory, format!("{id}.{i:02}"), &[("name", &text(c * 20 + i * 7)), ("qty", "3"), ("note", words[i % 10])]);
        }
        for i in 0..2 {
            put(&mut inventory, format!("{id}.p{i}"), &[("photo", &photo), ("thumb", &photo)]);
        }
    }
    println!("{} crates with 20 items and 2 photos each", inventory.len());

    let bytes = serde_json::to_vec(&inventory).unwrap();
    println!("save        {:8.2} ms, {} KB before packing", median(|| drop(black_box(serde_json::to_vec(&inventory).unwrap()))), bytes.len() / 1000);
    println!("load        {:8.2} ms", median(|| drop(black_box(serde_json::from_slice::<Inventory>(&bytes).unwrap()))));
    println!("index       {:8.2} ms", median(|| drop(black_box(inventory.index()))));
    // As in the app: the screen still holds the old copy while a change arrives.
    let mut shared = Arc::new(inventory.clone());
    let mut n = 0;
    let mut index = inventory.index();
    println!(
        "one change  {:8.2} ms",
        median(|| {
            n += 1;
            let shown = shared.clone();
            let change = Change::new("0005", &[("place", "Lkw 9")]);
            let op = Op { dev: "PHONE".into(), seq: n, at: 1_900_000_000_000 + n, id: change.id, set: change.set };
            Arc::make_mut(&mut shared).apply("@bob:example.org", 0, &op);
            index.update(&shared);
            black_box(shown);
        })
    );
    println!("merge       {:8.2} ms", median(|| inventory.clone().merge(black_box(&shared))));
    let index = inventory.index();
    for query in ["hdmi", "kabel bühne", "gibtesnicht"] {
        println!("search      {:8.3} ms  {query}: {}", median(|| drop(black_box(index.search_words(black_box(query))))), index.search_words(query).len());
    }
}
