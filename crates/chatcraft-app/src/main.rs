//! ChatCraft: a native Rust community chat client on Matrix.
//!
//! Run with `--demo` to explore the UI against the built-in offline
//! community instead of a homeserver.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod fonts;
mod bench;
mod perf;
mod theme;
mod ui;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    perf::mark_process_start();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("ChatCraft")
            .with_app_id("chatcraft")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([720.0, 480.0])
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native("ChatCraft", options, Box::new(|cc| Ok(Box::new(app::ChatApp::new(cc)))))
}

#[cfg(target_arch = "wasm32")]
fn canvas() -> Option<web_sys::HtmlCanvasElement> {
    use eframe::wasm_bindgen::JsCast as _;
    web_sys::window()?.document()?.get_element_by_id("chatcraft_canvas")?.dyn_into().ok()
}

#[cfg(target_arch = "wasm32")]
fn main() {
    let web_options = eframe::WebOptions::default();
    wasm_bindgen_futures::spawn_local(async {
        let canvas = canvas().expect("missing #chatcraft_canvas");
        eframe::WebRunner::new()
            .start(canvas, web_options, Box::new(|cc| Ok(Box::new(app::ChatApp::new(cc)))))
            .await
            .expect("failed to start ChatCraft");
    });
}
