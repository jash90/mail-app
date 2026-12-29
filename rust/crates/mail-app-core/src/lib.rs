//! What the screens do, without a user interface, threads, files, a network or
//! a clock of its own.
//!
//! A screen turns what the user does into an [`Intent`], the runtime reports an
//! [`Event`], and the [`App`] answers both with [`Effect`]s for the runtime. In
//! between, the screens read everything they show from the [`App`], which holds
//! it ready, so they can ask in every frame.

mod app;
mod demo;
mod inbox;
mod local_model;
mod mailbox;
pub mod models;
mod protocol;
mod summaries;
mod thread;

pub use app::App;
pub use demo::demo_mailbox;
pub use inbox::Inbox;
pub use local_model::{LocalModel, ModelState};
pub use mailbox::Mailbox;
pub use protocol::{Effect, Event, Intent, Tab};
pub use summaries::{Phase, Summaries, SummaryItem, SummaryState};
pub use thread::{ShownThread, ThreadView};
