//! Reads what was recorded from the TypeScript app and compares it with what
//! the port answers. `golden/SCHEMA.md` describes the files.

mod recording;
mod replay;

pub use recording::{Case, Recording, golden_dir, recorded_files};
pub use replay::Replay;
