//! `--bench`: a scripted run that reports startup, frame cost and memory.

use chatcraft_core::{Event, Message};
use web_time::{Duration, Instant};

use crate::app::ChatApp;
use crate::perf::{self, mb};

const CHANNEL: &str = "!general";
const SCROLL_FRAMES: u32 = 180;
const SETTLE_MS: u64 = 5000;
const IDLE_MS: u64 = 3000;

pub fn step(app: &mut ChatApp, ctx: &egui::Context, frame_ms: f64) {
    let Some(mut bench) = app.bench.take() else { return };
    run(app, &mut bench, ctx, frame_ms);
    app.bench = Some(bench);
}

fn run(app: &mut ChatApp, b: &mut crate::perf::Bench, ctx: &egui::Context, frame_ms: f64) {
    match b.phase {
        // Wait for the demo login, then load a big history.
        0 => {
            if app.store.channels.contains_key(CHANNEL) && !b.seeded {
                b.seeded = true;
                let n = b.extra_messages;
                let base = crate::app::now_ms() - (n as u64 + 10) * 45_000;
                let bodies = [
                    "Short one",
                    "Something with **bold**, *italics* and `code`, plus a link https://matrix.org",
                    "> a quoted line\nand a reply under it",
                    "```rust\nfn main() {\n    println!(\"hello\");\n}\n```",
                    "A longer message that wraps across several lines of the timeline so that the row height cache has to deal with variable heights, which is the realistic case for chat.",
                ];
                let senders = ["@juniper:chatcraft.local", "@kestrel:chatcraft.local", "@marlow:chatcraft.local"];
                let messages: Vec<Message> = (0..n)
                    .map(|i| {
                        let mut m = Message::text(format!("$bench{i}"), CHANNEL, senders[(i / 3) % 3], base + i as u64 * 45_000, bodies[i % bodies.len()]);
                        if i % 7 == 0 {
                            m.add_reaction("👍", senders[0]);
                        }
                        m
                    })
                    .collect();
                app.store.apply(Event::History { channel: CHANNEL.into(), messages, older: true, at_start: true });
                app.open_channel(CHANNEL);
                b.phase = 1;
            }
            ctx.request_repaint();
        }
        // Jump all over the history: the worst case for layout.
        1 => {
            b.frame_in_phase += 1;
            if b.frame_in_phase > 5 {
                b.scroll_stats.record(frame_ms);
            }
            let n = b.extra_messages.max(1);
            let target = (b.frame_in_phase as usize * 7919) % n;
            app.jump_to = Some(format!("$bench{target}"));
            if b.frame_in_phase >= SCROLL_FRAMES {
                b.phase = 2;
                b.frame_in_phase = 0;
                app.scroll_to_bottom = true;
                // Let animations and scheduled demo events finish first.
                IDLE_START.with(|s| s.set(Some(Instant::now() + Duration::from_millis(SETTLE_MS))));
                ctx.request_repaint_after(Duration::from_millis(SETTLE_MS + IDLE_MS));
            } else {
                ctx.request_repaint();
            }
        }
        // Idle: count frames drawn without input over two seconds.
        2 => {
            let start = IDLE_START.with(|s| s.get()).unwrap();
            let now = Instant::now();
            // Re-arm the final wake-up; a frame in between cancels earlier requests.
            let end = start + Duration::from_millis(IDLE_MS);
            ctx.request_repaint_after(end.saturating_duration_since(now));
            if now < start {
                // Still settling.
            } else if now - start < Duration::from_millis(IDLE_MS - 10) {
                b.idle_frames += 1;
            } else {
                let report = format!(
                    concat!(
                        "{{\n  \"messages_loaded\": {},\n  \"app_ready_ms\": {:.1},\n  \"first_frame_ms\": {:.1},\n",
                        "  \"frame_ui_mean_ms\": {:.3},\n  \"frame_ui_p95_ms\": {:.3},\n",
                        "  \"idle_frames_in_3s\": {},\n  \"rss\": \"{}\",\n  \"peak_rss\": \"{}\"\n}}"
                    ),
                    app.store.timeline(CHANNEL).map(|t| t.messages.len()).unwrap_or(0),
                    app.stats.app_ready_ms.unwrap_or(0.0),
                    app.stats.first_frame_ms.unwrap_or(0.0),
                    b.scroll_stats.mean_ms(),
                    b.scroll_stats.p95_ms(),
                    b.idle_frames,
                    mb(perf::rss_bytes()),
                    mb(perf::peak_rss_bytes()),
                );
                println!("{report}");
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                b.phase = 3;
            }
        }
        _ => {}
    }
}

thread_local! {
    static IDLE_START: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
}
