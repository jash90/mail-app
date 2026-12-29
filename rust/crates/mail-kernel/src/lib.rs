//! The mail domain of the app: what a Gmail message means, how a list of
//! threads is grouped, the page that shows a thread and the prompt that asks
//! for a summary. No user interface, no I/O and no clock.

pub mod address;
pub mod batch;
pub mod chat;
pub mod dates;
pub mod encoding;
pub mod gmail;
pub mod html;
mod js;
pub mod json;
pub mod links;
pub mod mail_day;
pub mod mail_rows;
pub mod mime;
pub mod model;
pub mod on_device;
pub mod participants;
pub mod summary;
pub mod text;
pub mod transform;
pub mod types;
