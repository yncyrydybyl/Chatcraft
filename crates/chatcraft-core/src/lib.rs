//! ChatCraft core: the backend-agnostic heart of the client.
//!
//! * [`model`] – servers, channels, messages, users.
//! * [`protocol`] – UI ⇄ backend commands and events.
//! * [`store`] – the UI-side state machine fed by events.
//! * [`markdown`] – chat-flavoured Markdown to styled spans.
//! * [`slash`] – `/commands` typed in the composer.
//! * [`inventory`] – boxes and items kept in an encrypted room.
//! * `picture` – makes photos small enough to share (feature `pictures`).
//! * [`demo`] – an offline backend with a simulated community.

pub mod demo;
pub mod emoji;
pub mod inventory;
pub mod markdown;
pub mod model;
#[cfg(feature = "pictures")]
pub mod picture;
pub mod protocol;
pub mod slash;
pub mod store;

pub use model::*;
pub use protocol::{BackendHandle, BackendPort, Command, Emitter, Event, Outgoing, Picture, SyncStatus};
pub use store::{HOME, MediaState, Store};
