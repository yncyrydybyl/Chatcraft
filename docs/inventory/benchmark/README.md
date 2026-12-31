# Benchmark: 500 crates in Django and in an encrypted Matrix room

Measured 30 December 2026 on a 4-core cloud machine. Everything ran on that one machine, so **no internet delay is included**.

**Data:** 500 crates, 10,000 items, 1,000 photos (1600 px) with 1,000 previews, 466 MB together. All synthetic, photos included. Both systems held the same data.

**Django:** c-base crates (`c-logistics`), unmodified, SQLite, gunicorn with 2 workers. Times are the whole page over HTTP, without drawing it in a browser.

**Matrix:** ChatCraft's Rust backend, two Synapse servers federating over TLS, alice on one, bob on the other, end-to-end encrypted room. Times are the backend, without drawing the screen.

| Step | Django (crates) | ChatCraft + Matrix |
|---|---|---|
| One search | 214 to 727 ms | about 0.01 to 0.03 ms, on the device |
| Open the inventory the first time | 34 ms (one page of 50) | 50 to 150 ms (everything: 640 KB) |
| Build the search index | not needed | 4 ms |
| Previews for 50 crates | 126 ms (98 images) | 306 ms first time, 15 ms after |
| One full photo | 3 ms | 10 ms |
| Upload all photos | not compared | 4.1 s |
| A change reaches the user on the other server | not possible | 89 ms |

ChatCraft figures are the mean of three runs, each the median of repeated calls where a step repeats. All 8 test searches found the same crates in both systems.

## Why the Django search is slow

The query joins items, tags and members in one step and removes duplicates afterwards. `query_plan.py` compares it with one using `EXISTS`: about 3 ms instead of 190 to 520 ms per query, same crates. crates also does not search storage places or item notes.

## Limits

- Real phones and real internet will be slower. At 10 Mbit/s the 640 KB alone take about 0.5 s.
- Measured before the ChatCraft screen existed. The screen is described in [the store](../matrix-store/README.md#status).
- Not tested: lost keys, very long change logs, malicious members. Members who join later are covered by the `inventory_e2e` example.

## Run it again

`gen.py` creates the data, `seed.py -1 1` then `seed.py 0 1` fill a crates checkout (`CRATES_SRC`, `DJANGO_SQLITE_PATH`, `DJANGO_MEDIA_ROOT`), `django_bench.py <url>` times it, and `cargo run --release -p chatcraft-matrix --example inventory_bench` times the Matrix side. It needs users `alice` and `bob` with passwords `test-alice` and `test-bob` on two throwaway servers.
