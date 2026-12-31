//! Runs the inventory inside a Matrix client such as Element.
//!
//! * `host` – talks to the client around this page, using the Matrix widget
//!   API. The client keeps the login and the keys; it asks the user which
//!   events this page may see and send.
//! * `file` – encrypts and decrypts files, which clients leave to the widget.
//! * `session` – keeps the inventory of the room up to date.
//!
//! The events are the same as those of `chatcraft-matrix`, so people with
//! Element and with ChatCraft share one inventory.
#![cfg(target_arch = "wasm32")]

mod file;
mod host;
mod session;

pub use session::connect;

/// How the client around this page wants it to look and who is using it.
pub struct Setup {
    pub user_id: String,
    pub light: bool,
}

/// `None` if this page was not opened as a widget.
pub fn setup() -> Option<Setup> {
    let location = web_sys::window()?.location();
    let search = web_sys::UrlSearchParams::new_with_str(&location.search().ok()?).ok()?;
    search.get("widgetId")?;
    // Behind the "#", so that the web server does not learn who it is.
    let hash = location.hash().ok()?;
    let own = web_sys::UrlSearchParams::new_with_str(hash.trim_start_matches(['#', '/', '?'])).ok()?;
    Some(Setup { user_id: own.get("user").unwrap_or_default(), light: own.get("theme").as_deref() == Some("light") })
}
