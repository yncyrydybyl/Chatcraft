//! Android entry point for ChatCraft.
//!
//! On Android the app ships as a NativeActivity shared library. `cargo-apk`
//! builds this `cdylib`, and the NativeActivity glue calls the exported
//! `android_main`. Like the web build, the Android build runs the offline
//! demo backend only — the Matrix stack (sqlite + aws-lc-rs) is not
//! cross-compiled here.
//!
//! On every other platform this library is intentionally empty; the binary
//! in `main.rs` is the entry point there.
#![cfg(target_os = "android")]

mod app;
mod bench;
mod fonts;
mod perf;
mod theme;
mod ui;

use winit::platform::android::activity::AndroidApp;

#[unsafe(no_mangle)]
fn android_main(android_app: AndroidApp) {
    perf::mark_process_start();
    let options = eframe::NativeOptions {
        android_app: Some(android_app),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "ChatCraft",
        options,
        Box::new(|cc| Ok(Box::new(app::ChatApp::new(cc)))),
    );
}
